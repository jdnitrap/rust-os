#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    // usage: httpget A.B.C.D PORT /path   -> prints the response body (status line on stderr-ish first line)
    let mut a = [0u8; 128];
    let n = getarg(&mut a);
    let s = core::str::from_utf8(&a[..n]).unwrap_or("");
    let mut it = s.split(' ').filter(|x| !x.is_empty());
    let (ip, port, path) = match (it.next().and_then(parse_ip), it.next().and_then(|p| p.parse::<u16>().ok()), it.next()) {
        (Some(i), Some(p), Some(h)) => (i, p, h),
        _ => { write("usage: httpget A.B.C.D PORT /path\n"); return; }
    };
    let fd = match tcp_connect(ip, port) { Some(f) => f, None => { write("httpget: connect failed\n"); return; } };
    let mut req = [0u8; 160];
    let pre = b"GET ";
    let mut l = 0;
    req[l..l + 4].copy_from_slice(pre); l += 4;
    req[l..l + path.len()].copy_from_slice(path.as_bytes()); l += path.len();
    let post = b" HTTP/1.0\r\nHost: rustos\r\nConnection: close\r\n\r\n";
    req[l..l + post.len()].copy_from_slice(post); l += post.len();
    if write_fd(fd, &req[..l]) != Some(l) { write("httpget: send failed\n"); return; }
    let mut buf = [0u8; 512];
    let mut total = 0usize;
    let mut hdr_done = false;
    let mut tail = [0u8; 4];
    let mut status_printed = false;
    loop {
        match read(fd, &mut buf) {
            Some(0) => break,
            None => { write("httpget: connection error\n"); break; }
            Some(k) => {
                total += k;
                for i in 0..k {
                    let c = buf[i];
                    if !hdr_done {
                        if !status_printed { if c == b'\r' || c == b'\n' { status_printed = true; write("\n"); } else { write_bytes(&[c]); } }
                        tail = [tail[1], tail[2], tail[3], c];
                        if tail == *b"\r\n\r\n" { hdr_done = true; }
                    } else {
                        write_bytes(&[c]);
                    }
                }
            }
        }
    }
    close(fd);
    write("\n[httpget: "); write_dec(total as u64); write(" bytes received]\n");
}
