#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn hex(b: &[u8]) { for &x in b { let h = b"0123456789abcdef"; write_bytes(&[h[(x >> 4) as usize], h[(x & 15) as usize]]); } }
fn main() {
    let mut a = [0u8; 16];
    let mut b = [0u8; 16];
    getrandom(&mut a);
    getrandom(&mut b);
    hex(&a); write("\n"); hex(&b); write("\n");
    // quick sanity: bit balance over 1 KiB should be near 50%
    let mut big = [0u8; 1024];
    getrandom(&mut big);
    let ones: u32 = big.iter().map(|x| x.count_ones()).sum();
    write("ones="); write_dec(ones as u64); write("/8192 distinct="); write(if a != b { "yes" } else { "NO" }); write("\n");
}
