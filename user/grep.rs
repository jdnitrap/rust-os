#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn contains(h: &[u8], n: &[u8]) -> bool { n.is_empty() || h.windows(n.len()).any(|w| w == n) }
fn main() {
    // grep [-v] [-c] [-i] PATTERN [file]   (literal substring match; reads stdin without a file)
    let mut a = [0u8; 128];
    let n = getarg(&mut a);
    let s = core::str::from_utf8(&a[..n]).unwrap_or("");
    let (mut inv, mut count, mut icase) = (false, false, false);
    let mut pat = ""; let mut file = "";
    for t in s.split(' ').filter(|t| !t.is_empty()) {
        match t { "-v" => inv = true, "-c" => count = true, "-i" => icase = true,
            _ => { if pat.is_empty() { pat = t; } else { file = t; } } }
    }
    if pat.is_empty() { write("usage: grep [-v] [-c] [-i] PATTERN [file]\n"); exit_code(2); }
    let fd = match input_fd(file) { Some(f) => f, None => { write("grep: no such file\n"); exit_code(2); } };
    let mut pb = [0u8; 64]; let pl = pat.len().min(64); pb[..pl].copy_from_slice(&pat.as_bytes()[..pl]);
    if icase { pb[..pl].make_ascii_lowercase(); }
    let mut matches = 0u64;
    for_each_line(fd, |line| {
        let mut lb = [0u8; 256]; let ll = line.len(); lb[..ll].copy_from_slice(line);
        if icase { lb[..ll].make_ascii_lowercase(); }
        let hit = contains(&lb[..ll], &pb[..pl]);
        if hit != inv { matches += 1; if !count { write_bytes(line); write("\n"); } }
    });
    if count { write_dec(matches); write("\n"); }
    exit_code(if matches > 0 { 0 } else { 1 });
}
