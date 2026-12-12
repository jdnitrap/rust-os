#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    // Many children each ask for 16 MiB of heap and touch it. When RAM runs out sbrk must fail cleanly (the process
    // is told no) — the kernel must not panic, and all memory must come back when the children exit.
    const KIDS: usize = 24;
    const MB16: u64 = 16 << 20;
    let mut pids = [0u64; KIDS];
    let mut n = 0;
    for _ in 0..KIDS {
        match fork() {
            Some(0) => {
                match sbrk(MB16) {
                    Some(p) => {
                        let s = unsafe { core::slice::from_raw_parts_mut(p, MB16 as usize) };
                        let mut i = 0; while i < s.len() { s[i] = 7; i += 4096; }
                        sleep(120); exit_code(0);
                    }
                    None => { sleep(120); exit_code(1); }
                }
            }
            Some(p) => { pids[n] = p; n += 1; }
            None => break,
        }
    }
    let (mut got, mut refused) = (0, 0);
    for i in 0..n { if wait(pids[i]) == 0 { got += 1; } else { refused += 1; } }
    write("memhog: "); write_dec(n as u64); write(" children, "); write_dec(got); write(" got 16 MiB, "); write_dec(refused); write(" were refused\n");
}
