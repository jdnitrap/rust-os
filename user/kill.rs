#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    let mut a = [0u8; 16];
    let n = getarg(&mut a);
    let mut pid = 0u64;
    for &c in &a[..n] { if c.is_ascii_digit() { pid = pid * 10 + (c - b'0') as u64; } }
    if !kill(pid) { write("kill: no such process\n"); }
}
