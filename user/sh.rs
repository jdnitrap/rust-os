#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn readline(buf: &mut [u8]) -> usize {
    let mut n = 0;
    loop {
        let mut c = [0u8; 1];
        if read(0, &mut c) != Some(1) { return n; }
        let c = c[0];
        match c {
            b'\r' | b'\n' => { write("\n"); return n; }
            8 | 0x7f => { if n > 0 { n -= 1; write("\x08 \x08"); } }
            c if c >= 0x20 && c < 0x7f && n < buf.len() => { buf[n] = c; n += 1; write_bytes(&[c]); }
            _ => {}
        }
    }
}

/// Run a pipeline "a args | b args > file". Returns after all stages exit (unless bg).
fn run_pipeline(line: &str, bg: bool) {
    let mut pids = [0u64; 8];
    let mut np = 0;
    let mut prev_r: Option<u64> = None;
    let stages = line.split('|');
    let total = line.split('|').count();
    for (i, stage) in stages.enumerate() {
        if np >= 8 { break; }
        let last = i + 1 == total;
        // output redirection (only meaningful on the last stage)
        let (cmdpart, redir): (&str, Option<(&str, u64)>) = if let Some(p) = stage.find(">>") {
            (&stage[..p], Some((stage[p + 2..].trim(), O_APPEND)))
        } else if let Some(p) = stage.find('>') {
            (&stage[..p], Some((stage[p + 1..].trim(), O_WRITE)))
        } else { (stage, None) };
        let cmdpart = cmdpart.trim();
        let (cmd, args) = match cmdpart.find(' ') { Some(k) => (&cmdpart[..k], cmdpart[k + 1..].trim()), None => (cmdpart, "") };
        if cmd.is_empty() { write("sh: empty command\n"); break; }
        let mut out_fd = INHERIT;
        let mut pipe_w = None;
        let mut file_fd = None;
        if !last {
            match pipe() {
                Some((r, w)) => { out_fd = w; pipe_w = Some((r, w)); }
                None => { write("sh: pipe failed\n"); break; }
            }
        } else if let Some((f, mode)) = redir {
            match open(f, mode) { Some(fd) => { out_fd = fd; file_fd = Some(fd); } None => { write("sh: cannot open "); write(f); write("\n"); break; } }
        }
        let in_fd = prev_r.unwrap_or(INHERIT);
        match spawn_io(cmd, args, in_fd, out_fd) {
            Some(pid) => { pids[np] = pid; np += 1; }
            None => { write("sh: "); write(cmd); write(": not found\n"); }
        }
        if let Some(r) = prev_r.take() { close(r); }
        if let Some((r, w)) = pipe_w { close(w); prev_r = Some(r); }
        if let Some(f) = file_fd { close(f); }
    }
    if let Some(r) = prev_r { close(r); }
    if bg { write("[bg started]\n"); return; }
    for i in 0..np { wait(pids[i]); }
}

fn main() {
    write("RustOS user shell (type help)\n");
    if let Some(f) = open("etc/motd", O_READ) {
        let mut m = [0u8; 160];
        if let Some(n) = read(f, &mut m) { write_bytes(&m[..n]); }
        close(f);
    }
    let mut buf = [0u8; 100];
    loop {
        write("$ ");
        let n = readline(&mut buf);
        let line = core::str::from_utf8(&buf[..n]).unwrap_or("").trim();
        if line.is_empty() { continue; }
        let (line, bg) = match line.strip_suffix('&') { Some(l) => (l.trim(), true), None => (line, false) };
        if line == "cd" || line.starts_with("cd ") {
            let dir = line[2..].trim();
            if !chdir(if dir.is_empty() { "/" } else { dir }) { write("cd: no such directory\n"); }
            continue;
        }
        match line {
            "exit" => return,
            "pwd" => { let mut b = [0u8; 64]; let n = getcwd(&mut b); write_bytes(&b[..n]); write("\n"); }
            "help" => write("builtins: help exit cd pwd | programs: ls mkdir rmdir touch cp mv cat echo pid hello count seq wc upper rm memtest spin | use > >> | and &\n"),
            _ => run_pipeline(line, bg),
        }
    }
}
