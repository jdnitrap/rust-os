#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() { write("rebooting...\n"); if !reboot() { write("reboot: denied (needs the power capability)\n"); } }
