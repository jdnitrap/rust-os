#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    // 1. memory isolation + exit status
    let mut x = 1u64;
    let (r, w) = pipe().unwrap();
    match fork() {
        None => { write("forktest: fork failed\n"); return; }
        Some(0) => {
            x = 2;
            write_fd(w, b"hi from child");
            close(w); close(r);
            write("child: x="); write_dec(x); write(" pid="); write_dec(getpid()); write("\n");
            exit_code(7);
        }
        Some(pid) => {
            close(w);
            let mut b = [0u8; 32];
            let n = read(r, &mut b).unwrap_or(0);
            let code = wait(pid);
            write("parent: x="); write_dec(x); write(" (child changed its copy)\n");
            write("parent: pipe got \""); write_bytes(&b[..n]); write("\"\n");
            write("parent: child exit status "); write_dec(code); write("\n");
        }
    }
    // 2. fork + exec
    match fork() {
        Some(0) => {
            exec("echo", "hello from exec in a forked child");
            write("exec failed\n");
            exit_code(1);
        }
        Some(pid) => { let c = wait(pid); write("parent: exec child status "); write_dec(c); write("\n"); }
        None => write("fork failed\n"),
    }
    // 3. many forks; exit statuses must come back through wait()
    let mut pids = [0u64; 8];
    let mut i = 0;
    while i < 8 {
        match fork() {
            Some(0) => exit_code(i as u64),
            Some(p) => pids[i] = p,
            None => { write("fork failed at "); write_dec(i as u64); write("\n"); break; }
        }
        i += 1;
    }
    let mut sum = 0;
    for k in 0..i { sum += wait(pids[k]); }
    write("forktest: 8 children, exit status sum="); write_dec(sum); write("\n");
}
