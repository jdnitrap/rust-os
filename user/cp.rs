#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn copy(src: &str, dst: &str) -> bool {
    let s = match open(src, O_READ) { Some(f) => f, None => return false };
    let d = match open(dst, O_WRITE) { Some(f) => f, None => { close(s); return false; } };
    let mut buf = [0u8; 512];
    let mut ok = true;
    loop {
        match read(s, &mut buf) {
            Some(0) => break,
            Some(n) => { if write_fd(d, &buf[..n]) != Some(n) { ok = false; break; } }
            None => { ok = false; break; }
        }
    }
    close(s); close(d);
    ok
}
fn main() {
    let mut a = [0u8; 128];
    let n = getarg(&mut a);
    let line = core::str::from_utf8(&a[..n]).unwrap_or("");
    let mut it = line.split(' ').filter(|x| !x.is_empty());
    let (src, dst) = match (it.next(), it.next()) { (Some(s), Some(d)) => (s, d), _ => { write("usage: cp SRC DST\n"); return; } };
    if !copy(src, dst) { write("cp: failed\n"); }
}
