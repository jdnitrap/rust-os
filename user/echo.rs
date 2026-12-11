#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    let mut a = [0u8; 128];
    let n = getarg(&mut a);
    write_bytes(&a[..n]);
    write("\n");
}
