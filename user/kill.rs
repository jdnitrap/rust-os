#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    let mut a = [0u8; 16];
    let n = getarg(&mut a);
    let s = core::str::from_utf8(&a[..n]).unwrap_or("");
    let mut sig = 0u64;
    let mut pid = 0u64;
    for tok in s.split(' ').filter(|t| !t.is_empty()) {
        if let Some(rest) = tok.strip_prefix('-') {
            for &c in rest.as_bytes() { if c.is_ascii_digit() { sig = sig * 10 + (c - b'0') as u64; } }
        } else {
            for &c in tok.as_bytes() { if c.is_ascii_digit() { pid = pid * 10 + (c - b'0') as u64; } }
        }
    }
    if !kill_sig(pid, sig) { write("kill: no such process\n"); }
}
