#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

#[inline(never)]
#[allow(unconditional_recursion)]
fn recurse(n: u64) -> u64 {
    let buf = [n as u8; 512];
    core::hint::black_box(&buf);
    recurse(n + 1) + buf[0] as u64
}
fn main() {
    write("  [stackov] recursing until the stack guard\n");
    let r = recurse(0);
    write_dec(r);
}
