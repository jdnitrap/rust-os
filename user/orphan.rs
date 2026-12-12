#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    // the middle process forks a grandchild and exits at once; the grandchild must be adopted (its parent pid changes)
    match fork() {
        Some(0) => {
            let me = getpid();
            match fork() {
                Some(0) => {
                    let before = getppid();
                    sleep(30);
                    let after = getppid();
                    write("orphan: parent before="); write_dec(before); write(" after="); write_dec(after);
                    write(if after != before && before == me { " adopted\n" } else { " NOT adopted\n" });
                    let _ = me;
                    exit_code(0);
                }
                _ => { sleep(10); exit_code(0) }
            }
        }
        Some(pid) => { wait(pid); sleep(60); write("orphan: done\n"); }
        None => write("orphan: fork failed\n"),
    }
}
