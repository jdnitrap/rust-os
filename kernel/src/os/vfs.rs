#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;
use alloc::collections::{BTreeMap, BTreeSet, VecDeque};
use alloc::string::String;
use alloc::vec::Vec;

// Writable tmpfs layered over the read-only initrd, per-process file descriptors, pipes.

pub static mut TMPFS: BTreeMap<String, Vec<u8>> = BTreeMap::new();
/// Explicit (tmpfs) directories; initrd directories are implied by the tar paths.
pub static mut DIRS: BTreeSet<String> = BTreeSet::new();
/// Set whenever persisted data may have changed; the sync daemon clears it after writing the disk.
pub static FS_DIRTY: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
pub fn mark_dirty() { FS_DIRTY.store(true, core::sync::atomic::Ordering::Relaxed); }

pub struct Pipe {
    pub buf: VecDeque<u8>,
    pub readers: usize,
    pub writers: usize,
}
pub static mut PIPES: Vec<Option<Pipe>> = Vec::new();
const PIPE_CAP: usize = 4096;

pub enum Fd {
    Console,
    /// file on tmpfs (by name) or initrd (data = Some)
    File { name: String, data: Option<&'static [u8]>, off: usize, write: bool, append: bool },
    PipeR(usize),
    PipeW(usize),
    Udp(usize),
    Tcp(usize),
    /// Read-only file from a mounted volume, read into memory at open (shared between dup'd descriptors).
    Blob { data: alloc::sync::Arc<Vec<u8>>, off: usize },
    /// Write-opened file on a read-write mounted volume: buffered in memory, written back when the last descriptor closes.
    Fat { id: usize, off: usize, append: bool },
}

impl Clone for Fd {
    fn clone(&self) -> Fd {
        match self {
            Fd::Console => Fd::Console,
            Fd::File { name, data, off, write, append } => Fd::File { name: name.clone(), data: *data, off: *off, write: *write, append: *append },
            Fd::PipeR(id) => { pipe_adj(*id, 1, 0); Fd::PipeR(*id) }
            Fd::PipeW(id) => { pipe_adj(*id, 0, 1); Fd::PipeW(*id) }
            Fd::Udp(id) => { udp_ref(*id, 1); Fd::Udp(*id) }
            Fd::Tcp(id) => { tcp_ref(*id); Fd::Tcp(*id) }
            Fd::Blob { data, off } => Fd::Blob { data: data.clone(), off: *off },
            Fd::Fat { id, off, append } => { fatfile_ref(*id); Fd::Fat { id: *id, off: *off, append: *append } }
        }
    }
}

impl Drop for Fd {
    fn drop(&mut self) {
        match self {
            Fd::PipeR(id) => pipe_adj(*id, -1, 0),
            Fd::PipeW(id) => pipe_adj(*id, 0, -1),
            Fd::Udp(id) => udp_ref(*id, -1),
            Fd::Tcp(id) => tcp_unref(*id),
            Fd::Fat { id, .. } => fatfile_unref(*id),
            _ => {}
        }
    }
}

fn pipe_adj(id: usize, dr: isize, dw: isize) {
    let f = irq_save();
    unsafe {
        let pipes = &mut *core::ptr::addr_of_mut!(PIPES);
        if let Some(Some(p)) = pipes.get_mut(id) {
            p.readers = (p.readers as isize + dr) as usize;
            p.writers = (p.writers as isize + dw) as usize;
            if p.readers == 0 && p.writers == 0 { pipes[id] = None; }
        }
    }
    irq_restore(f);
}

/// New pipe with one reader and one writer reference.
pub fn pipe_new() -> Option<usize> {
    let f = irq_save();
    let id = unsafe {
        let pipes = &mut *core::ptr::addr_of_mut!(PIPES);
        if pipes.iter().filter(|x| x.is_some()).count() >= 256 { irq_restore(f); return None; }
        let p = Pipe { buf: VecDeque::new(), readers: 1, writers: 1 };
        match pipes.iter().position(|x| x.is_none()) {
            Some(i) => { pipes[i] = Some(p); i }
            None => { pipes.push(Some(p)); pipes.len() - 1 }
        }
    };
    irq_restore(f);
    Some(id)
}

pub fn vfs_read_all(name: &str) -> Option<Vec<u8>> {
    if let Some(rel) = mount_rel(name) { return fat_read_path(rel); }
    unsafe {
        if let Some(v) = (&*core::ptr::addr_of!(TMPFS)).get(name) { return Some(v.clone()); }
    }
    fs_find(name).map(|d| d.to_vec())
}

pub fn vfs_exists(name: &str) -> bool {
    if let Some(rel) = mount_rel(name) { return fat_stat(rel).map_or(false, |e| !e.is_dir); }
    unsafe { (&*core::ptr::addr_of!(TMPFS)).contains_key(name) || fs_find(name).is_some() }
}

/// All files (tmpfs shadows initrd entries of the same name).
pub fn vfs_list() -> Vec<(String, usize)> {
    let mut out: Vec<(String, usize)> = Vec::new();
    fs_for_each(|n, d| {
        if unsafe { !(&*core::ptr::addr_of!(TMPFS)).contains_key(n) } { out.push((String::from(n), d.len())); }
    });
    unsafe { for (k, v) in (&*core::ptr::addr_of!(TMPFS)).iter() { out.push((k.clone(), v.len())); } }
    out.sort();
    out
}

// ---- files open for writing on a mounted FAT volume ----
struct FatFile { rel: String, buf: Vec<u8>, refs: usize, dirty: bool, gone: bool }
static mut FATFILES: Vec<Option<FatFile>> = Vec::new();
fn fatfiles() -> &'static mut Vec<Option<FatFile>> { unsafe { &mut *core::ptr::addr_of_mut!(FATFILES) } }

fn fatfile_ref(id: usize) {
    let f = irq_save();
    if let Some(Some(ff)) = fatfiles().get_mut(id) { ff.refs += 1; }
    irq_restore(f);
}

fn fatfile_unref(id: usize) {
    let f = irq_save();
    let last = match fatfiles().get_mut(id) {
        Some(slot @ Some(_)) => {
            let ff = slot.as_mut().unwrap();
            ff.refs -= 1;
            if ff.refs == 0 { slot.take() } else { None }
        }
        _ => None,
    };
    if let Some(ff) = last {
        if ff.dirty && !ff.gone && !fat_write_file(&ff.rel, &ff.buf) { kprintln!("[FAT] write-back of /{}/{} failed (volume full or error): data lost", MOUNT_POINT, ff.rel); }
    }
    irq_restore(f);
}

/// Number of files open for writing on the mounted volume (umount refuses while any exist).
pub fn fatfiles_open() -> usize {
    fatfiles().iter().filter(|s| s.is_some()).count()
}

fn fatfile_open(rel: &str, append: bool) -> Option<usize> {
    let f = irq_save();
    let r = (|| {
        let t = fatfiles();
        if let Some(id) = t.iter().position(|s| s.as_ref().map_or(false, |ff| ff.rel == rel && !ff.gone)) {
            let ff = t[id].as_mut().unwrap();
            ff.refs += 1;
            if !append { ff.buf.clear(); ff.dirty = true; }
            return Some(id);
        }
        let existing = fat_stat(rel);
        if let Some(e) = &existing { if e.is_dir { return None; } }
        let buf = if append { match &existing { Some(_) => fat_read_path(rel)?, None => Vec::new() } } else { Vec::new() };
        // create/truncate now: name problems and a full directory are reported at open() time
        if !append || existing.is_none() { if !fat_write_file(rel, &[]) { return None; } }
        let ff = FatFile { rel: String::from(rel), buf, refs: 1, dirty: false, gone: false };
        match t.iter().position(|s| s.is_none()) { Some(i) => { t[i] = Some(ff); Some(i) } None => { t.push(Some(ff)); Some(t.len() - 1) } }
    })();
    irq_restore(f);
    r
}

pub fn vfs_unlink(name: &str) -> bool {
    if let Some(rel) = mount_rel(name) {
        let f = irq_save();
        let ok = fat_unlink(rel);
        if ok { for s in fatfiles().iter_mut().flatten() { if s.rel == rel { s.gone = true; } } }
        irq_restore(f);
        return ok;
    }
    mark_dirty();
    let f = irq_save();
    let r = unsafe { (&mut *core::ptr::addr_of_mut!(TMPFS)).remove(name).is_some() };
    irq_restore(f);
    r
}

/// flags: 0 = read, 1 = write (create/truncate), 2 = append (create)
pub fn vfs_open(name: &str, flags: u64) -> Option<Fd> {
    if name.is_empty() || name.len() > 64 || is_dir(name) { return None; }
    if flags != 0 && (!writable_path(name) || !is_dir(parent_of(name))) { return None; } // RO system, writable /home /state /tmp
    if let Some(rel) = mount_rel(name) {
        if flags != 0 { return fatfile_open(rel, flags == 2).map(|id| Fd::Fat { id, off: 0, append: flags == 2 }); } // only reached when the volume is rw
        let e = fat_stat(rel)?;
        if e.is_dir { return None; }
        let data = fat_read_path(rel)?;
        return Some(Fd::Blob { data: alloc::sync::Arc::new(data), off: 0 });
    }
    if flags != 0 { mark_dirty(); }
    let f = irq_save();
    let r = unsafe {
        let fs = &mut *core::ptr::addr_of_mut!(TMPFS);
        match flags {
            0 => {
                if fs.contains_key(name) {
                    Some(Fd::File { name: String::from(name), data: None, off: 0, write: false, append: false })
                } else {
                    fs_find(name).map(|d| Fd::File { name: String::from(name), data: Some(d), off: 0, write: false, append: false })
                }
            }
            1 | 2 => {
                if flags == 1 { fs.insert(String::from(name), Vec::new()); }
                else if !fs.contains_key(name) {
                    let init = fs_find(name).map(|d| d.to_vec()).unwrap_or_default();
                    fs.insert(String::from(name), init);
                }
                Some(Fd::File { name: String::from(name), data: None, off: 0, write: true, append: flags == 2 })
            }
            _ => None,
        }
    };
    irq_restore(f);
    r
}

/// Read up to `buf.len()` bytes. Blocks on pipes/console until data or EOF. Returns bytes (0 = EOF).
pub fn fd_read(fd: &mut Fd, buf: &mut [u8]) -> Option<usize> {
    match fd {
        Fd::Console => loop {
            let mut n = 0;
            while n < buf.len() {
                match console_getc() { Some(c) => { buf[n] = c; n += 1; } None => break }
            }
            if n > 0 { return Some(n); }
            if cur_interrupted() { return None; }
            sleep_ticks(1);
        },
        Fd::File { name, data, off, write, .. } => {
            if *write { return None; }
            let f = irq_save();
            let n = unsafe {
                let src: &[u8] = match data {
                    Some(d) => d,
                    None => match (&*core::ptr::addr_of!(TMPFS)).get(name.as_str()) { Some(v) => v.as_slice(), None => &[] },
                };
                let avail = src.len().saturating_sub(*off);
                let n = core::cmp::min(avail, buf.len());
                buf[..n].copy_from_slice(&src[*off..*off + n]);
                n
            };
            *off += n;
            irq_restore(f);
            Some(n)
        }
        Fd::PipeR(id) => loop {
            let f = irq_save();
            let (n, eof) = unsafe {
                match (&mut *core::ptr::addr_of_mut!(PIPES)).get_mut(*id) {
                    Some(Some(p)) => {
                        let mut n = 0;
                        while n < buf.len() {
                            match p.buf.pop_front() { Some(b) => { buf[n] = b; n += 1; } None => break }
                        }
                        (n, p.writers == 0)
                    }
                    _ => (0, true),
                }
            };
            irq_restore(f);
            if n > 0 { return Some(n); }
            if eof { return Some(0); }
            if cur_interrupted() { return None; }
            sleep_ticks(1);
        },
        Fd::Tcp(id) => tcp_read(*id, buf),
        Fd::Fat { .. } => None, // write-only descriptor
        Fd::Blob { data, off } => {
            let n = core::cmp::min(buf.len(), data.len().saturating_sub(*off));
            buf[..n].copy_from_slice(&data[*off..*off + n]);
            *off += n;
            Some(n)
        }
        Fd::PipeW(_) | Fd::Udp(_) => None,
    }
}

pub fn fd_write(fd: &mut Fd, data: &[u8]) -> Option<usize> {
    match fd {
        Fd::Console => {
            let f = irq_save();
            for &b in data { com1_write_byte(b); }
            irq_restore(f);
            Some(data.len())
        }
        Fd::File { name, off, write, append, data: d } => {
            if !*write || d.is_some() { return None; }
            mark_dirty();
            let f = irq_save();
            let r = unsafe {
                match (&mut *core::ptr::addr_of_mut!(TMPFS)).get_mut(name.as_str()) {
                    Some(v) => {
                        if *append { *off = v.len(); }
                        if *off > v.len() { v.resize(*off, 0); }
                        let end = *off + data.len();
                        if end > v.len() { v.resize(end, 0); }
                        v[*off..end].copy_from_slice(data);
                        *off = end;
                        Some(data.len())
                    }
                    None => None, // unlinked while open
                }
            };
            irq_restore(f);
            r
        }
        Fd::Fat { id, off, append } => {
            let f = irq_save();
            let r = {
                match fatfiles().get_mut(*id) {
                    Some(Some(ff)) if !ff.gone => {
                        if *append { *off = ff.buf.len(); }
                        let end = *off + data.len();
                        if end > (32 << 20) { None } else {
                            if *off > ff.buf.len() { ff.buf.resize(*off, 0); }
                            if end > ff.buf.len() { ff.buf.resize(end, 0); }
                            ff.buf[*off..end].copy_from_slice(data);
                            *off = end; ff.dirty = true;
                            Some(data.len())
                        }
                    }
                    _ => None,
                }
            };
            irq_restore(f);
            r
        }
        Fd::PipeW(id) => {
            let mut sent = 0;
            while sent < data.len() {
                let f = irq_save();
                let st = unsafe {
                    match (&mut *core::ptr::addr_of_mut!(PIPES)).get_mut(*id) {
                        Some(Some(p)) => {
                            if p.readers == 0 { Err(()) } else {
                                while sent < data.len() && p.buf.len() < PIPE_CAP { p.buf.push_back(data[sent]); sent += 1; }
                                Ok(())
                            }
                        }
                        _ => Err(()),
                    }
                };
                irq_restore(f);
                if st.is_err() { return None; } // broken pipe
                if sent < data.len() { if cur_interrupted() { return None; } sleep_ticks(1); }
            }
            Some(sent)
        }
        Fd::Tcp(id) => tcp_write(*id, data),
        Fd::PipeR(_) | Fd::Udp(_) | Fd::Blob { .. } => None,
    }
}

/// Drop all fds of task `idx` (closes pipe ends so readers see EOF).
pub fn close_all_fds(idx: usize) {
    let f = irq_save();
    let taken = {
        let tasks = tasks();
        core::mem::take(&mut tasks[idx].fds)
    };
    irq_restore(f);
    drop(taken);
}

pub fn default_fds() -> Vec<Option<Fd>> {
    alloc::vec![Some(Fd::Console), Some(Fd::Console), Some(Fd::Console)]
}

// ---- persistence: crash-consistent snapshot store on the virtio-blk disk ----
// Two slots (A/B). sector 0 = commit record A, sector 1 = commit record B; payload A at sector 2.., payload B at 2+R..,
// R = (sectors-2)/2.  A sync writes the *inactive* slot's payload, then its commit record last:
//   commit record = "RUSTFS02" | seq u64 | payload_len u32 | nfiles u32 | checksum u32 (28 bytes, one sector).
// A power cut before the commit record leaves the previous snapshot untouched; load picks the valid record with the
// highest sequence number whose payload checksum matches. (Assumes a 512-byte sector write is atomic.)
// payload = repeated { name_len u16, name, data_len u32, data }   (data_len == u32::MAX marks a directory)

use core::sync::atomic::{AtomicU64, AtomicU8, Ordering};
static CUR_SLOT: AtomicU8 = AtomicU8::new(255); // slot holding the newest committed snapshot (255 = none yet)
static CUR_SEQ: AtomicU64 = AtomicU64::new(0);
pub static SYNC_COUNT: AtomicU64 = AtomicU64::new(0);

fn csum(b: &[u8]) -> u32 {
    let mut a: u32 = 1;
    let mut s: u32 = 0;
    for &x in b { a = (a + x as u32) % 65521; s = (s + a) % 65521; }
    (s << 16) | a
}

fn slot_base(slot: u8) -> u64 { 2 + slot as u64 * ((blk_sectors() - 2) / 2) }
fn slot_capacity_sectors() -> u64 { (blk_sectors() - 2) / 2 }

fn serialize_fs() -> (Vec<u8>, u32) {
    let mut payload: Vec<u8> = Vec::new();
    let mut n = 0u32;
    let f = irq_save();
    unsafe {
        for (name, data) in (&*core::ptr::addr_of!(TMPFS)).iter() {
            if !persisted_path(name) { continue; }
            payload.extend_from_slice(&(name.len() as u16).to_le_bytes());
            payload.extend_from_slice(name.as_bytes());
            payload.extend_from_slice(&(data.len() as u32).to_le_bytes());
            payload.extend_from_slice(data);
            n += 1;
        }
        for d in (&*core::ptr::addr_of!(DIRS)).iter() {
            if !persisted_path(d) || DEFAULT_DIRS.contains(&d.as_str()) { continue; }
            payload.extend_from_slice(&(d.len() as u16).to_le_bytes());
            payload.extend_from_slice(d.as_bytes());
            payload.extend_from_slice(&u32::MAX.to_le_bytes());
            n += 1;
        }
    }
    irq_restore(f);
    (payload, n)
}

/// Write all persisted files to the inactive slot, then commit. Returns the number of files saved.
pub fn disk_sync() -> Result<usize, &'static str> { disk_sync_ex(None) }

/// As `disk_sync`; with `stop_after = Some(n)` it "loses power" after writing at most `n` payload sectors and *always* before the
/// commit record (even if the whole payload was written) — test hook for crash-consistency proofs.
pub fn disk_sync_ex(stop_after: Option<usize>) -> Result<usize, &'static str> {
    if !blk_present() { return Err("no block device"); }
    FS_DIRTY.store(false, Ordering::Relaxed); // changes made *during* the sync set it again
    let (payload, n) = serialize_fs();
    let sectors = (payload.len() as u64 + 511) / 512;
    if sectors > slot_capacity_sectors() { FS_DIRTY.store(true, Ordering::Relaxed); return Err("disk too small"); }
    let cur = CUR_SLOT.load(Ordering::Relaxed);
    let target: u8 = if cur == 0 { 1 } else { 0 };
    let base = slot_base(target);
    for (i, chunk) in payload.chunks(512).enumerate() {
        if let Some(limit) = stop_after { if i >= limit { return Err("simulated power loss before commit"); } }
        let mut sec = [0u8; 512];
        sec[..chunk.len()].copy_from_slice(chunk);
        if !blk_write(base + i as u64, &sec) { FS_DIRTY.store(true, Ordering::Relaxed); return Err("disk write failed"); }
    }
    if stop_after.is_some() { return Err("simulated power loss before commit"); }
    let seq = CUR_SEQ.load(Ordering::Relaxed) + 1;
    let mut hdr = [0u8; 512];
    hdr[0..8].copy_from_slice(b"RUSTFS02");
    hdr[8..16].copy_from_slice(&seq.to_le_bytes());
    hdr[16..20].copy_from_slice(&(payload.len() as u32).to_le_bytes());
    hdr[20..24].copy_from_slice(&n.to_le_bytes());
    hdr[24..28].copy_from_slice(&csum(&payload).to_le_bytes());
    if !blk_write(target as u64, &hdr) { FS_DIRTY.store(true, Ordering::Relaxed); return Err("disk write failed"); }
    CUR_SLOT.store(target, Ordering::Relaxed);
    CUR_SEQ.store(seq, Ordering::Relaxed);
    SYNC_COUNT.fetch_add(1, Ordering::Relaxed);
    event(EV_SYNC_OK, seq, n as u64);
    Ok(n as usize)
}

