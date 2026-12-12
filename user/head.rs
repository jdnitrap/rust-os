#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    // head [-n N] [file]
    let mut a = [0u8; 96]; let n = getarg(&mut a);
    let s = core::str::from_utf8(&a[..n]).unwrap_or("");
    let mut count = 10u64; let mut file = ""; let mut it = s.split(' ').filter(|t| !t.is_empty());
    while let Some(t) = it.next() { if t == "-n" { count = it.next().and_then(parse_num).unwrap_or(10); } else { file = t; } }
    let fd = match input_fd(file) { Some(f) => f, None => { write("head: no such file\n"); exit_code(1); } };
    let mut seen = 0u64;
    for_each_line(fd, |line| { if seen < count { write_bytes(line); write("\n"); } seen += 1; });
}
