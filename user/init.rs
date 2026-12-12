#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

// RustOS init: the first user process. It supervises the login program named in /etc/init (default "sh"):
// start it, wait for it, report how it ended, restart it — and give up (instead of spinning) if it keeps dying immediately.
// Everything it starts inherits init's capabilities (set by the system image, /etc/init.caps) and can only ever hold fewer.

fn main() {
    let mut name = [0u8; 32];
    let mut n = 0usize;
    if let Some(f) = open("etc/init", O_READ) {
        n = read(f, &mut name).unwrap_or(0);
        close(f);
    }
    let prog = core::str::from_utf8(&name[..n]).unwrap_or("sh").trim();
    let prog = if prog.is_empty() { "sh" } else { prog };
    let mut quick_failures = 0u32;
    loop {
        write("[init] starting "); write(prog); write("\n");
        let t0 = ticks();
        match spawn(prog, "") {
            Some(pid) => {
                let st = wait(pid);
                write("[init] "); write(prog); write(" exited with status "); write_dec(st); write("; restarting\n");
            }
            None => { write("[init] cannot start "); write(prog); write("\n"); }
        }
        if ticks() - t0 < 100 { quick_failures += 1; } else { quick_failures = 0; }
        if quick_failures >= 8 {
            write("[init] "); write(prog); write(" is crash-looping; giving up (the kernel shell stays available)\n");
            exit_code(3);
        }
        sleep(20);
    }
}
