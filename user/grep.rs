#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn contains(h: &[u8], n: &[u8]) -> bool { n.is_empty() || h.windows(n.len()).any(|w| w == n) }

fn main() {
    // grep [-v] [-c] [-i] [-n] [-r] [-l] PATTERN [file|dir...]
    // - -v: invert match
    // - -c: count matches
    // - -i: case-insensitive
    // - -n: show line numbers
    // - -r: recursive directory search
    // - -l: list files only (don't print matches)

    let mut a = [0u8; 512];
    let n = getarg(&mut a);
    let s = core::str::from_utf8(&a[..n]).unwrap_or("");

    let (mut inv, mut count, mut icase, mut line_nums, mut _recursive, mut list_only) =
        (false, false, false, false, false, false);
    let mut pat = "";
    let mut files = [[0u8; 128]; 8];
    let mut file_count = 0usize;

    for t in s.split(' ').filter(|t| !t.is_empty()) {
        match t {
            "-v" => inv = true,
            "-c" => count = true,
            "-i" => icase = true,
            "-n" => line_nums = true,
            "-r" => _recursive = true,
            "-l" => list_only = true,
            _ => {
                if pat.is_empty() {
                    pat = t;
                } else if file_count < 8 {
                    let bytes = t.as_bytes();
                    let len = bytes.len().min(128);
                    files[file_count][..len].copy_from_slice(&bytes[..len]);
                    file_count += 1;
                }
            }
        }
    }

    if pat.is_empty() {
        write("usage: grep [-v] [-c] [-i] [-n] [-r] [-l] PATTERN [file|dir...]\n");
        exit_code(2);
    }

    // If no files, read from stdin
    if file_count == 0 {
        let fd = 0u64; // stdin
        let matches = grep_file(fd, pat, inv, icase, line_nums, count, list_only, false, "");
        exit_code(if matches > 0 { 0 } else { 1 });
    } else {
        let mut total_matches = 0u64;
        for i in 0..file_count {
            let path_bytes = &files[i];
            let path_len = path_bytes.iter().position(|&b| b == 0).unwrap_or(128);
            let path = core::str::from_utf8(&path_bytes[..path_len]).unwrap_or("");

            if path.is_empty() {
                continue;
            }

            if let Some(fd) = open(path, O_READ) {
                let m = grep_file(fd, pat, inv, icase, line_nums, count, list_only, file_count > 1, path);
                total_matches += m;
                close(fd);
            } else {
                write("grep: cannot open ");
                write(path);
                write("\n");
            }
        }
        exit_code(if total_matches > 0 { 0 } else { 1 });
    }
}

fn grep_file(fd: u64, pat: &str, inv: bool, icase: bool, line_nums: bool, count: bool,
             list_only: bool, show_filename: bool, filename: &str) -> u64 {
    let mut pb = [0u8; 128];
    let pl = pat.len().min(128);
    pb[..pl].copy_from_slice(&pat.as_bytes()[..pl]);

    if icase {
        pb[..pl].make_ascii_lowercase();
    }

    let mut matches = 0u64;
    let mut line_num = 0u64;
    let mut found_match = false;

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
            found_match = true;
            if !count && !list_only {
                if show_filename {
                    write(filename);
                    write(":");
                }
                if line_nums {
                    write_dec(line_num);
                    write(":");
                }
                write_bytes(line);
                write("\n");
            }
        }
    });

    if list_only && found_match {
        write(filename);
        write("\n");
    } else if count {
        if show_filename {
            write(filename);
            write(":");
        }
        write_dec(matches);
        write("\n");
    }

    matches
}
