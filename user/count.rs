#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    let mut a = [0u8; 16];
    let n = getarg(&mut a);
    let mut max = 0u64;
    for &c in &a[..n] { if c.is_ascii_digit() { max = max * 10 + (c - b'0') as u64; } }
    if max == 0 { max = 5; }
    for i in 1..=max {
        write("  count "); write_dec(i); write("/"); write_dec(max); write("\n");
        sleep(30);
    }
}
