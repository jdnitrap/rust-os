#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    let mut a = [0u8; 64];
    let n = getarg(&mut a);
    let path = core::str::from_utf8(&a[..n]).unwrap_or("");
    let mut b = [0u8; 96];
    let mut i = 0;
    if readdir2(path, 0, &mut b).is_none() && !path.is_empty() {
        // maybe a file, or missing
        if open(path, O_READ).is_some() { write(path); write("\n"); } else { write("ls: no such file or directory\n"); }
        return;
    }
    while let Some(n) = readdir2(path, i, &mut b) {
        // "d|f size name"
        let line = core::str::from_utf8(&b[..n]).unwrap_or("");
        let mut it = line.splitn(3, ' ');
        let ty = it.next().unwrap_or("f");
        let _size = it.next().unwrap_or("0");
        let name = it.next().unwrap_or("");
        write(name);
        if ty == "d" { write("/"); }
        write("\n");
        i += 1;
    }
}
