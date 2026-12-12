#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    // usage: udpecho A.B.C.D PORT message...
    let mut a = [0u8; 128];
    let n = getarg(&mut a);
    let s = core::str::from_utf8(&a[..n]).unwrap_or("");
    let mut it = s.splitn(3, ' ');
    let (ip, port, msg) = match (it.next().and_then(parse_ip), it.next().and_then(|p| p.parse::<u16>().ok()), it.next()) {
        (Some(i), Some(p), Some(m)) => (i, p, m),
        _ => { write("usage: udpecho A.B.C.D PORT message\n"); return; }
    };
    let fd = match udp_socket(0) { Some(f) => f, None => { write("udpecho: no socket\n"); return; } };
    if !sendto(fd, ip, port, msg.as_bytes()) { write("udpecho: send failed (no route?)\n"); return; }
    let mut buf = [0u8; 256];
    match recvfrom(fd, &mut buf, 300) {
        Some((len, sip, sport)) => {
            write("udpecho reply from "); write_ip(sip); write(":"); write_dec(sport as u64); write(": ");
            write_bytes(&buf[..len]); write("\n");
        }
        None => write("udpecho: timeout\n"),
    }
    close(fd);
}
