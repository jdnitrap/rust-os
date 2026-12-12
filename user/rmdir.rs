#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    let mut a = [0u8; 64];
    let n = getarg(&mut a);
    let p = core::str::from_utf8(&a[..n]).unwrap_or("");
    if !rmdir(p) { write("rmdir: failed (not an empty tmpfs directory)\n"); }
}
