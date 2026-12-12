#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    // cksum [file]: FNV-1a 64-bit checksum and size, "<16 hex digits> <bytes>"
    let mut a = [0u8; 96]; let n = getarg(&mut a);
    let path = core::str::from_utf8(&a[..n]).unwrap_or("").trim();
    let fd = match input_fd(path) { Some(f) => f, None => { write("cksum: no such file\n"); exit_code(1); } };
    let mut h: u64 = 0xcbf29ce484222325;
    let mut total = 0u64;
    let mut buf = [0u8; 512];
    loop {
        match read(fd, &mut buf) {
            Some(0) | None => break,
            Some(k) => { for &b in &buf[..k] { h ^= b as u64; h = h.wrapping_mul(0x100000001b3); } total += k as u64; }
        }
    }
    let hex = b"0123456789abcdef";
    let mut out = [0u8; 16];
    for i in 0..16 { out[i] = hex[((h >> (60 - 4 * i)) & 15) as usize]; }
    write_bytes(&out); write(" "); write_dec(total); write("\n");
}
