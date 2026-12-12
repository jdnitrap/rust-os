#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    // uniq [-c] [file]  -- collapse consecutive duplicate lines
    let mut a = [0u8; 64]; let n = getarg(&mut a);
    let s = core::str::from_utf8(&a[..n]).unwrap_or("");
    let mut count = false; let mut file = "";
    for t in s.split(' ').filter(|t| !t.is_empty()) { if t == "-c" { count = true; } else { file = t; } }
    let fd = match input_fd(file) { Some(f) => f, None => { write("uniq: no such file\n"); exit_code(1); } };
    let mut prev = [0u8; 256]; let mut pl = 0usize; let mut have = false; let mut c = 0u64;
    let emit = |line: &[u8], c: u64| { if count { write_dec(c); write(" "); } write_bytes(line); write("\n"); };
    for_each_line(fd, |line| {
        if have && line == &prev[..pl] { c += 1; }
        else { if have { emit(&prev[..pl], c); } prev[..line.len()].copy_from_slice(line); pl = line.len(); have = true; c = 1; }
    });
    if have { emit(&prev[..pl], c); }
}
