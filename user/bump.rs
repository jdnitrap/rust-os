#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    // /home/boots: a persistent boot counter (one decimal number)
    let mut n = 0u64;
    if let Some(f) = open("home/boots", O_READ) {
        let mut b = [0u8; 16];
        let k = read(f, &mut b).unwrap_or(0);
        for &c in &b[..k] { if c.is_ascii_digit() { n = n * 10 + (c - b'0') as u64; } }
        close(f);
    }
    n += 1;
    if let Some(f) = open("home/boots", O_WRITE) { write_dec_fd(f, n); write_fd(f, b"\n"); close(f); }
    write("boot count: "); write_dec(n); write("\n");
}
fn write_dec_fd(fd: u64, mut v: u64) {
    let mut b = [0u8; 20]; let mut i = 20;
    if v == 0 { write_fd(fd, b"0"); return; }
    while v > 0 { i -= 1; b[i] = b'0' + (v % 10) as u8; v /= 10; }
    write_fd(fd, &b[i..]);
}
