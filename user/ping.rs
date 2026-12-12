#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    let mut a = [0u8; 32];
    let n = getarg(&mut a);
    let s = core::str::from_utf8(&a[..n]).unwrap_or("").trim();
    let ip = match parse_ip(s) { Some(i) => i, None => { write("usage: ping A.B.C.D\n"); return; } };
    let mut got = 0;
    for _ in 0..4 {
        match ping(ip, 200) {
            Some(t) => { got += 1; write("reply from "); write_ip(ip); write(": time="); write_dec(t * 10); write(" ms\n"); }
            None => { write("request timed out\n"); }
        }
        sleep(50);
    }
    write_dec(got); write("/4 replies\n");
}
