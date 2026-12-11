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
    for i in 1..=max { write_dec(i); write("\n"); }
}