fn read_payload(slot: u8, len: usize) -> Result<Vec<u8>, &'static str> {
    let base = slot_base(slot);
    let mut payload: Vec<u8> = Vec::with_capacity(len + 512);
    let mut sec = [0u8; 512];
    let mut i = 0u64;
    while payload.len() < len {
        if !blk_read(base + i, &mut sec) { return Err("disk read failed"); }
        payload.extend_from_slice(&sec);
        i += 1;
    }
    payload.truncate(len);
    Ok(payload)
}

/// Load the newest valid snapshot into tmpfs. Ok(0) = empty/unformatted disk.
pub fn disk_load() -> Result<usize, &'static str> {
    if !blk_present() { return Err("no block device"); }
    if blk_sectors() < 8 { return Err("disk too small"); }
    // candidate commit records
    let mut cands: [(u64, u8, usize, usize, u32); 2] = [(0, 0, 0, 0, 0); 2];
    let mut nc = 0;
    let mut saw_magic = false;
    for slot in 0..2u8 {
        let mut hdr = [0u8; 512];
        if !blk_read(slot as u64, &mut hdr) { return Err("disk read failed"); }
        if &hdr[0..8] != b"RUSTFS02" { continue; }
        saw_magic = true;
        let seq = u64::from_le_bytes([hdr[8], hdr[9], hdr[10], hdr[11], hdr[12], hdr[13], hdr[14], hdr[15]]);
        let len = u32::from_le_bytes([hdr[16], hdr[17], hdr[18], hdr[19]]) as usize;
        let nfiles = u32::from_le_bytes([hdr[20], hdr[21], hdr[22], hdr[23]]) as usize;
        let want = u32::from_le_bytes([hdr[24], hdr[25], hdr[26], hdr[27]]);
        if (len as u64 + 511) / 512 > slot_capacity_sectors() { continue; }
        cands[nc] = (seq, slot, len, nfiles, want); nc += 1;
    }
    if !saw_magic { return Ok(0); }
    cands[..nc].sort_by(|a, b| b.0.cmp(&a.0)); // newest first
    for &(seq, slot, len, nfiles, want) in &cands[..nc] {
        let payload = read_payload(slot, len)?;
        if csum(&payload) != want { continue; } // torn/corrupt: fall back to the older snapshot
        CUR_SLOT.store(slot, Ordering::Relaxed);
        CUR_SEQ.store(seq, Ordering::Relaxed);
        return Ok(apply_payload(&payload, nfiles));
    }
    Err("checksum mismatch")
}

