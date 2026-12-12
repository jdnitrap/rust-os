#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    if syscall(66, 0, 0, 0) == u64::MAX { write("umount: failed (not mounted, files open for writing, or no mount capability)\n"); exit_code(1); }
    write("unmounted /mnt/data\n");
}
