#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() { write("powering off...\n"); if !poweroff() { write("poweroff: denied (needs the power capability)\n"); } }