fn apply_payload(payload: &[u8], nfiles: usize) -> usize {
    let mut off = 0;
    let mut loaded = 0;
    let f = irq_save();
    while off + 2 <= payload.len() && loaded < nfiles {
        let nl = u16::from_le_bytes([payload[off], payload[off + 1]]) as usize;
        off += 2;
        if off + nl + 4 > payload.len() { break; }
        let name = String::from_utf8_lossy(&payload[off..off + nl]).into_owned();
        off += nl;
        let keep = persisted_path(&name);
        let dl = u32::from_le_bytes([payload[off], payload[off + 1], payload[off + 2], payload[off + 3]]) as usize;
        off += 4;
        if dl == u32::MAX as usize {
            if keep { unsafe { (&mut *core::ptr::addr_of_mut!(DIRS)).insert(name); } }
            loaded += 1;
            continue;
        }
        if off + dl > payload.len() { break; }
        if keep { unsafe { (&mut *core::ptr::addr_of_mut!(TMPFS)).insert(name, payload[off..off + dl].to_vec()); } }
        off += dl;
        loaded += 1;
    }
    irq_restore(f);
    loaded
}

// ---- paths and directories ----

/// Resolve `path` against `cwd` (both without leading slash; "" = root); handles ".", ".." and "//".
pub fn normalize(cwd: &str, path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    let base = if path.starts_with('/') { "" } else { cwd };
    for comp in base.split('/').chain(path.split('/')) {
        match comp {
            "" | "." => {}
            ".." => { parts.pop(); }
            c => parts.push(c),
        }
    }
    parts.join("/")
}

