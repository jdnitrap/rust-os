#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    let (mut lines, mut words, mut bytes) = (0u64, 0u64, 0u64);
    let mut inword = false;
    let mut buf = [0u8; 256];
    loop {
        match read(0, &mut buf) {
            Some(0) | None => break,
            Some(k) => {
                bytes += k as u64;
                for &c in &buf[..k] {
                    if c == b'\n' { lines += 1; }
                    if c == b' ' || c == b'\n' || c == b'\t' { inword = false; } else if !inword { inword = true; words += 1; }
                }
            }
        }
    }
    write_dec(lines); write(" "); write_dec(words); write(" "); write_dec(bytes); write("\n");
}
