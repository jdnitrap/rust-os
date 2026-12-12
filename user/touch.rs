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
    match open(p, O_APPEND) { Some(f) => close(f), None => write("touch: cannot create file\n") }
}
