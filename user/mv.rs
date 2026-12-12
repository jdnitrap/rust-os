#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    let mut a = [0u8; 128];
    let n = getarg(&mut a);
    let line = core::str::from_utf8(&a[..n]).unwrap_or("");
    let mut it = line.split(' ').filter(|x| !x.is_empty());
    let (src, dst) = match (it.next(), it.next()) { (Some(s), Some(d)) => (s, d), _ => { write("usage: mv SRC DST\n"); return; } };
    let s = match open(src, O_READ) { Some(f) => f, None => { write("mv: no such file\n"); return; } };
    let d = match open(dst, O_WRITE) { Some(f) => f, None => { close(s); write("mv: cannot create destination\n"); return; } };
    let mut buf = [0u8; 512];
    loop {
        match read(s, &mut buf) {
            Some(0) => break,
            Some(n) => { if write_fd(d, &buf[..n]) != Some(n) { write("mv: write failed\n"); close(s); close(d); return; } }
            None => { write("mv: read failed\n"); close(s); close(d); return; }
        }
    }
    close(s); close(d);
    if !unlink(src) { write("mv: copied, but could not remove source (read-only?)\n"); }
}
