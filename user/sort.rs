#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    // sort [-r] [-n] [file]   (up to 128 lines of 96 bytes)
    let mut a = [0u8; 96]; let n = getarg(&mut a);
    let s = core::str::from_utf8(&a[..n]).unwrap_or("");
    let (mut rev, mut num) = (false, false); let mut file = "";
    for t in s.split(' ').filter(|t| !t.is_empty()) { match t { "-r" => rev = true, "-n" => num = true, _ => file = t } }
    let fd = match input_fd(file) { Some(f) => f, None => { write("sort: no such file\n"); exit_code(1); } };
    let mut lines = [[0u8; 96]; 128]; let mut ll = [0usize; 128]; let mut cnt = 0usize;
    for_each_line(fd, |line| { if cnt < 128 { let l = line.len().min(96); lines[cnt][..l].copy_from_slice(&line[..l]); ll[cnt] = l; cnt += 1; } });
    let key = |i: usize| -> u64 { let mut v = 0u64; for &c in &lines[i][..ll[i]] { if c.is_ascii_digit() { v = v * 10 + (c - b'0') as u64; } else { break; } } v };
    // insertion sort over an index array
    let mut idx = [0usize; 128];
    for i in 0..cnt { idx[i] = i; }
    for i in 1..cnt {
        let mut j = i;
        while j > 0 {
            let (p, q) = (idx[j - 1], idx[j]);
            let greater = if num { key(p) > key(q) } else { lines[p][..ll[p]] > lines[q][..ll[q]] };
            let swap = if rev { !greater && (if num { key(p) != key(q) } else { lines[p][..ll[p]] != lines[q][..ll[q]] }) } else { greater };
            if swap { idx.swap(j - 1, j); j -= 1; } else { break; }
        }
    }
    for i in 0..cnt { let k = idx[i]; write_bytes(&lines[k][..ll[k]]); write("\n"); }
}
