#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

// Read-only initrd filesystem: a ustar tar archive loaded by GRUB as a Multiboot module.

pub static mut INITRD: &[u8] = &[];
static MODULE_START: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
static MODULE_END: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

pub fn fs_init(mbi: u64) {
    unsafe {
        let flags = *(mbi as *const u32);
        if flags & (1 << 3) == 0 { return; }
        let count = *((mbi + 20) as *const u32);
        let addr = *((mbi + 24) as *const u32) as u64;
        if count == 0 { return; }
        let start = *(addr as *const u32) as u64;
        let end = *((addr + 4) as *const u32) as u64;
        MODULE_START.store(start, core::sync::atomic::Ordering::Relaxed);
        MODULE_END.store(end, core::sync::atomic::Ordering::Relaxed);
        RESERVE_END = core::cmp::max(RESERVE_END, end);
    }
}

/// Point the initrd slice at the module through the direct map (call after `mm_init`, before the identity map is dropped).
pub fn fs_attach() {
    let (s, e) = (MODULE_START.load(core::sync::atomic::Ordering::Relaxed), MODULE_END.load(core::sync::atomic::Ordering::Relaxed));
    if e > s { unsafe { INITRD = core::slice::from_raw_parts(pptr::<u8>(s) as *const u8, (e - s) as usize); } }
}

fn parse_octal(b: &[u8]) -> usize {
    let mut v = 0usize;
    for &c in b {
        if c >= b'0' && c <= b'7' { v = v * 8 + (c - b'0') as usize; } else if v > 0 || c == 0 || c == b' ' { if c != b'0' { break; } }
    }
    v
}

/// Iterate regular files: callback(name, data).
pub fn fs_for_each(mut f: impl FnMut(&str, &'static [u8])) {
    let tar: &'static [u8] = unsafe { INITRD };
    let mut off = 0usize;
    while off + 512 <= tar.len() {
        let h = &tar[off..off + 512];
        if h[0] == 0 { break; }
        let nlen = h[..100].iter().position(|&c| c == 0).unwrap_or(100);
        let mut name = core::str::from_utf8(&h[..nlen]).unwrap_or("");
        if let Some(n) = name.strip_prefix("./") { name = n; }
        let size = parse_octal(&h[124..136]);
        let ty = h[156];
        let data_start = off + 512;
        if (ty == b'0' || ty == 0) && data_start + size <= tar.len() {
            f(name, &tar[data_start..data_start + size]);
        }
        off = data_start + ((size + 511) & !511);
    }
}

pub fn fs_find(want: &str) -> Option<&'static [u8]> {
    let mut found = None;
    fs_for_each(|n, d| { if n == want { found = Some(d); } });
    found
}
