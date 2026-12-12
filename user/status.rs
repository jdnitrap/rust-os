#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    let mut b = [0u8; 700];
    let n = sysinfo(&mut b);
    write_bytes(&b[..n]);
}
