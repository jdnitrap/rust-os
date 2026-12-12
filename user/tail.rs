#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    // tail [-n N] [file]   (N <= 32)
    let mut a = [0u8; 96]; let n = getarg(&mut a);
    let s = core::str::from_utf8(&a[..n]).unwrap_or("");
    let mut count = 10usize; let mut file = ""; let mut it = s.split(' ').filter(|t| !t.is_empty());
    while let Some(t) = it.next() { if t == "-n" { count = it.next().and_then(parse_num).unwrap_or(10) as usize; } else { file = t; } }
    if count > 32 { count = 32; }
    let fd = match input_fd(file) { Some(f) => f, None => { write("tail: no such file\n"); exit_code(1); } };
    let mut ring = [[0u8; 160]; 32]; let mut rl = [0usize; 32]; let mut total = 0usize;
    for_each_line(fd, |line| { let k = total % 32; let l = line.len().min(160); ring[k][..l].copy_from_slice(&line[..l]); rl[k] = l; total += 1; });
    let start = total.saturating_sub(count);
    for i in start..total { let k = i % 32; write_bytes(&ring[k][..rl[k]]); write("\n"); }
}
