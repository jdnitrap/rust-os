#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    // tee [-a] file  -- copy stdin to stdout and to file
    let mut a = [0u8; 64]; let n = getarg(&mut a);
    let s = core::str::from_utf8(&a[..n]).unwrap_or("");
    let mut append = false; let mut file = "";
    for t in s.split(' ').filter(|t| !t.is_empty()) { if t == "-a" { append = true; } else { file = t; } }
    let out = if file.is_empty() { None } else { open(file, if append { O_APPEND } else { O_WRITE }) };
    if !file.is_empty() && out.is_none() { write("tee: cannot open file\n"); }
    let mut buf = [0u8; 256];
    loop {
        match read(0, &mut buf) {
            Some(0) | None => break,
            Some(k) => { write_bytes(&buf[..k]); if let Some(f) = out { write_fd(f, &buf[..k]); } }
        }
    }
    if let Some(f) = out { close(f); }
}
