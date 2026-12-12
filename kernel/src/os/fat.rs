#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;
use alloc::string::String;
use alloc::vec::Vec;

// Read-only FAT12/16/32 driver (with VFAT long names) for a virtio data disk, mounted at /mnt/data.
// A second, independent on-disk format behind the same VFS: the point of the mount layer. Images are produced by host tools
// (mkfs.fat / mtools) in the tests, so the reader is not validated only against our own reading of the format.
// Limits: 512-byte sectors, no partition table (whole-disk "superfloppy" volumes), ASCII names, files up to 32 MiB, no writes.

pub const MOUNT_POINT: &str = "mnt/data";
const MAX_FILE: usize = 32 << 20;

#[derive(Clone, Copy, PartialEq)]
pub enum Kind { Fat12, Fat16, Fat32 }

pub struct FatFs {
    dev: usize,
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
pub struct DirEnt { pub name: String, pub is_dir: bool, pub cluster: u32, pub size: u32 }

pub static mut FATFS: Option<FatFs> = None;

pub fn fat_mounted() -> bool { unsafe { FATFS.is_some() } }
pub fn fat_kind_name() -> &'static str {
    match unsafe { FATFS.as_ref().map(|f| f.kind) } { Some(Kind::Fat12) => "FAT12", Some(Kind::Fat16) => "FAT16", Some(Kind::Fat32) => "FAT32", None => "none" }
}

fn le16(b: &[u8], o: usize) -> u64 { u16::from_le_bytes([b[o], b[o + 1]]) as u64 }
fn le32(b: &[u8], o: usize) -> u64 { u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) as u64 }

/// Try to mount data disk `dev`. Ok(kind name) or Err(reason).
pub fn fat_mount(dev: usize) -> Result<&'static str, &'static str> {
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
        dev, kind, spc, fat_start: reserved, fat_sectors: fat_sz, root_dir_start: reserved + nfats * fat_sz, root_dir_sectors,
        root_cluster: if kind == Kind::Fat32 { le32(&s0, 44) as u32 } else { 0 }, first_data, clusters,
        cache_sector: u64::MAX, cache: [0; 512],
    };
    let f = irq_save();
    unsafe { FATFS = Some(fs); }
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
        if c < 2 || c >= self.clusters + 2 { return None; }
        let (off, mask_eoc): (u64, u32) = match self.kind {
            Kind::Fat12 => ((c as u64) + (c as u64) / 2, 0xFF8),
            Kind::Fat16 => ((c as u64) * 2, 0xFFF8),
            Kind::Fat32 => ((c as u64) * 4, 0x0FFF_FFF8),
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
        if raw >= mask_eoc || raw < 2 { None } else { Some(raw) }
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
        for e in raw.chunks_exact(32) {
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
            ents.push(DirEnt { name, is_dir: attr & 0x10 != 0, cluster: cl, size: le32(e, 28) as u32 });
        }
        Some(ents)
    }

    /// Resolve `rel` ("", "docs/notes.txt") to an entry; the root is represented by cluster 0 / is_dir.
    fn lookup(&mut self, rel: &str) -> Option<DirEnt> {
        let mut cur = DirEnt { name: String::new(), is_dir: true, cluster: 0, size: 0 };
        for comp in rel.split('/').filter(|c| !c.is_empty()) {
            if !cur.is_dir { return None; }
            let dir = if cur.cluster == 0 { None } else { Some(cur.cluster) };
            let list = self.list(dir)?;
            cur = list.into_iter().find(|e| e.name.eq_ignore_ascii_case(comp))?;
        }
        Some(cur)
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
    let r = unsafe { FATFS.as_mut().and_then(f) };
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
