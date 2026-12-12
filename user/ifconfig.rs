#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    let mut b = [0u8; 160];
    let n = netinfo(&mut b);
    write_bytes(&b[..n]);
    write("\n");
}
