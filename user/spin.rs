#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    write("  [spin] busy loop, no syscalls (preemption test)\n");
    let t = ticks() + 50;
    while ticks() < t {}
    write("  [spin] done\n");
}
