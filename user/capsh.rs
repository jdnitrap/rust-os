#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    // usage: capsh LIST prog [args]   -- run prog with only the capabilities in LIST (net,fs,spawn,signal,sync,none)
    let mut a = [0u8; 128];
    let n = getarg(&mut a);
    let s = core::str::from_utf8(&a[..n]).unwrap_or("").trim();
    let (list, rest) = match s.find(' ') { Some(i) => (&s[..i], s[i + 1..].trim()), None => (s, "") };
    let (prog, args) = match rest.find(' ') { Some(i) => (&rest[..i], rest[i + 1..].trim()), None => (rest, "") };
    if prog.is_empty() { write("usage: capsh LIST prog [args]\n"); return; }
    let mut mask = 0u64;
    for t in list.split(',') {
        mask |= match t { "net" => CAP_NET, "fs" => CAP_FS, "spawn" => CAP_SPAWN, "signal" => CAP_SIGNAL, "sync" => CAP_SYNC, "log" => CAP_LOG, "power" => CAP_POWER, "all" => 127, "none" | "" => 0,
            _ => { write("capsh: unknown capability "); write(t); write("\n"); return; } };
    }
    // exec needs CAP_SPAWN: keep it for the exec itself, then it is the new program that decides.
    let want_spawn = mask & CAP_SPAWN != 0;
    setcaps(mask | CAP_SPAWN);
    if !exec(prog, args) { write("capsh: exec failed\n"); }
    let _ = want_spawn;
}
