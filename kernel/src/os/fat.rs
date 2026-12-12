#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;
use alloc::string::String;
use alloc::vec::Vec;

// FAT12/16/32 driver (with VFAT long names on read) for a virtio data disk, mounted at /mnt/data, read-only or read-write.
// A second, independent on-disk format behind the same VFS: the point of the mount layer. Images are produced by host tools
// (mkfs.fat / mtools) in the tests, so the reader is not validated only against our own reading of the format.
// Limits: 512-byte sectors, no partition table (whole-disk "superfloppy" volumes), ASCII names, files up to 32 MiB.
// Writing (only when mounted rw): create/replace a file, unlink, mkdir, rmdir. New names must fit 8.3 (all-lower or all-upper parts: stored
// with the NT case bits), because creating VFAT long-name entries is not implemented; existing long-name files can be replaced/deleted.
// No journal: a power cut during a write can leave a lost cluster chain or a half-written file (never checked/repaired here).

pub const MOUNT_POINT: &str = "mnt/data";
const MAX_FILE: usize = 32 << 20;

#[derive(Clone, Copy, PartialEq)]
pub enum Kind { Fat12, Fat16, Fat32 }

pub struct FatFs {
    dev: usize,
    pub rw: bool,
    nfats: u64,
    kind: Kind,
    spc: u64,            // sectors per cluster
    fat_start: u64,      // first FAT sector
    fat_sectors: u64,
    root_dir_start: u64, // FAT12/16: first sector of the fixed root directory
    root_dir_sectors: u64,
    root_cluster: u32,   // FAT32
    first_data: u64,
    clusters: u32,       // number of data clusters
    cache_sector: u64,
    cache: [u8; 512],
}

#[derive(Clone)]
pub struct DirEnt { pub name: String, pub is_dir: bool, pub cluster: u32, pub size: u32, pub dir: Option<u32>, pub idx: usize }

static mut FATFS: Option<FatFs> = None;
/// The one mounted volume (single CPU: callers hold IRQs off or are the only user; the SMP stage will put a lock here).
fn fatfs() -> &'static mut Option<FatFs> { unsafe { &mut *core::ptr::addr_of_mut!(FATFS) } }

pub fn fat_mounted() -> bool { fatfs().is_some() }
pub fn fat_kind_name() -> &'static str {
    match fatfs().as_ref().map(|f| f.kind) { Some(Kind::Fat12) => "FAT12", Some(Kind::Fat16) => "FAT16", Some(Kind::Fat32) => "FAT32", None => "none" }
}

fn le16(b: &[u8], o: usize) -> u64 { u16::from_le_bytes([b[o], b[o + 1]]) as u64 }
fn le32(b: &[u8], o: usize) -> u64 { u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) as u64 }

/// Try to mount data disk `dev`. Ok(kind name) or Err(reason).
pub fn fat_mount(dev: usize, rw: bool) -> Result<&'static str, &'static str> {
    if fat_mounted() { return Err("a volume is already mounted at /mnt/data"); }
    let mut s0 = [0u8; 512];
    if !blk_read_dev(dev, 0, &mut s0) { return Err("cannot read sector 0"); }
    if s0[510] != 0x55 || s0[511] != 0xAA { return Err("no boot signature (not a FAT volume)"); }
    if le16(&s0, 11) != 512 { return Err("unsupported sector size"); }
    let spc = s0[13] as u64;
    if spc == 0 || (spc & (spc - 1)) != 0 { return Err("bad sectors-per-cluster"); }
    let reserved = le16(&s0, 14);
    let nfats = s0[16] as u64;
    let root_entries = le16(&s0, 17);
    let total = if le16(&s0, 19) != 0 { le16(&s0, 19) } else { le32(&s0, 32) };
    let fat_sz = if le16(&s0, 22) != 0 { le16(&s0, 22) } else { le32(&s0, 36) };
    if nfats == 0 || fat_sz == 0 || total == 0 || reserved == 0 { return Err("bad BPB"); }
    if total > blk_sectors_dev(dev) { return Err("volume larger than the disk"); }
    let root_dir_sectors = (root_entries * 32 + 511) / 512;
    let first_data = reserved + nfats * fat_sz + root_dir_sectors;
    if first_data >= total { return Err("bad BPB (no data area)"); }
    let clusters = ((total - first_data) / spc) as u32;
    let kind = if clusters < 4085 { Kind::Fat12 } else if clusters < 65525 { Kind::Fat16 } else { Kind::Fat32 };
    let fs = FatFs {
        dev, rw, nfats, kind, spc, fat_start: reserved, fat_sectors: fat_sz, root_dir_start: reserved + nfats * fat_sz, root_dir_sectors,
        root_cluster: if kind == Kind::Fat32 { le32(&s0, 44) as u32 } else { 0 }, first_data, clusters,
        cache_sector: u64::MAX, cache: [0; 512],
    };
    let f = irq_save();
    *fatfs() = Some(fs);
    irq_restore(f);
    Ok(fat_kind_name())
}

