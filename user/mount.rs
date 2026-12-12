#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    // mount <disk> [rw]   -- FAT data disk at /mnt/data (needs the mount capability)
    let mut a = [0u8; 32]; let n = getarg(&mut a);
    let s = core::str::from_utf8(&a[..n]).unwrap_or("").trim();
    let mut it = s.split_whitespace();
    let dev = it.next().and_then(|d| d.parse::<u64>().ok()).unwrap_or(0);
    let rw = it.next() == Some("rw");
    if dev == 0 { write("usage: mount <disk 1..> [rw]\n"); exit_code(2); }
    if syscall(65, dev, rw as u64, 0) == u64::MAX { write("mount: failed (no such disk, not FAT, already mounted, or no mount capability)\n"); exit_code(1); }
    write("mounted disk "); write_dec(dev); write(if rw { " read-write at /mnt/data\n" } else { " read-only at /mnt/data\n" });
}