fn parent_of(p: &str) -> &str {
    match p.rfind('/') { Some(i) => &p[..i], None => "" }
}

pub fn is_dir(p: &str) -> bool {
    if p.is_empty() { return true; }
    if p == "mnt" && fat_mounted() { return true; }
    if let Some(rel) = mount_rel(p) { return fat_stat(rel).map_or(false, |e| e.is_dir); }
    if unsafe { (&*core::ptr::addr_of!(DIRS)).contains(p) } { return true; }
    let prefix = alloc::format!("{}/", p);
    vfs_list().iter().any(|(n, _)| n.starts_with(&prefix))
        || unsafe { (&*core::ptr::addr_of!(DIRS)).iter().any(|d| d.starts_with(&prefix)) }
}

pub fn is_file(p: &str) -> bool { !p.is_empty() && vfs_exists(p) }

/// Immediate children of directory `p`: (name, is_dir, size), sorted by name.
pub fn list_dir(p: &str) -> Vec<(String, bool, usize)> {
    if p == "mnt" && fat_mounted() { return alloc::vec![(String::from("data"), true, 0)]; }
    if let Some(rel) = mount_rel(p) {
        let mut v = fat_list_dir(rel).unwrap_or_default();
        v.sort_by(|a, b| a.0.to_ascii_lowercase().cmp(&b.0.to_ascii_lowercase()));
        return v;
    }
    let prefix = if p.is_empty() { String::new() } else { alloc::format!("{}/", p) };
    let mut m: BTreeMap<String, (bool, usize)> = BTreeMap::new();
    for (n, sz) in vfs_list() {
        if let Some(rest) = n.strip_prefix(prefix.as_str()) {
            if rest.is_empty() { continue; }
            match rest.find('/') {
                Some(i) => { m.insert(String::from(&rest[..i]), (true, 0)); }
                None => { m.insert(String::from(rest), (false, sz)); }
            }
        }
    }
    unsafe {
        for d in (&*core::ptr::addr_of!(DIRS)).iter() {
            if let Some(rest) = d.strip_prefix(prefix.as_str()) {
                if rest.is_empty() { continue; }
                let first = rest.split('/').next().unwrap_or(rest);
                m.insert(String::from(first), (true, 0));
            }
        }
    }
    if p.is_empty() && fat_mounted() { m.insert(String::from("mnt"), (true, 0)); }
    m.into_iter().map(|(k, (d, s))| (k, d, s)).collect()
}

