#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    write("Hello from a real ELF user program!\n");
    let mut a = [0u8; 64];
    let n = getarg(&mut a);
    if n > 0 { write("args: "); write_bytes(&a[..n]); write("\n"); }
}
