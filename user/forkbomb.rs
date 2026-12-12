#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    // Fork as many children as the system allows; it must refuse cleanly (not crash) and recover when they exit.
    let mut kids = [0u64; 200];
    let mut n = 0usize;
    loop {
        match fork() {
            Some(0) => { sleep(150); exit_code(0); }
            Some(p) => { kids[n] = p; n += 1; if n == kids.len() { break; } }
            None => break,
        }
    }
    write("forkbomb: "); write_dec(n as u64);
    if n < kids.len() { write(" children created, then fork was refused (process limit reached)\n"); } else { write(" children created and NO limit hit (BUG)\n"); }
    for i in 0..n { wait(kids[i]); }
    // after everyone is gone the system must accept new processes again
    match fork() { Some(0) => exit_code(0), Some(p) => { wait(p); write("forkbomb: recovered, fork works again\n"); } None => write("forkbomb: STILL REFUSING after cleanup (BUG)\n") }
}
