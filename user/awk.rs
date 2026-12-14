#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    // awk 'PATTERN { ACTION }' [file]
    // Simplified awk: field splitting, pattern-action, built-in variables (NR, NF, FS)

    let mut a = [0u8; 512];
    let n = getarg(&mut a);
    let s = core::str::from_utf8(&a[..n]).unwrap_or("");

    let mut script = "";
    let mut file = "";
    let mut parts = s.split(' ').filter(|t| !t.is_empty());

    // First non-option is the script
    if let Some(part) = parts.next() {
        script = part;
    }

    // Remaining is the file
    if let Some(part) = parts.next() {
        file = part;
    }

    if script.is_empty() {
        write("usage: awk 'PATTERN { ACTION }' [file]\n");
        exit_code(1);
    }

    let fd = match input_fd(file) {
        Some(f) => f,
        None => {
            write("awk: no such file\n");
            exit_code(2);
        }
    };

    let mut nr = 0u64;
    let mut nf = 0u64;
    let mut fields = [[0u8; 128]; 32];
    let mut field_lens = [0usize; 32];

    for_each_line(fd, |line| {
        nr += 1;

        // Split fields by whitespace
        split_fields(line, &mut fields, &mut field_lens);
        nf = field_lens.iter().filter(|&&len| len > 0).count() as u64;

        // Execute the script
        if let Some((pattern, action)) = parse_awk_script(script) {
            let matches = check_pattern(nr, nf, pattern);
            if matches {
                execute_action(nr, nf, action, &fields, &field_lens);
            }
        }
    });
}

// Split line into fields
fn split_fields(line: &[u8], fields: &mut [[u8; 128]; 32], field_lens: &mut [usize; 32]) {
    // Reset fields
    for len in field_lens.iter_mut() {
        *len = 0;
    }

    let mut field_idx = 0;
    let mut in_field = false;
    let mut field_pos = 0;

    for &byte in line {
        let is_space = byte == b' ' || byte == b'\t';

        if is_space {
            if in_field {
                field_lens[field_idx] = field_pos;
                field_idx += 1;
                field_pos = 0;
                in_field = false;
            }
        } else {
            if !in_field {
                field_idx = field_idx.min(31);
                in_field = true;
            }
            if field_pos < 128 {
                fields[field_idx][field_pos] = byte;
                field_pos += 1;
            }
        }
    }

    if in_field && field_idx < 32 {
        field_lens[field_idx] = field_pos;
    }
}

// Parse awk script: PATTERN { ACTION }
fn parse_awk_script(script: &str) -> Option<(&str, &str)> {
    // Find the opening brace
    let brace_pos = script.find('{')?;
    let pattern = script[..brace_pos].trim();

    // Find the closing brace
    let close_pos = script.find('}')?;
    let action = script[(brace_pos + 1)..close_pos].trim();

    Some((pattern, action))
}

// Check if pattern matches the current context
fn check_pattern(nr: u64, nf: u64, pattern: &str) -> bool {
    if pattern.is_empty() || pattern == "1" {
        return true;
    }

    // Check for NR comparisons
    if pattern == "NR > 0" {
        return nr > 0;
    }

    if pattern.starts_with("NR==") {
        if let Some(num_str) = pattern.strip_prefix("NR==") {
            if let Some(num) = parse_num(num_str) {
                return nr == num;
            }
        }
    }

    // Check for NF comparisons
    if pattern.starts_with("NF>") {
        if let Some(num_str) = pattern.strip_prefix("NF>") {
            if let Some(num) = parse_num(num_str) {
                return nf > num;
            }
        }
    }

    false
}

// Execute action on the current line
fn execute_action(nr: u64, nf: u64, action: &str, fields: &[[u8; 128]; 32], field_lens: &[usize; 32]) {
    if action.is_empty() || action == "print" {
        // Print all fields
        for i in 0..(nf as usize) {
            if i > 0 {
                write(" ");
            }
            write_bytes(&fields[i][..field_lens[i]]);
        }
        write("\n");
    } else if action.starts_with("print ") {
        let expr = &action[6..];
        if expr == "$0" {
            // Print entire line
            for i in 0..(nf as usize) {
                if i > 0 {
                    write(" ");
                }
                write_bytes(&fields[i][..field_lens[i]]);
            }
            write("\n");
        } else if expr.starts_with("$") {
            // Print specific field
            if let Some(field_num_str) = expr.strip_prefix("$") {
                if let Some(field_num) = parse_num(field_num_str) {
                    let idx = (field_num - 1) as usize;
                    if idx < nf as usize {
                        write_bytes(&fields[idx][..field_lens[idx]]);
                        write("\n");
                    }
                }
            }
        } else if expr == "NR" {
            write_dec(nr);
            write("\n");
        } else if expr == "NF" {
            write_dec(nf);
            write("\n");
        }
    }
}
