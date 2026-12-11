#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    let mut b = [0u8; 64];
    let mut i = 0;
    while let Some(n) = taskinfo(i, &mut b) {
        write_bytes(&b[..n]);
        write("\n");
        i += 1;
    }
}
