#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    let r = syscall(17, 0, 0, 0);
    if r == u64::MAX { write("sync: failed (no disk?)\n"); } else { write("synced "); write_dec(r); write(" file(s)\n"); }
}
