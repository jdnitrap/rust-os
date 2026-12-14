#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    // sed [-e SCRIPT] [file]
    // Supports: s/pattern/replacement/[g], d, p, a, i
    // Address ranges: LINE,LINEs, /PATTERN/s, etc.

    let mut a = [0u8; 512];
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

    let mut line_num = 0u64;
    for_each_line(fd, |line| {
        line_num += 1;

        // Parse and execute script on this line
        if let Some((addr_start, addr_end, cmd, args)) = parse_sed_command(script) {
            let in_range = check_address(line_num, addr_start, addr_end);

            if in_range {
                match cmd {
                    's' => {
                        // Substitution: s/pattern/replacement/[g]
                        if let Some((pattern, replacement, global)) = parse_subst(args) {
                            let result = if global {
                                substitute_global(line, pattern, replacement)
                            } else {
                                substitute_first(line, pattern, replacement)
                            };
                            write_bytes(&result);
                            write("\n");
                        } else {
                            write_bytes(line);
                            write("\n");
                        }
                    }
                    'd' => {
                        // Delete - skip output
                    }
                    'p' => {
                        // Print - output the line twice
                        write_bytes(line);
                        write("\n");
                        write_bytes(line);
                        write("\n");
                    }
                    'a' => {
                        // Append text after line
                        write_bytes(line);
                        write("\n");
                        write_bytes(args.as_bytes());
                        write("\n");
                    }
                    'i' => {
                        // Insert text before line
                        write_bytes(args.as_bytes());
                        write("\n");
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
                // Not in range, output original
                write_bytes(line);
                write("\n");
            }
        } else {
            // No command parsed, output original
            write_bytes(line);
            write("\n");
        }
    });
}

// Parse sed command with optional address: [addr[,addr]]CMD args
fn parse_sed_command(script: &str) -> Option<(u64, u64, char, &str)> {
    let mut pos = 0;
    let bytes = script.as_bytes();
    let mut start_addr = 0u64;
    let mut end_addr = u64::MAX;

    // Check for address (digit or /)
    if !bytes.is_empty() {
        if bytes[0].is_ascii_digit() {
            // Parse number address
            let mut num_str = "";
            while pos < bytes.len() && bytes[pos].is_ascii_digit() {
                pos += 1;
            }
            num_str = &script[..pos];
            if let Some(n) = parse_num(num_str) {
                start_addr = n;
            }

            // Check for range
            if pos < bytes.len() && bytes[pos] == b',' {
                pos += 1;
                let mut range_num_str = "";
                let range_start = pos;
                while pos < bytes.len() && bytes[pos].is_ascii_digit() {
                    pos += 1;
                }
                range_num_str = &script[range_start..pos];
                if let Some(n) = parse_num(range_num_str) {
                    end_addr = n;
                }
            } else {
                end_addr = start_addr;
            }
        }
    }

    // Get command character
    if pos >= bytes.len() {
        return None;
    }

    let cmd = script.chars().nth(pos)? as char;
    let args = &script[(pos + 1)..];

    Some((start_addr, end_addr, cmd, args))
}

// Check if line number is in address range
fn check_address(line_num: u64, start: u64, end: u64) -> bool {
    if start == 0 {
        // No address means all lines
        true
    } else if end == u64::MAX {
        // Single address
        line_num == start
    } else {
        // Range
        line_num >= start && line_num <= end
    }
}

// Parse substitution: s/pattern/replacement/[g] -> (pattern, replacement, global)
fn parse_subst(args: &str) -> Option<(&str, &str, bool)> {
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
    let mut global = false;
    for i in (pattern_end + 1)..bytes.len() {
        if bytes[i] == b'/' {
            repl_end = i;
            if i + 1 < bytes.len() && bytes[i + 1] == b'g' {
                global = true;
            }
            break;
        }
    }

    let replacement = &args[(pattern_end + 1)..repl_end];

    Some((pattern, replacement, global))
}

// Check if char matches pattern (supports [0-9], [a-z], [A-Z], literal)
fn char_matches_pattern(ch: u8, pattern: &str) -> bool {
    if pattern.starts_with('[') && pattern.ends_with(']') {
        let inner = &pattern[1..pattern.len()-1];
        if inner.contains('-') {
            // Range: e.g., "0-9", "a-z"
            let mut parts = inner.split('-');
            if let (Some(start_s), Some(end_s)) = (parts.next(), parts.next()) {
                if let (Some(start), Some(end)) = (start_s.bytes().next(), end_s.bytes().next()) {
                    return ch >= start && ch <= end;
                }
            }
        } else {
            // Character class: e.g., "abc" matches any of a, b, c
            return inner.bytes().any(|b| b == ch);
        }
        false
    } else {
        // Literal character match
        pattern.bytes().next().map_or(false, |b| b == ch)
    }
}

// Substitute first occurrence (supports simple regex patterns)
fn substitute_first(line: &[u8], pattern: &str, replacement: &str) -> [u8; 512] {
    let mut result = [0u8; 512];
    let mut result_len = 0usize;
    let replacement_bytes = replacement.as_bytes();

    let mut i = 0;
    let mut found = false;

    while i < line.len() && result_len < result.len() {
        if !found && pattern_matches_at(line, i, pattern) {
            // Pattern found - add replacement
            for &b in replacement_bytes {
                if result_len < result.len() {
                    result[result_len] = b;
                    result_len += 1;
                }
            }
            i += get_pattern_length(line, i, pattern);
            found = true;
        } else {
            result[result_len] = line[i];
            result_len += 1;
            i += 1;
        }
    }

    result
}

// Substitute all occurrences (supports simple regex patterns)
fn substitute_global(line: &[u8], pattern: &str, replacement: &str) -> [u8; 512] {
    let mut result = [0u8; 512];
    let mut result_len = 0usize;
    let replacement_bytes = replacement.as_bytes();

    let mut i = 0;

    while i < line.len() && result_len < result.len() {
        if pattern_matches_at(line, i, pattern) {
            // Pattern found - add replacement
            for &b in replacement_bytes {
                if result_len < result.len() {
                    result[result_len] = b;
                    result_len += 1;
                }
            }
            i += get_pattern_length(line, i, pattern);
        } else {
            result[result_len] = line[i];
            result_len += 1;
            i += 1;
        }
    }

    result
}

// Check if pattern matches at position i in line
fn pattern_matches_at(line: &[u8], i: usize, pattern: &str) -> bool {
    if pattern.starts_with('[') && pattern.ends_with(']') {
        // Character class pattern like [0-9]
        if i < line.len() {
            let inner = &pattern[1..pattern.len()-1];
            if inner.contains('-') {
                let mut parts = inner.split('-');
                if let (Some(start_s), Some(end_s)) = (parts.next(), parts.next()) {
                    if let (Some(start), Some(end)) = (start_s.bytes().next(), end_s.bytes().next()) {
                        return line[i] >= start && line[i] <= end;
                    }
                }
            } else {
                return inner.bytes().any(|b| b == line[i]);
            }
        }
        false
    } else {
        // Literal string match
        let pattern_bytes = pattern.as_bytes();
        i + pattern_bytes.len() <= line.len() && &line[i..i + pattern_bytes.len()] == pattern_bytes
    }
}

// Get the length of matched pattern
fn get_pattern_length(line: &[u8], i: usize, pattern: &str) -> usize {
    if pattern.starts_with('[') && pattern.ends_with(']') {
        1 // Character class matches exactly 1 character
    } else {
        pattern.len()
    }
}
