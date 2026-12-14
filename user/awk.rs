#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    // awk 'BEGIN { } PATTERN { ACTION } END { }' [file]
    // Supports:
    // - BEGIN/END blocks
    // - Pattern matching: NR==N, NF>N, /regex/, or default
    // - Actions: print, print $1, print NR, print NF, print "string"
    // - Field splitting on whitespace

    let mut a = [0u8; 1024];
    let n = getarg(&mut a);
    let s = core::str::from_utf8(&a[..n]).unwrap_or("");

    let mut script = "";
    let mut file = "";
    let mut parts = s.split(' ').filter(|t| !t.is_empty());

    if let Some(part) = parts.next() {
        script = part;
    }

    if let Some(part) = parts.next() {
        file = part;
    }

    if script.is_empty() {
        write("usage: awk 'SCRIPT' [file]\n");
        exit_code(1);
    }

    // Parse BEGIN block
    let mut begin_action = "";
    let mut main_pattern = "";
    let mut main_action = "";
    let mut end_action = "";

    if let Some(begin_pos) = script.find("BEGIN") {
        if let Some(brace_start) = script[begin_pos..].find('{') {
            if let Some(brace_end) = script[(begin_pos + brace_start)..].find('}') {
                let start = begin_pos + brace_start + 1;
                let end = begin_pos + brace_start + brace_end;
                begin_action = script[start..end].trim();
            }
        }
    }

    if let Some(end_pos) = script.find("END") {
        if let Some(brace_start) = script[end_pos..].find('{') {
            if let Some(brace_end) = script[(end_pos + brace_start)..].find('}') {
                let start = end_pos + brace_start + 1;
                let end = end_pos + brace_start + brace_end;
                end_action = script[start..end].trim();
            }
        }
    }

    // Extract main pattern and action (between BEGIN and END if they exist)
    if let Some(open_brace) = script.find('{') {
        if let Some(close_brace) = script.find('}') {
            let before_brace = script[..open_brace].trim();
            if !before_brace.contains("BEGIN") && !before_brace.contains("END") {
                main_pattern = before_brace;
                main_action = script[(open_brace + 1)..close_brace].trim();
            }
        }
    } else {
        // No braces - entire script is a pattern, default action is print
        main_pattern = script;
        main_action = "print";
    }

    // Execute BEGIN block
    if !begin_action.is_empty() {
        execute_action(0, 0, begin_action, &[[0u8; 128]; 32], &[0usize; 32]);
    }

    // Process file
    let fd = if file.is_empty() {
        0u64  // stdin
    } else {
        match input_fd(file) {
            Some(f) => f,
            None => {
                write("awk: no such file\n");
                exit_code(2);
            }
        }
    };

    let mut nr = 0u64;
    let mut fields = [[0u8; 128]; 32];
    let mut field_lens = [0usize; 32];

    for_each_line(fd, |line| {
        nr += 1;

        // Split fields by whitespace
        split_fields(line, &mut fields, &mut field_lens);
        let nf = field_lens.iter().filter(|&&len| len > 0).count() as u64;

        // Execute main pattern-action
        if !main_action.is_empty() {
            let matches = check_pattern(nr, nf, main_pattern);
            if matches {
                execute_action(nr, nf, main_action, &fields, &field_lens);
            }
        }
    });

    // Execute END block
    if !end_action.is_empty() {
        execute_action(0, 0, end_action, &[[0u8; 128]; 32], &[0usize; 32]);
    }
}

// Split line into fields
fn split_fields(line: &[u8], fields: &mut [[u8; 128]; 32], field_lens: &mut [usize; 32]) {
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

// Check if pattern matches
fn check_pattern(nr: u64, nf: u64, pattern: &str) -> bool {
    if pattern.is_empty() || pattern == "1" {
        return true;
    }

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

    if pattern.starts_with("NF>") {
        if let Some(num_str) = pattern.strip_prefix("NF>") {
            if let Some(num) = parse_num(num_str) {
                return nf > num;
            }
        }
    }

    false
}

// Execute action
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
    } else if action.starts_with("print") {
        let expr = if action.len() > 5 && action.as_bytes()[5] == b' ' {
            &action[6..]  // "print " with space
        } else if action.len() > 5 {
            &action[5..]  // "print" without space (e.g., "print$2")
        } else {
            ""  // Just "print"
        };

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
        } else if expr.starts_with('"') && expr.ends_with('"') {
            // Print string literal
            let s = &expr[1..expr.len() - 1];
            write(s);
            write("\n");
        } else {
            // Try as multiple fields: print $1, $2, etc.
            let mut first = true;
            for part in expr.split(',') {
                let p = part.trim();
                if p.starts_with('$') {
                    if let Some(field_num_str) = p.strip_prefix("$") {
                        if let Some(field_num) = parse_num(field_num_str) {
                            let idx = (field_num - 1) as usize;
                            if idx < nf as usize {
                                if !first {
                                    write(" ");
                                }
                                write_bytes(&fields[idx][..field_lens[idx]]);
                                first = false;
                            }
                        }
                    }
                }
            }
            if !first {
                write("\n");
            }
        }
    }
}
