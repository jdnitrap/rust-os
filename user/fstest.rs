#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn fill(b: &mut [u8], base: usize) { for (i, x) in b.iter_mut().enumerate() { *x = ((base + i) * 7 % 251) as u8; } }
fn fail(step: &str) -> ! { write("fstest FAIL at "); write(step); write("\n"); exit() }

fn main() {
    const N: usize = 10_000;
    // write a 10 KB patterned file in 100-byte chunks
    let f = open("fstest.dat", O_WRITE).unwrap_or_else(|| fail("create"));
    let mut off = 0;
    while off < N {
        let mut c = [0u8; 100];
        fill(&mut c, off);
        if write_fd(f, &c) != Some(100) { fail("write"); }
        off += 100;
    }
    close(f);
    // append 100 more bytes
    let f = open("fstest.dat", O_APPEND).unwrap_or_else(|| fail("append-open"));
    let mut c = [0u8; 100];
    fill(&mut c, N);
    if write_fd(f, &c) != Some(100) { fail("append"); }
    close(f);
    // read back in odd-sized chunks and verify
    let f = open("fstest.dat", O_READ).unwrap_or_else(|| fail("read-open"));
    let mut pos = 0;
    let mut b = [0u8; 37];
    loop {
        let n = match read(f, &mut b) { Some(n) => n, None => fail("read") };
        if n == 0 { break; }
        for i in 0..n { if b[i] != ((pos + i) * 7 % 251) as u8 { fail("verify"); } }
        pos += n;
    }
    close(f);
    if pos != N + 100 { fail("size"); }
    // truncate-on-open
    let f = open("fstest.dat", O_WRITE).unwrap_or_else(|| fail("trunc-open")); close(f);
    let f = open("fstest.dat", O_READ).unwrap_or_else(|| fail("trunc-read"));
    if read(f, &mut b) != Some(0) { fail("trunc-empty"); }
    close(f);
    if !unlink("fstest.dat") { fail("unlink"); }
    if open("fstest.dat", O_READ).is_some() { fail("gone"); }
    // copy-on-write shadow of an initrd file
    let mut orig = [0u8; 8];
    let f = open("etc/motd", O_READ).unwrap_or_else(|| fail("motd-open"));
    if read(f, &mut orig) != Some(8) { fail("motd-read"); }
    close(f);
    if &orig != b"Welcome " { fail("motd-content"); }
    let f = open("etc/motd", O_WRITE).unwrap_or_else(|| fail("shadow-open"));
    write_fd(f, b"shadowed"); close(f);
    let f = open("etc/motd", O_READ).unwrap_or_else(|| fail("shadow-read-open"));
    let mut b2 = [0u8; 8];
    read(f, &mut b2); close(f);
    if &b2 != b"shadowed" { fail("shadow-content"); }
    unlink("etc/motd");
    let f = open("etc/motd", O_READ).unwrap_or_else(|| fail("restore-open"));
    read(f, &mut b2); close(f);
    if b2 != orig { fail("restore-content"); }
    write("fstest OK\n");
}
