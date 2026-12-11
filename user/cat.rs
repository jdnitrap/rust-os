#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    let mut name = [0u8; 64];
    let n = getarg(&mut name);
    let fd = if n == 0 {
        0 // stdin
    } else {
        let p = core::str::from_utf8(&name[..n]).unwrap_or("");
        match open(p, O_READ) { Some(f) => f, None => { write("cat: no such file\n"); return; } }
    };
    let mut buf = [0u8; 256];
    loop {
        match read(fd, &mut buf) {
            Some(0) | None => break,
            Some(k) => { write_bytes(&buf[..k]); }
        }
    }
}
