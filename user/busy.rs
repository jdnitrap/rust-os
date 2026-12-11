#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    write("  [busy] spinning forever (no syscalls)\n");
    let mut x = 0u64;
    loop { x = x.wrapping_add(1); unsafe { core::ptr::write_volatile(&mut x, x); } }
}
