#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    // usage: httpd PORT [max_requests]  -- serves files from the filesystem over HTTP/1.0
    let mut a = [0u8; 32];
    let n = getarg(&mut a);
    let s = core::str::from_utf8(&a[..n]).unwrap_or("");
    let mut it = s.split(' ').filter(|x| !x.is_empty());
    let port: u16 = it.next().and_then(|p| p.parse().ok()).unwrap_or(8080);
    let max: u32 = it.next().and_then(|p| p.parse().ok()).unwrap_or(1000);
    let l = match tcp_listen(port) { Some(l) => l, None => { write("httpd: cannot listen\n"); return; } };
    write("httpd: listening on port "); write_dec(port as u64); write("\n");
    let mut served = 0;
    while served < max {
        let (c, ip, _p) = match tcp_accept(l, 1000) { Some(x) => x, None => continue };
        let mut req = [0u8; 256];
        let k = read(c, &mut req).unwrap_or(0);
        let text = core::str::from_utf8(&req[..k]).unwrap_or("");
        let path = text.split(' ').nth(1).unwrap_or("/");
        write("httpd: "); write_ip(ip); write(" GET "); write(path); write("\n");
        let mut body = [0u8; 1024];
        let bl = open(path, O_READ).map(|f| { let n = read(f, &mut body).unwrap_or(0); close(f); n });
        match bl {
            Some(n) => {
                write_fd(c, b"HTTP/1.0 200 OK\r\nContent-Type: text/plain\r\nConnection: close\r\n\r\n");
                write_fd(c, &body[..n]);
            }
            None => { write_fd(c, b"HTTP/1.0 404 Not Found\r\nConnection: close\r\n\r\nnot found\n"); }
        }
        close(c);
        served += 1;
    }
    close(l);
}
