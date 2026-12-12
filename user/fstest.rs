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
    let f = open("tmp/fstest.dat", O_WRITE).unwrap_or_else(|| fail("create"));
    let mut off = 0;
    while off < N {
        let mut c = [0u8; 100];
        fill(&mut c, off);
        if write_fd(f, &c) != Some(100) { fail("write"); }
        off += 100;
    }
    close(f);
    // append 100 more bytes
    let f = open("tmp/fstest.dat", O_APPEND).unwrap_or_else(|| fail("append-open"));
    let mut c = [0u8; 100];
    fill(&mut c, N);
    if write_fd(f, &c) != Some(100) { fail("append"); }
    close(f);
    // read back in odd-sized chunks and verify
    let f = open("tmp/fstest.dat", O_READ).unwrap_or_else(|| fail("read-open"));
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
    let f = open("tmp/fstest.dat", O_WRITE).unwrap_or_else(|| fail("trunc-open")); close(f);
    let f = open("tmp/fstest.dat", O_READ).unwrap_or_else(|| fail("trunc-read"));
    if read(f, &mut b) != Some(0) { fail("trunc-empty"); }
    close(f);
    if !unlink("tmp/fstest.dat") { fail("unlink"); }
    if open("tmp/fstest.dat", O_READ).is_some() { fail("gone"); }
    // read-only system image (docs/LAYOUT.md): /etc and /bin are not writable, no top-level files
    let mut orig = [0u8; 8];
    let f = open("etc/motd", O_READ).unwrap_or_else(|| fail("motd-open"));
    if read(f, &mut orig) != Some(8) { fail("motd-read"); }
    close(f);
    if &orig != b"Welcome " { fail("motd-content"); }
    if open("etc/motd", O_WRITE).is_some() { fail("etc-writable"); }
    if open("etc/newfile", O_WRITE).is_some() { fail("etc-create"); }
    if open("bin/evil", O_APPEND).is_some() { fail("bin-writable"); }
    if mkdir("etc/sub") { fail("etc-mkdir"); }
    if open("toplevel.txt", O_WRITE).is_some() { fail("toplevel-create"); }
    // writable areas
    let f = open("home/fstest.txt", O_WRITE).unwrap_or_else(|| fail("home-create"));
    write_fd(f, b"home ok"); close(f);
    let mut b3 = [0u8; 8];
    let f = open("home/fstest.txt", O_READ).unwrap_or_else(|| fail("home-read"));
    if read(f, &mut b3) != Some(7) || &b3[..7] != b"home ok" { fail("home-content"); }
    close(f);
    unlink("home/fstest.txt");
    let f = open("state/fstest.log", O_APPEND).unwrap_or_else(|| fail("state-create"));
    close(f); unlink("state/fstest.log");
    write("fstest OK\n");
}
