#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    let mut i = 0u64;
    loop {
        write("  [forever] alive "); write_dec(i); write("\n");
        i += 1;
        sleep(50);
    }
}
