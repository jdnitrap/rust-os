#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn contains(h: &[u8], n: &[u8]) -> bool { n.is_empty() || h.windows(n.len()).any(|w| w == n) }

fn main() {
    // grep [-v] [-c] [-i] [-n] [-r] PATTERN [file]
    // - -v: invert match
    // - -c: count matches
    // - -i: case-insensitive
    // - -n: show line numbers
    // - -r: recursive (not fully supported, but accepted)
    // Literal substring matching

    let mut a = [0u8; 256];
    let n = getarg(&mut a);
    let s = core::str::from_utf8(&a[..n]).unwrap_or("");

    let (mut inv, mut count, mut icase, mut line_nums, mut _recursive) = (false, false, false, false, false);
    let mut pat = "";
    let mut file = "";

    for t in s.split(' ').filter(|t| !t.is_empty()) {
        match t {
            "-v" => inv = true,
            "-c" => count = true,
            "-i" => icase = true,
            "-n" => line_nums = true,
            "-r" => _recursive = true,
            _ => {
                if pat.is_empty() {
                    pat = t;
                } else {
                    file = t;
                }
            }
        }
    }

    if pat.is_empty() {
        write("usage: grep [-v] [-c] [-i] [-n] [-r] PATTERN [file]\n");
        exit_code(2);
    }

    let fd = match input_fd(file) {
        Some(f) => f,
        None => {
            write("grep: no such file\n");
            exit_code(2);
        }
    };

    let mut pb = [0u8; 128];
    let pl = pat.len().min(128);
    pb[..pl].copy_from_slice(&pat.as_bytes()[..pl]);

    if icase {
        pb[..pl].make_ascii_lowercase();
    }

    let mut matches = 0u64;
    let mut line_num = 0u64;

    for_each_line(fd, |line| {
        line_num += 1;

        let mut lb = [0u8; 512];
        let ll = line.len().min(512);
        lb[..ll].copy_from_slice(&line[..ll]);

        if icase {
            lb[..ll].make_ascii_lowercase();
        }

        let hit = contains(&lb[..ll], &pb[..pl]);

        if hit != inv {
            matches += 1;
            if !count {
                if line_nums {
                    write_dec(line_num);
                    write(":");
                }
                write_bytes(line);
                write("\n");
            }
        }
    });

    if count {
        write_dec(matches);
        write("\n");
    }

    exit_code(if matches > 0 { 0 } else { 1 });
}