impl FatFs {
    fn fat_byte_sector(&mut self, sector: u64) -> Option<&[u8; 512]> {
        if self.cache_sector != sector {
            if !blk_read_dev(self.dev, sector, &mut self.cache) { return None; }
            self.cache_sector = sector;
        }
        Some(&self.cache)
    }

    /// Next cluster in the chain (None = end of chain / bad).
    fn next_cluster(&mut self, c: u32) -> Option<u32> {
        let raw = self.fat_raw(c)?;
        let mask_eoc: u32 = match self.kind { Kind::Fat12 => 0xFF8, Kind::Fat16 => 0xFFF8, Kind::Fat32 => 0x0FFF_FFF8 };
        if raw >= mask_eoc || raw < 2 { None } else { Some(raw) }
    }

    fn eoc(&self) -> u32 { match self.kind { Kind::Fat12 => 0xFFF, Kind::Fat16 => 0xFFFF, Kind::Fat32 => 0x0FFF_FFFF } }

    /// The raw FAT entry of cluster `c` (0 = free).
    fn fat_raw(&mut self, c: u32) -> Option<u32> {
        if c < 2 || c >= self.clusters + 2 { return None; }
        let off: u64 = match self.kind {
            Kind::Fat12 => (c as u64) + (c as u64) / 2,
            Kind::Fat16 => (c as u64) * 2,
            Kind::Fat32 => (c as u64) * 4,
        };
        let sec = self.fat_start + off / 512;
        if sec >= self.fat_start + self.fat_sectors { return None; }
        let o = (off % 512) as usize;
        let raw = match self.kind {
            Kind::Fat12 => {
                // a 12-bit entry can straddle two FAT sectors: take the low byte before the cache moves on
                let lo = self.fat_byte_sector(sec)?[o] as u32;
                let hi = if o == 511 { self.fat_byte_sector(sec + 1)?[0] } else { self.fat_byte_sector(sec)?[o + 1] } as u32;
                let v = lo | (hi << 8);
                if c & 1 == 1 { v >> 4 } else { v & 0xFFF }
            }
            Kind::Fat16 => { let b = self.fat_byte_sector(sec)?; u16::from_le_bytes([b[o], b[o + 1]]) as u32 }
            Kind::Fat32 => { let b = self.fat_byte_sector(sec)?; u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) & 0x0FFF_FFFF }
        };
        Some(raw)
    }

    fn cluster_sector(&self, c: u32) -> u64 { self.first_data + (c as u64 - 2) * self.spc }

    /// All raw 32-byte directory entries of a directory (None cluster = fixed root of FAT12/16).
    fn read_dir_bytes(&mut self, cluster: Option<u32>) -> Option<Vec<u8>> {
        let mut out: Vec<u8> = Vec::new();
        let mut sec = [0u8; 512];
        match cluster {
            None if self.kind != Kind::Fat32 => {
                for i in 0..self.root_dir_sectors {
                    if !blk_read_dev(self.dev, self.root_dir_start + i, &mut sec) { return None; }
                    out.extend_from_slice(&sec);
                }
            }
            c => {
                let mut cur = c.unwrap_or(self.root_cluster);
                let mut hops = 0u32;
                loop {
                    for i in 0..self.spc {
                        if !blk_read_dev(self.dev, self.cluster_sector(cur) + i, &mut sec) { return None; }
                        out.extend_from_slice(&sec);
                    }
                    hops += 1;
                    if hops > self.clusters || out.len() > (1 << 20) { break; } // loop / absurd-size guard
                    match self.next_cluster(cur) { Some(n) => cur = n, None => break }
                }
            }
        }
        Some(out)
    }

    fn list(&mut self, cluster: Option<u32>) -> Option<Vec<DirEnt>> {
        let raw = self.read_dir_bytes(cluster)?;
        let mut ents: Vec<DirEnt> = Vec::new();
        let mut lfn: [u8; 260] = [0; 260];
        let mut lfn_len = 0usize;
        let mut lfn_sum = 0u8;
        let mut lfn_ok = false;
        for (ei, e) in raw.chunks_exact(32).enumerate() {
            if e[0] == 0x00 { break; }
            if e[0] == 0xE5 { lfn_ok = false; continue; }
            let attr = e[11];
            if attr == 0x0F {
                // long-name fragment: up to 20 x 13 UTF-16 units, stored last-first
                let seq = (e[0] & 0x1F) as usize;
                if seq == 0 || seq > 20 { lfn_ok = false; continue; }
                if e[0] & 0x40 != 0 { lfn = [0; 260]; lfn_len = seq * 13; lfn_sum = e[13]; lfn_ok = true; }
                if !lfn_ok || e[13] != lfn_sum { lfn_ok = false; continue; }
                let base = (seq - 1) * 13;
                let idx = [1usize, 3, 5, 7, 9, 14, 16, 18, 20, 22, 24, 28, 30];
                for (k, &o) in idx.iter().enumerate() {
                    let u = u16::from_le_bytes([e[o], e[o + 1]]);
                    if base + k < lfn.len() { lfn[base + k] = if u < 128 { u as u8 } else if u == 0 || u == 0xFFFF { 0 } else { b'?' }; }
                }
                continue;
            }
            if attr & 0x08 != 0 { lfn_ok = false; continue; } // volume label
            // short name
            let mut base: Vec<u8> = e[0..8].iter().copied().take_while(|&c| c != b' ').collect();
            let mut ext: Vec<u8> = e[8..11].iter().copied().take_while(|&c| c != b' ').collect();
            if e[0] == 0x05 && !base.is_empty() { base[0] = 0xE5; }
            if e[12] & 0x08 != 0 { base.make_ascii_lowercase(); }
            if e[12] & 0x10 != 0 { ext.make_ascii_lowercase(); }
            let mut short = String::from_utf8_lossy(&base).into_owned();
            if !ext.is_empty() { short.push('.'); short.push_str(&String::from_utf8_lossy(&ext)); }
            let mut sum = 0u8;
            for &c in &e[0..11] { sum = ((sum & 1) << 7).wrapping_add(sum >> 1).wrapping_add(c); }
            let name = if lfn_ok && sum == lfn_sum {
                let n = lfn[..lfn_len.min(260)].iter().position(|&c| c == 0).unwrap_or(lfn_len.min(260));
                String::from_utf8_lossy(&lfn[..n]).into_owned()
            } else { short };
            lfn_ok = false;
            if name == "." || name == ".." { continue; }
            let cl = (le16(e, 20) << 16 | le16(e, 26)) as u32;
            ents.push(DirEnt { name, is_dir: attr & 0x10 != 0, cluster: cl, size: le32(e, 28) as u32, dir: cluster, idx: ei });
        }
        Some(ents)
    }

    /// Resolve `rel` ("", "docs/notes.txt") to an entry; the root is represented by cluster 0 / is_dir.
    fn lookup(&mut self, rel: &str) -> Option<DirEnt> {
        let mut cur = DirEnt { name: String::new(), is_dir: true, cluster: 0, size: 0, dir: None, idx: 0 };
        for comp in rel.split('/').filter(|c| !c.is_empty()) {
            if !cur.is_dir { return None; }
            let dir = if cur.cluster == 0 { None } else { Some(cur.cluster) };
            let list = self.list(dir)?;
            cur = list.into_iter().find(|e| e.name.eq_ignore_ascii_case(comp))?;
        }
        Some(cur)
    }

    // ---- writing ----
    fn write_sec(&mut self, sec: u64, buf: &[u8; 512]) -> bool {
        self.cache_sector = u64::MAX;
        blk_write_dev(self.dev, sec, buf)
    }

    /// Set the FAT entry of cluster `c` in every FAT copy.
    fn fat_set(&mut self, c: u32, val: u32) -> bool {
        if c < 2 || c >= self.clusters + 2 { return false; }
        let off: u64 = match self.kind { Kind::Fat12 => (c as u64) + (c as u64) / 2, Kind::Fat16 => (c as u64) * 2, Kind::Fat32 => (c as u64) * 4 };
        for k in 0..self.nfats {
            let base = self.fat_start + k * self.fat_sectors + off / 512;
            let o = (off % 512) as usize;
            let mut s = [0u8; 512];
            if !blk_read_dev(self.dev, base, &mut s) { return false; }
            match self.kind {
                Kind::Fat16 => { s[o..o + 2].copy_from_slice(&(val as u16).to_le_bytes()); }
                Kind::Fat32 => { let old = u32::from_le_bytes([s[o], s[o + 1], s[o + 2], s[o + 3]]) & 0xF000_0000; s[o..o + 4].copy_from_slice(&(old | (val & 0x0FFF_FFFF)).to_le_bytes()); }
                Kind::Fat12 => {
                    if o == 511 {
                        // the 12-bit entry straddles two FAT sectors
                        let mut s2 = [0u8; 512];
                        if !blk_read_dev(self.dev, base + 1, &mut s2) { return false; }
                        if c & 1 == 1 { s[o] = (s[o] & 0x0F) | ((val as u8 & 0x0F) << 4); s2[0] = (val >> 4) as u8; }
                        else { s[o] = val as u8; s2[0] = (s2[0] & 0xF0) | ((val >> 8) as u8 & 0x0F); }
                        if !blk_write_dev(self.dev, base + 1, &s2) { return false; }
                    } else if c & 1 == 1 { s[o] = (s[o] & 0x0F) | ((val as u8 & 0x0F) << 4); s[o + 1] = (val >> 4) as u8; }
                    else { s[o] = val as u8; s[o + 1] = (s[o + 1] & 0xF0) | ((val >> 8) as u8 & 0x0F); }
                }
            }
            if !blk_write_dev(self.dev, base, &s) { return false; }
        }
        self.cache_sector = u64::MAX;
        true
    }

    fn alloc_cluster(&mut self) -> Option<u32> {
        for c in 2..self.clusters + 2 {
            if self.fat_raw(c)? == 0 { let e = self.eoc(); if !self.fat_set(c, e) { return None; } return Some(c); }
        }
        None
    }

    fn free_chain(&mut self, mut c: u32) {
        let mut hops = 0u32;
        while c >= 2 && c < self.clusters + 2 && hops <= self.clusters {
            let n = self.fat_raw(c).unwrap_or(0);
            self.fat_set(c, 0);
            if n < 2 || n >= self.clusters + 2 { break; }
            c = n; hops += 1;
        }
    }

    fn zero_cluster(&mut self, c: u32) -> bool {
        let z = [0u8; 512];
        for i in 0..self.spc { if !self.write_sec(self.cluster_sector(c) + i, &z) { return false; } }
        true
    }

    /// Store `data` in a fresh cluster chain; Some(first cluster) (0 for empty data).
    fn write_chain(&mut self, data: &[u8]) -> Option<u32> {
        if data.is_empty() { return Some(0); }
        let cb = (self.spc * 512) as usize;
        let n = (data.len() + cb - 1) / cb;
        let mut first = 0u32; let mut prev = 0u32;
        for k in 0..n {
            let c = match self.alloc_cluster() { Some(c) => c, None => { if first != 0 { self.free_chain(first); } return None; } };
            if prev != 0 { self.fat_set(prev, c); } else { first = c; }
            prev = c;
            for i in 0..self.spc as usize {
                let mut s = [0u8; 512];
                let lo = k * cb + i * 512;
                if lo < data.len() { let hi = (lo + 512).min(data.len()); s[..hi - lo].copy_from_slice(&data[lo..hi]); }
                if !self.write_sec(self.cluster_sector(c) + i as u64, &s) { self.free_chain(first); return None; }
            }
        }
        Some(first)
    }

    fn dir_sectors(&mut self, cluster: Option<u32>) -> Option<Vec<u64>> {
        let mut v = Vec::new();
        match cluster {
            None if self.kind != Kind::Fat32 => { for i in 0..self.root_dir_sectors { v.push(self.root_dir_start + i); } }
            c => {
                let mut cur = c.unwrap_or(self.root_cluster);
                let mut hops = 0u32;
                loop {
                    for i in 0..self.spc { v.push(self.cluster_sector(cur) + i); }
                    hops += 1;
                    if hops > self.clusters { break; }
                    match self.next_cluster(cur) { Some(n) => cur = n, None => break }
                }
            }
        }
        Some(v)
    }

    fn update_entry(&mut self, dir: Option<u32>, idx: usize, f: impl FnOnce(&mut [u8])) -> bool {
        let secs = match self.dir_sectors(dir) { Some(s) => s, None => return false };
        let si = idx / 16;
        if si >= secs.len() { return false; }
        let mut s = [0u8; 512];
        if !blk_read_dev(self.dev, secs[si], &mut s) { return false; }
        let o = (idx % 16) * 32;
        f(&mut s[o..o + 32]);
        self.write_sec(secs[si], &s)
    }

    /// Index of a free 32-byte slot in the directory, growing a cluster-chain directory when full.
    fn find_free_slot(&mut self, dir: Option<u32>) -> Option<usize> {
        let raw = self.read_dir_bytes(dir)?;
        for (i, e) in raw.chunks_exact(32).enumerate() { if e[0] == 0x00 || e[0] == 0xE5 { return Some(i); } }
        if dir.is_none() && self.kind != Kind::Fat32 { return None; } // the fixed FAT12/16 root cannot grow
        let n = raw.len() / 32;
        let mut last = dir.unwrap_or(self.root_cluster);
        let mut hops = 0u32;
        while let Some(nx) = self.next_cluster(last) { last = nx; hops += 1; if hops > self.clusters { return None; } }
        let c = self.alloc_cluster()?;
        if !self.zero_cluster(c) { self.free_chain(c); return None; }
        self.fat_set(last, c);
        Some(n)
    }

    /// 8.3 form of a new name (11 bytes + NT case flags), or None if it needs a VFAT long-name entry.
    fn short_name(name: &str) -> Option<([u8; 11], u8)> {
        if name.is_empty() || name == "." || name == ".." { return None; }
        let (base, ext) = match name.rfind('.') { Some(i) => (&name[..i], &name[i + 1..]), None => (name, "") };
        if base.is_empty() || base.len() > 8 || ext.len() > 3 || base.contains('.') { return None; }
        let ok = |s: &str| s.bytes().all(|c| c.is_ascii_alphanumeric() || b"$%'-_@~`!(){}^#&".contains(&c));
        if !ok(base) || !ok(ext) { return None; }
        let case = |s: &str| -> Option<bool> { // Some(lower?) ; None = mixed
            let (l, u) = (s.bytes().any(|c| c.is_ascii_lowercase()), s.bytes().any(|c| c.is_ascii_uppercase()));
            if l && u { None } else { Some(l) }
        };
        let (bl, el) = (case(base)?, case(ext)?);
        let mut out = [b' '; 11];
        for (i, c) in base.bytes().enumerate() { out[i] = c.to_ascii_uppercase(); }
        for (i, c) in ext.bytes().enumerate() { out[8 + i] = c.to_ascii_uppercase(); }
        Some((out, (if bl { 0x08 } else { 0 }) | (if el { 0x10 } else { 0 })))
    }

    fn create_entry(&mut self, dir: Option<u32>, name: &str, cluster: u32, size: u32, attr: u8) -> bool {
        let (sn, nt) = match Self::short_name(name) { Some(x) => x, None => return false };
        let idx = match self.find_free_slot(dir) { Some(i) => i, None => return false };
        self.update_entry(dir, idx, |e| {
            e.fill(0);
            e[0..11].copy_from_slice(&sn);
            e[11] = attr; e[12] = nt;
            e[16..18].copy_from_slice(&0x0021u16.to_le_bytes()); e[24..26].copy_from_slice(&0x0021u16.to_le_bytes()); // 1980-01-01 (no RTC use)
            e[20..22].copy_from_slice(&((cluster >> 16) as u16).to_le_bytes());
            e[26..28].copy_from_slice(&(cluster as u16).to_le_bytes());
            e[28..32].copy_from_slice(&size.to_le_bytes());
        })
    }

    fn split(rel: &str) -> (&str, &str) { match rel.rfind('/') { Some(i) => (&rel[..i], &rel[i + 1..]), None => ("", rel) } }

    fn parent_dir(&mut self, rel: &str) -> Option<Option<u32>> {
        let (p, _) = Self::split(rel);
        let d = self.lookup(p)?;
        if !d.is_dir { return None; }
        Some(if d.cluster == 0 { None } else { Some(d.cluster) })
    }

    /// Create or replace the file `rel` with `data`.
    fn write_file(&mut self, rel: &str, data: &[u8]) -> bool {
        if !self.rw || data.len() > MAX_FILE { return false; }
        let (_, name) = Self::split(rel);
        let dir = match self.parent_dir(rel) { Some(d) => d, None => return false };
        let list = match self.list(dir) { Some(l) => l, None => return false };
        let existing = list.into_iter().find(|e| e.name.eq_ignore_ascii_case(name));
        if let Some(e) = &existing { if e.is_dir { return false; } } else if Self::short_name(name).is_none() { return false; }
        let first = match self.write_chain(data) { Some(c) => c, None => return false };
        match existing {
            Some(e) => {
                let ok = self.update_entry(e.dir, e.idx, |b| {
                    b[20..22].copy_from_slice(&((first >> 16) as u16).to_le_bytes());
                    b[26..28].copy_from_slice(&(first as u16).to_le_bytes());
                    b[28..32].copy_from_slice(&(data.len() as u32).to_le_bytes());
                });
                if !ok { if first != 0 { self.free_chain(first); } return false; }
                if e.cluster >= 2 { self.free_chain(e.cluster); } // old data only after the entry points at the new data
                true
            }
            None => { if self.create_entry(dir, name, first, data.len() as u32, 0x20) { true } else { if first != 0 { self.free_chain(first); } false } }
        }
    }

    /// Mark the directory entry (and its long-name fragments) deleted and release its clusters.
    fn remove_entry(&mut self, e: &DirEnt) -> bool {
        let raw = match self.read_dir_bytes(e.dir) { Some(r) => r, None => return false };
        let mut i = e.idx;
        if !self.update_entry(e.dir, i, |b| b[0] = 0xE5) { return false; }
        while i > 0 && raw[(i - 1) * 32 + 11] == 0x0F && raw[(i - 1) * 32] != 0xE5 {
            i -= 1;
            if !self.update_entry(e.dir, i, |b| b[0] = 0xE5) { return false; }
        }
        if e.cluster >= 2 { self.free_chain(e.cluster); }
        true
    }

    fn unlink(&mut self, rel: &str) -> bool {
        if !self.rw { return false; }
        match self.lookup(rel) { Some(e) if !e.is_dir && !rel.is_empty() => self.remove_entry(&e), _ => false }
    }

    fn mkdir(&mut self, rel: &str) -> bool {
        if !self.rw { return false; }
        let (_, name) = Self::split(rel);
        let dir = match self.parent_dir(rel) { Some(d) => d, None => return false };
        if Self::short_name(name).is_none() || self.lookup(rel).is_some() { return false; }
        let c = match self.alloc_cluster() { Some(c) => c, None => return false };
        if !self.zero_cluster(c) { self.free_chain(c); return false; }
        let mut s = [0u8; 512];
        for (i, nm) in [b".          ", b"..         "].iter().enumerate() {
            let o = i * 32;
            s[o..o + 11].copy_from_slice(*nm);
            s[o + 11] = 0x10;
            let cl = if i == 0 { c } else { dir.unwrap_or(0) };
            s[o + 20..o + 22].copy_from_slice(&((cl >> 16) as u16).to_le_bytes());
            s[o + 26..o + 28].copy_from_slice(&(cl as u16).to_le_bytes());
            s[o + 16..o + 18].copy_from_slice(&0x0021u16.to_le_bytes()); s[o + 24..o + 26].copy_from_slice(&0x0021u16.to_le_bytes());
        }
        if !self.write_sec(self.cluster_sector(c), &s) || !self.create_entry(dir, name, c, 0, 0x10) { self.free_chain(c); return false; }
        true
    }

    fn rmdir(&mut self, rel: &str) -> bool {
        if !self.rw || rel.is_empty() { return false; }
        let e = match self.lookup(rel) { Some(e) if e.is_dir => e, _ => return false };
        match self.list(Some(e.cluster)) { Some(l) if l.is_empty() => {} _ => return false }
        self.remove_entry(&e)
    }

    fn read_file(&mut self, e: &DirEnt) -> Option<Vec<u8>> {
        if e.is_dir || e.size as usize > MAX_FILE { return None; }
        let mut out: Vec<u8> = Vec::with_capacity(e.size as usize);
        if e.size == 0 { return Some(out); }
        let mut cur = e.cluster;
        let mut sec = [0u8; 512];
        let mut hops = 0u32;
        loop {
            for i in 0..self.spc {
                if out.len() >= e.size as usize { break; }
                if !blk_read_dev(self.dev, self.cluster_sector(cur) + i, &mut sec) { return None; }
                let take = (e.size as usize - out.len()).min(512);
                out.extend_from_slice(&sec[..take]);
            }
            if out.len() >= e.size as usize { break; }
            hops += 1;
            if hops > self.clusters { return None; } // cycle in the FAT chain
            cur = self.next_cluster(cur)?;
        }
        Some(out)
    }
}

