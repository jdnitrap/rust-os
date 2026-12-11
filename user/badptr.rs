#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    let r = syscall(1, 0x100000, 16, 0);
    write("  [badptr] write(kernel ptr) returned ");
    write_dec(if r == u64::MAX { 999 } else { r });
    write(" (999 = rejected)\n");
}
