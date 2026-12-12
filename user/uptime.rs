#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    let t = ticks() / 100;
    write("up "); write_dec(t / 3600); write("h "); write_dec((t % 3600) / 60); write("m "); write_dec(t % 60); write("s\n");
}
