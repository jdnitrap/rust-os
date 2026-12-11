#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    let mut buf = [0u8; 256];
    loop {
        match read(0, &mut buf) {
            Some(0) | None => break,
            Some(k) => { for c in buf[..k].iter_mut() { *c = c.to_ascii_uppercase(); } write_bytes(&buf[..k]); }
        }
    }
}
