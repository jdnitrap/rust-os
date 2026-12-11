#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    write("  [cli] executing privileged instruction...\n");
    unsafe { core::arch::asm!("cli") };
}
