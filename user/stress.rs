#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn num_after(text: &str, pat: &str) -> u64 {
    match text.find(pat) {
        Some(i) => { let mut v = 0u64; for c in text[i + pat.len()..].bytes() { if c.is_ascii_digit() { v = v * 10 + (c - b'0') as u64; } else { break; } } v }
        None => 0,
    }
}
fn snapshot(buf: &mut [u8]) -> (u64, u64) {
    let n = sysinfo(buf);
    let t = core::str::from_utf8(&buf[..n]).unwrap_or("");
    // "frames A allocated / F free", "heap U B used"
    let free = match t.find("allocated / ") { Some(i) => num_after(&t[i..], "allocated / "), None => 0 };
    (free, num_after(t, "heap "))
}
fn fail(i: u64, what: &str) -> ! { write("stress: FAIL at iteration "); write_dec(i); write(": "); write(what); write("\n"); exit_code(1) }

fn main() {
    let mut a = [0u8; 16];
    let n = getarg(&mut a);
    let mut iters = 0u64;
    for &c in &a[..n] { if c.is_ascii_digit() { iters = iters * 10 + (c - b'0') as u64; } }
    if iters == 0 { iters = 20; }
    let mut sb = [0u8; 700];
    let mut first = (0, 0);
    let mut last = (0, 0);
    for i in 1..=iters {
        // 1. spawn + wait
        match spawn("hello", "") { Some(p) => { if wait(p) != 0 { fail(i, "hello exit status"); } } None => fail(i, "spawn hello") }
        // 2. fork + exec + wait, exit status round-trips
        match fork() {
            Some(0) => { exec("echo", "x"); exit_code(99); }
            Some(p) => { if wait(p) != 0 { fail(i, "fork+exec status"); } }
            None => fail(i, "fork"),
        }
        // 3. pipe between parent and a forked child
        let (r, w) = match pipe() { Some(x) => x, None => fail(i, "pipe") };
        match fork() {
            Some(0) => { close(r); write_fd(w, b"through the pipe"); close(w); exit_code(3); }
            Some(p) => {
                close(w);
                let mut b = [0u8; 32];
                let k = read(r, &mut b).unwrap_or(0);
                close(r);
                if &b[..k] != b"through the pipe" { fail(i, "pipe data"); }
                if wait(p) != 3 { fail(i, "pipe child status"); }
            }
            None => fail(i, "fork for pipe"),
        }
        // 4. file write/read/verify/unlink in /tmp
        let mut data = [0u8; 1500];
        for (k, x) in data.iter_mut().enumerate() { *x = ((k as u64 * 7 + i) % 251) as u8; }
        let f = match open("tmp/stress.dat", O_WRITE) { Some(f) => f, None => fail(i, "create file") };
        if write_fd(f, &data) != Some(data.len()) { fail(i, "write file"); }
        close(f);
        let f = match open("tmp/stress.dat", O_READ) { Some(f) => f, None => fail(i, "reopen file") };
        let mut back = [0u8; 1500];
        let mut got = 0;
        while got < back.len() { match read(f, &mut back[got..]) { Some(0) | None => break, Some(k) => got += k } }
        close(f);
        if got != data.len() || back != data { fail(i, "file contents"); }
        unlink("tmp/stress.dat");
        // 5. every 10th iteration: the network
        if i % 10 == 0 && ping(0x0a000202, 200).is_none() { fail(i, "ping gateway"); }
        // 6. heap/frame accounting
        let s = snapshot(&mut sb);
        if i == 1 { first = s; }
        last = s;
    }
    write("stress: "); write_dec(iters); write(" iterations ok; frames free first="); write_dec(first.0);
    write(" last="); write_dec(last.0); write("; heap used first="); write_dec(first.1); write(" last="); write_dec(last.1);
    write(" (growth/iter "); write_dec(if last.1 > first.1 && iters > 1 { (last.1 - first.1) / (iters - 1) } else { 0 }); write(" B)\n");
    if last.0 + 4 < first.0 { write("stress: FRAME LEAK\n"); exit_code(2); }
    write("stress: no frame leak\n");
}
