#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    const N: usize = 256 * 1024;
    let p = match sbrk(N as u64) { Some(p) => p, None => { write("memtest: sbrk failed\n"); return; } };
    let s = unsafe { core::slice::from_raw_parts_mut(p, N) };
    for (i, b) in s.iter_mut().enumerate() { *b = (i % 251) as u8; }
    let mut ok = true;
    for (i, b) in s.iter().enumerate() { if *b != (i % 251) as u8 { ok = false; break; } }
    write("memtest: 256 KiB heap pattern ");
    write(if ok { "OK\n" } else { "FAILED\n" });
    let r = sbrk(32 << 20);
    write("memtest: oversize sbrk ");
    write(if r.is_none() { "refused (good)\n" } else { "granted (BAD)\n" });
}
