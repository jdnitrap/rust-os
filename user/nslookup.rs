#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    let mut a = [0u8; 64];
    let n = getarg(&mut a);
    let name = core::str::from_utf8(&a[..n]).unwrap_or("").trim();
    if name.is_empty() { write("usage: nslookup NAME\n"); return; }
    // DNS server from netinfo ("... dns=a.b.c.d ...")
    let mut info = [0u8; 160];
    let m = netinfo(&mut info);
    let text = core::str::from_utf8(&info[..m]).unwrap_or("");
    let dns = match text.split(' ').find_map(|t| t.strip_prefix("dns=")).and_then(parse_ip) { Some(d) => d, None => { write("nslookup: no dns server\n"); return; } };
    // query: header + QNAME + QTYPE A + QCLASS IN
    let mut q = [0u8; 128];
    let mut len: usize;
    let id = 0x5253u16;
    q[0] = (id >> 8) as u8; q[1] = id as u8; q[2] = 1; q[3] = 0; q[5] = 1; // RD, QDCOUNT=1
    len = 12;
    for label in name.split('.') {
        if label.is_empty() || label.len() > 63 || len + label.len() + 6 > q.len() { write("nslookup: bad name\n"); return; }
        q[len] = label.len() as u8; len += 1;
        q[len..len + label.len()].copy_from_slice(label.as_bytes()); len += label.len();
    }
    q[len] = 0; len += 1;
    q[len] = 0; q[len + 1] = 1; q[len + 2] = 0; q[len + 3] = 1; len += 4;
    let fd = match udp_socket(0) { Some(f) => f, None => { write("nslookup: no socket\n"); return; } };
    sendto(fd, dns, 53, &q[..len]);
    let mut r = [0u8; 512];
    let (rl, _, _) = match recvfrom(fd, &mut r, 400) { Some(x) => x, None => { write("nslookup: no answer (timeout)\n"); return; } };
    let ancount = ((r[6] as usize) << 8) | r[7] as usize;
    // skip the question
    let mut p = 12;
    while p < rl && r[p] != 0 { p += r[p] as usize + 1; }
    p += 5;
    let mut found = false;
    for _ in 0..ancount {
        // name (possibly compressed)
        if p >= rl { break; }
        if r[p] & 0xc0 == 0xc0 { p += 2; } else { while p < rl && r[p] != 0 { p += r[p] as usize + 1; } p += 1; }
        if p + 10 > rl { break; }
        let t = ((r[p] as u16) << 8) | r[p + 1] as u16;
        let rdlen = ((r[p + 8] as usize) << 8) | r[p + 9] as usize;
        p += 10;
        if t == 1 && rdlen == 4 && p + 4 <= rl {
            write(name); write(" -> ");
            write_ip(u32::from_be_bytes([r[p], r[p + 1], r[p + 2], r[p + 3]])); write("\n");
            found = true;
            break;
        }
        p += rdlen;
    }
    if !found { write("nslookup: no A record ("); write("rcode "); write_dec((r[3] & 15) as u64); write(")\n"); }
    close(fd);
}
