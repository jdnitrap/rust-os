#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    let mut buf = [0u8; 512];
    let mut skip = 0usize;
    loop {
        match klog(&mut buf, skip) {
            None => { write("dmesg: permission denied (needs the log capability)\n"); return; }
            Some(0) => break,
            Some(n) => { write_bytes(&buf[..n]); skip += n; }
        }
    }
}