pub fn vfs_mkdir(p: &str) -> bool {
    if let Some(rel) = mount_rel(p) { return !rel.is_empty() && fat_is_rw() && is_dir(parent_of(p)) && fat_mkdir(rel); }
    mark_dirty();
    if p.is_empty() || !writable_path(p) || is_file(p) || is_dir(p) || !is_dir(parent_of(p)) { return false; }
    let f = irq_save();
    unsafe { (&mut *core::ptr::addr_of_mut!(DIRS)).insert(String::from(p)); }
    irq_restore(f);
    true
}

pub fn vfs_rmdir(p: &str) -> bool {
    if let Some(rel) = mount_rel(p) { return fat_is_rw() && fat_rmdir(rel); }
    mark_dirty();
    if !unsafe { (&*core::ptr::addr_of!(DIRS)).contains(p) } || !list_dir(p).is_empty() { return false; }
    let f = irq_save();
    unsafe { (&mut *core::ptr::addr_of_mut!(DIRS)).remove(p); }
    irq_restore(f);
    true
}

// ---- layout policy (docs/LAYOUT.md) ----
/// Directories that always exist; recreated at boot (never serialized).
pub const DEFAULT_DIRS: [&str; 3] = ["home", "state", "tmp"];

/// New files/directories may only be created under these top-level directories.
fn writable_path(p: &str) -> bool {
    if let Some(rel) = mount_rel(p) { return fat_is_rw() && !rel.is_empty(); }
    let top = p.split('/').next().unwrap_or("");
    DEFAULT_DIRS.contains(&top) && p != top
}

fn persisted_path(p: &str) -> bool {
    let top = p.split('/').next().unwrap_or("");
    top != "tmp"
}

pub fn vfs_init() {
    unsafe {
        let d = &mut *core::ptr::addr_of_mut!(DIRS);
        for n in DEFAULT_DIRS { d.insert(String::from(n)); }
    }
}
