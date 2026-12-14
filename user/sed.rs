#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    // sed [-e SCRIPT] [file]
    // Supports: s/pattern/replacement/, d (delete), p (print)

    let mut a = [0u8; 256];
    let n = getarg(&mut a);
    let s = core::str::from_utf8(&a[..n]).unwrap_or("");

    let mut script = "";
    let mut file = "";
    let mut parts = s.split(' ').filter(|t| !t.is_empty());

    while let Some(part) = parts.next() {
        match part {
            "-e" => {
                if let Some(scr) = parts.next() {
                    script = scr;
                }
            }
            _ => {
                if script.is_empty() {
                    script = part;
                } else {
                    file = part;
                }
            }
        }
    }

    if script.is_empty() {
        write("usage: sed [-e SCRIPT] [file]\n");
        exit_code(1);
    }

    let fd = match input_fd(file) {
        Some(f) => f,
        None => {
            write("sed: no such file\n");
            exit_code(2);
        }
    };

    for_each_line(fd, |line| {
        // Parse and execute script on this line
        if let Some((cmd, args)) = parse_command(script) {
            match cmd {
                's' => {
                    // Substitution: s/pattern/replacement/
                    if let Some((pattern, replacement)) = parse_subst(args) {
                        let result = substitute(line, pattern, replacement);
                        write_bytes(&result);
                        write("\n");
                    } else {
                        // No match, output original
                        write_bytes(line);
                        write("\n");
                    }
                }
                'd' => {
                    // Delete - skip output
                }
                'p' => {
                    // Print - output the line
                    write_bytes(line);
                    write("\n");
                }
                _ => {
                    // Unknown command, output original
                    write_bytes(line);
                    write("\n");
                }
            }
        } else {
            // No command parsed, output original
            write_bytes(line);
            write("\n");
        }
    });
}

// Parse a sed command: returns (command_char, arguments)
fn parse_command(script: &str) -> Option<(char, &str)> {
    let mut chars = script.chars();
    if let Some(cmd) = chars.next() {
        let rest = &script[1..];
        Some((cmd, rest))
    } else {
        None
    }
}

// Parse substitution: s/pattern/replacement/ -> (pattern, replacement)
fn parse_subst(args: &str) -> Option<(&str, &str)> {
    let bytes = args.as_bytes();
    if bytes.is_empty() || bytes[0] != b'/' {
        return None;
    }

    // Find the pattern end
    let mut pattern_end = 0;
    for i in 1..bytes.len() {
        if bytes[i] == b'/' {
            pattern_end = i;
            break;
        }
    }

    if pattern_end == 0 {
        return None;
    }

    let pattern = &args[1..pattern_end];

    // Find replacement end
    let mut repl_end = bytes.len();
    for i in (pattern_end + 1)..bytes.len() {
        if bytes[i] == b'/' {
            repl_end = i;
            break;
        }
    }

    let replacement = &args[(pattern_end + 1)..repl_end];

    Some((pattern, replacement))
}

// Simple substring substitution (first occurrence)
fn substitute(line: &[u8], pattern: &str, replacement: &str) -> [u8; 512] {
    let mut result = [0u8; 512];
    let mut result_len = 0usize;
    let pattern_bytes = pattern.as_bytes();
    let replacement_bytes = replacement.as_bytes();

    let mut i = 0;
    let mut found = false;

    while i < line.len() && result_len < result.len() {
        // Check if pattern matches at position i
        if !found && i + pattern_bytes.len() <= line.len() && &line[i..i + pattern_bytes.len()] == pattern_bytes {
            // Pattern found - add replacement
            for &b in replacement_bytes {
                if result_len < result.len() {
                    result[result_len] = b;
                    result_len += 1;
                }
            }
            i += pattern_bytes.len();
            found = true;
        } else {
            // No match, copy byte
            result[result_len] = line[i];
            result_len += 1;
            i += 1;
        }
    }

    result
}