/// If `path` is the mount point or inside it, the path relative to the volume root.
pub fn mount_rel(path: &str) -> Option<&str> {
    if !fat_mounted() { return None; }
    if path == MOUNT_POINT { return Some(""); }
    path.strip_prefix(MOUNT_POINT).and_then(|r| r.strip_prefix('/'))
}

fn with_fs<R>(f: impl FnOnce(&mut FatFs) -> Option<R>) -> Option<R> {
    let g = irq_save();
    let r = fatfs().as_mut().and_then(f);
    irq_restore(g);
    r
}

pub fn fat_stat(rel: &str) -> Option<DirEnt> { with_fs(|fs| fs.lookup(rel)) }
pub fn fat_list_dir(rel: &str) -> Option<Vec<(String, bool, usize)>> {
    with_fs(|fs| {
        let d = fs.lookup(rel)?;
        if !d.is_dir { return None; }
        let list = fs.list(if d.cluster == 0 { None } else { Some(d.cluster) })?;
        Some(list.into_iter().map(|e| (e.name, e.is_dir, e.size as usize)).collect())
    })
}
pub fn fat_read_path(rel: &str) -> Option<Vec<u8>> { with_fs(|fs| { let e = fs.lookup(rel)?; fs.read_file(&e) }) }

pub fn fat_name_ok(name: &str) -> bool { FatFs::short_name(name).is_some() }
pub fn fat_dev() -> usize { fatfs().as_ref().map_or(0, |f| f.dev) }
pub fn fat_is_rw() -> bool { fatfs().as_ref().map_or(false, |f| f.rw) }
pub fn fat_write_file(rel: &str, data: &[u8]) -> bool { with_fs(|fs| if fs.write_file(rel, data) { Some(()) } else { None }).is_some() }
pub fn fat_unlink(rel: &str) -> bool { with_fs(|fs| if fs.unlink(rel) { Some(()) } else { None }).is_some() }
pub fn fat_mkdir(rel: &str) -> bool { with_fs(|fs| if fs.mkdir(rel) { Some(()) } else { None }).is_some() }
pub fn fat_rmdir(rel: &str) -> bool { with_fs(|fs| if fs.rmdir(rel) { Some(()) } else { None }).is_some() }
pub fn fat_umount() { let f = irq_save(); *fatfs() = None; irq_restore(f); }
