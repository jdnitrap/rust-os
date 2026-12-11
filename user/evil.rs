#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    write("  [evil] reading kernel memory...\n");
    let v = unsafe { core::ptr::read_volatile(0x100000 as *const u64) };
    write_dec(v);
}
