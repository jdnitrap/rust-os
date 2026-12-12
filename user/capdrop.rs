#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    // usage: capdrop A.B.C.D PORT  -- connect, drop `net`, then try to use the open socket
    let mut a = [0u8; 64];
    let n = getarg(&mut a);
    let s = core::str::from_utf8(&a[..n]).unwrap_or("");
    let mut it = s.split(' ').filter(|x| !x.is_empty());
    let (ip, port) = match (it.next().and_then(parse_ip), it.next().and_then(|p| p.parse::<u16>().ok())) {
        (Some(i), Some(p)) => (i, p),
        _ => { write("usage: capdrop A.B.C.D PORT\n"); return; }
    };
    let fd = match tcp_connect(ip, port) { Some(f) => f, None => { write("capdrop: connect failed\n"); return; } };
    setcaps(CAP_FS | CAP_SPAWN | CAP_SIGNAL); // drop net while the socket is open
    let w = write_fd(fd, b"GET / HTTP/1.0\r\n\r\n");
    write(if w.is_some() { "write after dropping net: STILL ALLOWED (hole)\n" } else { "write after dropping net: denied\n" });
    let mut b = [0u8; 16];
    let r = read(fd, &mut b);
    write(if r.is_some() { "read after dropping net: STILL ALLOWED (hole)\n" } else { "read after dropping net: denied\n" });
    close(fd);
}
