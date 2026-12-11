#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    let mut name = [0u8; 64];
    let n = getarg(&mut name);
    let p = core::str::from_utf8(&name[..n]).unwrap_or("");
    if !unlink(p) { write("rm: no such tmpfs file\n"); }
}
