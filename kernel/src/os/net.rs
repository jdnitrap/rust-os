#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;
use alloc::collections::VecDeque;
use alloc::string::String;
use alloc::vec::Vec;

// Minimal IPv4 stack: Ethernet, ARP, ICMP echo, UDP sockets, DHCP client. Runs in the "net" kernel thread
// (polling the NIC every tick) so syscalls only enqueue/dequeue. No TCP yet.

pub struct NetState {
    pub ip: [u8; 4],
    pub mask: [u8; 4],
    pub gw: [u8; 4],
    pub dns: [u8; 4],
    pub configured: bool,
    arp: Vec<([u8; 4], [u8; 6])>,
    ping_id: u16,
    ping_seq: u16,
    ping_reply_tick: Option<u64>,
    ip_id: u16,
    dhcp_xid: u32,
    dhcp_state: u8, // 0 idle, 1 discover sent, 2 request sent, 3 bound
    dhcp_offer: Option<([u8; 4], [u8; 4])>, // (yiaddr, server id)
    pub rx_dropped: u64,
}

pub static mut NET: NetState = NetState {
    ip: [0; 4], mask: [0; 4], gw: [0; 4], dns: [0; 4], configured: false, arp: Vec::new(),
    ping_id: 0x5242, ping_seq: 0, ping_reply_tick: None, ip_id: 1, dhcp_xid: 0x52555354, dhcp_state: 0,
    dhcp_offer: None, rx_dropped: 0,
};

pub struct UdpSock {
    pub port: u16,
    pub rxq: VecDeque<([u8; 4], u16, Vec<u8>)>,
    pub refs: usize,
}
pub static mut UDP: Vec<Option<UdpSock>> = Vec::new();

/// Network state accessor (single CPU; callers hold IRQs off or run in the net thread).
pub fn net() -> &'static mut NetState { unsafe { &mut *core::ptr::addr_of_mut!(NET) } }
fn udp_table() -> &'static mut Vec<Option<UdpSock>> { unsafe { &mut *core::ptr::addr_of_mut!(UDP) } }
static NEXT_EPHEMERAL: core::sync::atomic::AtomicU16 = core::sync::atomic::AtomicU16::new(49152);

fn be16(b: &[u8], o: usize) -> u16 { u16::from_be_bytes([b[o], b[o + 1]]) }
fn be32(b: &[u8], o: usize) -> u32 { u32::from_be_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) }
fn ip4(b: &[u8], o: usize) -> [u8; 4] { [b[o], b[o + 1], b[o + 2], b[o + 3]] }
pub fn ip_to_u32(ip: [u8; 4]) -> u32 { u32::from_be_bytes(ip) }
pub fn u32_to_ip(v: u32) -> [u8; 4] { v.to_be_bytes() }

pub fn net_checksum(data: &[u8]) -> u16 { checksum(data) }

fn checksum(data: &[u8]) -> u16 {
    let mut sum = 0u32;
    let mut i = 0;
    while i + 1 < data.len() { sum += u16::from_be_bytes([data[i], data[i + 1]]) as u32; i += 2; }
    if i < data.len() { sum += (data[i] as u32) << 8; }
    while sum >> 16 != 0 { sum = (sum & 0xffff) + (sum >> 16); }
    !(sum as u16)
}

const BCAST: [u8; 6] = [0xff; 6];

fn eth_frame(dst: [u8; 6], ethertype: u16, payload: &[u8]) -> Vec<u8> {
    let mut f = Vec::with_capacity(14 + payload.len().max(46));
    f.extend_from_slice(&dst);
    f.extend_from_slice(&nic_mac());
    f.extend_from_slice(&ethertype.to_be_bytes());
    f.extend_from_slice(payload);
    while f.len() < 60 { f.push(0); } // minimum frame size
    f
}

// ---------------- ARP ----------------

fn arp_lookup(ip: [u8; 4]) -> Option<[u8; 6]> {
    net().arp.iter().find(|(i, _)| *i == ip).map(|(_, m)| *m)
}

/// Remember who delivered a packet from `ip`: on-link sources map to their own MAC, off-link ones to the gateway.
fn arp_learn_hop(ip: [u8; 4], mac: [u8; 6]) {
    let n = net();
    let on_link = (0..4).all(|i| ip[i] & n.mask[i] == n.ip[i] & n.mask[i]);
    arp_learn(if on_link { ip } else { n.gw }, mac);
}

fn arp_learn(ip: [u8; 4], mac: [u8; 6]) {
    let n = net();
    if let Some(e) = n.arp.iter_mut().find(|(i, _)| *i == ip) { e.1 = mac; return; }
    if n.arp.len() >= 16 { n.arp.remove(0); }
    n.arp.push((ip, mac));
}

fn arp_packet(op: u16, tmac: [u8; 6], tip: [u8; 4]) -> Vec<u8> {
    let n = net();
    let mut p = Vec::with_capacity(28);
    p.extend_from_slice(&1u16.to_be_bytes());      // hardware: ethernet
    p.extend_from_slice(&0x0800u16.to_be_bytes()); // protocol: IPv4
    p.push(6); p.push(4);
    p.extend_from_slice(&op.to_be_bytes());
    p.extend_from_slice(&nic_mac());
    p.extend_from_slice(&n.ip);
    p.extend_from_slice(&tmac);
    p.extend_from_slice(&tip);
    p
}

/// Resolve `ip` to a MAC (the gateway for off-subnet destinations), asking via ARP and waiting up to ~1 s.
fn resolve(ip: [u8; 4]) -> Option<[u8; 6]> {
    let n = net();
    let hop = if (0..4).all(|i| ip[i] & n.mask[i] == n.ip[i] & n.mask[i]) { ip } else { n.gw };
    if let Some(m) = arp_lookup(hop) { return Some(m); }
    for _ in 0..4 {
        nic_send(&eth_frame(BCAST, 0x0806, &arp_packet(1, [0; 6], hop)));
        for _ in 0..25 {
            sleep_ticks(1);
            if let Some(m) = arp_lookup(hop) { return Some(m); }
        }
    }
    None
}

// ---------------- IPv4 ----------------

fn ip_packet(src: [u8; 4], dst: [u8; 4], proto: u8, payload: &[u8]) -> Vec<u8> {
    let n = net();
    let total = 20 + payload.len();
    let mut p = Vec::with_capacity(total);
    p.push(0x45); p.push(0);
    p.extend_from_slice(&(total as u16).to_be_bytes());
    p.extend_from_slice(&n.ip_id.to_be_bytes());
    n.ip_id = n.ip_id.wrapping_add(1);
    p.extend_from_slice(&0x4000u16.to_be_bytes()); // DF
    p.push(64); p.push(proto);
    p.extend_from_slice(&[0, 0]);
    p.extend_from_slice(&src);
    p.extend_from_slice(&dst);
    let c = checksum(&p[..20]);
    p[10] = (c >> 8) as u8; p[11] = c as u8;
    p.extend_from_slice(payload);
    p
}

/// Non-blocking send for the net thread: uses only the ARP cache (drops the packet if the next hop is unknown).
pub fn ip_send_nb(dst: [u8; 4], proto: u8, payload: &[u8]) -> bool {
    let n = net();
    if !n.configured || !nic_present() { return false; }
    let hop = if (0..4).all(|i| dst[i] & n.mask[i] == n.ip[i] & n.mask[i]) { dst } else { n.gw };
    let mac = match arp_lookup(hop) { Some(m) => m, None => return false };
    nic_send(&eth_frame(mac, 0x0800, &ip_packet(n.ip, dst, proto, payload)))
}

/// Send an IPv4 packet to `dst` (resolving the next hop). Returns false if unreachable.
pub fn ip_send(dst: [u8; 4], proto: u8, payload: &[u8]) -> bool {
    let (src, up) = { let n = net(); (n.ip, n.configured) };
    if !up || !nic_present() { return false; }
    let mac = match resolve(dst) { Some(m) => m, None => return false };
    nic_send(&eth_frame(mac, 0x0800, &ip_packet(src, dst, proto, payload)))
}

// ---------------- ICMP ----------------

/// Send an echo request and wait up to `timeout` ticks; returns the round-trip time in ticks.
pub fn ping(dst: [u8; 4], timeout: u64) -> Option<u64> {
    let (id, seq) = {
        let n = net();
        n.ping_seq = n.ping_seq.wrapping_add(1);
        n.ping_reply_tick = None;
        (n.ping_id, n.ping_seq)
    };
    let mut icmp = Vec::new();
    icmp.push(8); icmp.push(0); icmp.extend_from_slice(&[0, 0]);
    icmp.extend_from_slice(&id.to_be_bytes());
    icmp.extend_from_slice(&seq.to_be_bytes());
    icmp.extend_from_slice(b"rustos-ping-payload-0123456789ab");
    let c = checksum(&icmp);
    icmp[2] = (c >> 8) as u8; icmp[3] = c as u8;
    let t0 = ticks();
    if !ip_send(dst, 1, &icmp) { return None; }
    while ticks() - t0 < timeout {
        if let Some(t) = net().ping_reply_tick { return Some(t - t0); }
        if cur_interrupted() { return None; }
        sleep_ticks(1);
    }
    None
}

// ---------------- UDP ----------------

pub fn udp_open(port: u16) -> Option<usize> {
    let f = irq_save();
    let udp = udp_table();
    if udp.iter().filter(|x| x.is_some()).count() >= 64 { irq_restore(f); return None; }
    let port = if port != 0 { port } else {
        let n = NEXT_EPHEMERAL.load(core::sync::atomic::Ordering::Relaxed);
        let n = if n >= 65000 { 49152 } else { n + 1 };
        NEXT_EPHEMERAL.store(n, core::sync::atomic::Ordering::Relaxed);
        n
    };
    let r = if udp.iter().flatten().any(|s| s.port == port) { None } else {
        let s = UdpSock { port, rxq: VecDeque::new(), refs: 1 };
        match udp.iter().position(|x| x.is_none()) {
            Some(i) => { udp[i] = Some(s); Some(i) }
            None => { udp.push(Some(s)); Some(udp.len() - 1) }
        }
    };
    irq_restore(f);
    r
}

pub fn udp_ref(id: usize, delta: isize) {
    let f = irq_save();
    let udp = udp_table();
    if let Some(Some(s)) = udp.get_mut(id) {
        s.refs = (s.refs as isize + delta) as usize;
        if s.refs == 0 { udp[id] = None; }
    }
    irq_restore(f);
}

pub fn udp_port(id: usize) -> Option<u16> {
    udp_table().get(id).and_then(|s| s.as_ref().map(|s| s.port))
}

pub fn udp_sendto(id: usize, dst: [u8; 4], dport: u16, data: &[u8]) -> bool {
    let sport = match udp_port(id) { Some(p) => p, None => return false };
    if data.len() > 1400 { return false; }
    let mut u = Vec::with_capacity(8 + data.len());
    u.extend_from_slice(&sport.to_be_bytes());
    u.extend_from_slice(&dport.to_be_bytes());
    u.extend_from_slice(&((8 + data.len()) as u16).to_be_bytes());
    u.extend_from_slice(&[0, 0]); // checksum optional for IPv4
    u.extend_from_slice(data);
    ip_send(dst, 17, &u)
}

/// Wait up to `timeout` ticks for a datagram: (src ip, src port, payload).
pub fn udp_recvfrom(id: usize, timeout: u64) -> Option<([u8; 4], u16, Vec<u8>)> {
    let t0 = ticks();
    loop {
        let f = irq_save();
        let got = udp_table().get_mut(id).and_then(|s| s.as_mut()).and_then(|s| s.rxq.pop_front());
        irq_restore(f);
        if got.is_some() { return got; }
        if ticks() - t0 >= timeout || cur_interrupted() { return None; }
        sleep_ticks(1);
    }
}

fn udp_deliver(src: [u8; 4], sport: u16, dport: u16, data: &[u8]) {
    let f = irq_save();
    let udp = udp_table();
    if let Some(s) = udp.iter_mut().flatten().find(|s| s.port == dport) {
        if s.rxq.len() < 32 { s.rxq.push_back((src, sport, data.to_vec())); }
    }
    irq_restore(f);
}

// ---------------- DHCP ----------------

fn dhcp_send(msg_type: u8, requested: Option<([u8; 4], [u8; 4])>) {
    let n = net();
    let mut d = alloc::vec![0u8; 240];
    d[0] = 1; d[1] = 1; d[2] = 6;
    d[4..8].copy_from_slice(&n.dhcp_xid.to_be_bytes());
    d[10] = 0x80; // broadcast flag
    d[28..34].copy_from_slice(&nic_mac());
    d[236..240].copy_from_slice(&[99, 130, 83, 99]);
    d.extend_from_slice(&[53, 1, msg_type]);
    if let Some((ip, server)) = requested {
        d.extend_from_slice(&[50, 4]); d.extend_from_slice(&ip);
        d.extend_from_slice(&[54, 4]); d.extend_from_slice(&server);
    }
    d.extend_from_slice(&[55, 3, 1, 3, 6, 255]);
    let mut u = Vec::new();
    u.extend_from_slice(&68u16.to_be_bytes());
    u.extend_from_slice(&67u16.to_be_bytes());
    u.extend_from_slice(&((8 + d.len()) as u16).to_be_bytes());
    u.extend_from_slice(&[0, 0]);
    u.extend_from_slice(&d);
    let ipp = ip_packet([0; 4], [255; 4], 17, &u);
    nic_send(&eth_frame(BCAST, 0x0800, &ipp));
}

fn dhcp_rx(d: &[u8]) {
    let n = net();
    if d.len() < 241 || d[0] != 2 || be32(d, 4) != n.dhcp_xid || d[236..240] != [99, 130, 83, 99] { return; }
    let yi = ip4(d, 16);
    let (mut mtype, mut server, mut mask, mut gw, mut dns) = (0u8, [0u8; 4], [255, 255, 255, 0], [0u8; 4], [0u8; 4]);
    let mut i = 240;
    while i + 1 < d.len() {
        let t = d[i];
        if t == 255 { break; }
        if t == 0 { i += 1; continue; }
        let l = d[i + 1] as usize;
        if i + 2 + l > d.len() { break; }
        let v = &d[i + 2..i + 2 + l];
        match t {
            53 if l >= 1 => mtype = v[0],
            54 if l >= 4 => server = [v[0], v[1], v[2], v[3]],
            1 if l >= 4 => mask = [v[0], v[1], v[2], v[3]],
            3 if l >= 4 => gw = [v[0], v[1], v[2], v[3]],
            6 if l >= 4 => dns = [v[0], v[1], v[2], v[3]],
            _ => {}
        }
        i += 2 + l;
    }
    match (mtype, n.dhcp_state) {
        (2, 1) => { n.dhcp_offer = Some((yi, server)); }
        (5, 2) => {
            n.ip = yi; n.mask = mask; n.gw = gw; n.dns = dns;
            n.configured = true; n.dhcp_state = 3;
        }
        _ => {}
    }
}

/// Acquire an address via DHCP (blocking, ~3 attempts). Returns true when bound.
fn dhcp_run() -> bool {
    for _attempt in 0..3 {
        { let n = net(); n.dhcp_state = 1; n.dhcp_offer = None; n.dhcp_xid = n.dhcp_xid.wrapping_add(1); }
        dhcp_send(1, None);
        let mut waited = 0;
        while waited < 100 {
            nic_poll(|f| net_rx(f));
            if let Some((ip, server)) = net().dhcp_offer {
                net().dhcp_state = 2;
                dhcp_send(3, Some((ip, server)));
                let mut w2 = 0;
                while w2 < 100 {
                    nic_poll(|f| net_rx(f));
                    if net().configured { return true; }
                    sleep_ticks(1); w2 += 1;
                }
                break;
            }
            sleep_ticks(1); waited += 1;
        }
    }
    false
}

// ---------------- receive path ----------------

pub fn net_rx(f: &[u8]) {
    if f.len() < 14 { return; }
    let mac = nic_mac();
    let dst: [u8; 6] = [f[0], f[1], f[2], f[3], f[4], f[5]];
    if dst != mac && dst != BCAST { return; }
    let src: [u8; 6] = [f[6], f[7], f[8], f[9], f[10], f[11]];
    let et = be16(f, 12);
    let p = &f[14..];
    let n = net();
    match et {
        0x0806 if p.len() >= 28 => {
            let op = be16(p, 6);
            let (smac, sip, tip) = ([p[8], p[9], p[10], p[11], p[12], p[13]], ip4(p, 14), ip4(p, 24));
            arp_learn(sip, smac);
            if op == 1 && n.configured && tip == n.ip {
                nic_send(&eth_frame(smac, 0x0806, &arp_packet(2, smac, sip)));
            }
        }
        0x0800 if p.len() >= 20 && p[0] >> 4 == 4 => {
            let ihl = ((p[0] & 15) as usize) * 4;
            let total = be16(p, 2) as usize;
            if ihl < 20 || total < ihl || total > p.len() { n.rx_dropped += 1; return; }
            let (proto, sip, dip) = (p[9], ip4(p, 12), ip4(p, 16));
            if n.configured && sip[0] != 0 && sip != [255; 4] { arp_learn_hop(sip, src); }
            let body = &p[ihl..total];
            if n.configured && dip != n.ip && dip != [255; 4] { return; }
            match proto {
                1 if body.len() >= 8 => {
                    if body[0] == 8 && n.configured {
                        // echo request -> reply
                        let mut r = body.to_vec();
                        r[0] = 0; r[2] = 0; r[3] = 0;
                        let c = checksum(&r);
                        r[2] = (c >> 8) as u8; r[3] = c as u8;
                        arp_learn(sip, src);
                        ip_send_nb(sip, 1, &r);
                    } else if body[0] == 0 && be16(body, 4) == n.ping_id && be16(body, 6) == n.ping_seq {
                        n.ping_reply_tick = Some(ticks());
                    }
                }
                6 => { tcp_input(sip, body); }
                17 if body.len() >= 8 => {
                    let (sp, dp) = (be16(body, 0), be16(body, 2));
                    let ulen = (be16(body, 4) as usize).min(body.len());
                    if ulen < 8 { return; }
                    if dp == 68 { dhcp_rx(&body[8..ulen]); } else { udp_deliver(sip, sp, dp, &body[8..ulen]); }
                }
                _ => {}
            }
        }
        _ => {}
    }
}

pub extern "C" fn net_thread() {
    if !nic_present() { return; }
    if dhcp_run() {
        let n = net();
        event(EV_NET_UP, ip_to_u32(n.ip) as u64, 0);
        kprintln!("[NET] DHCP bound: ip={}.{}.{}.{} gw={}.{}.{}.{} dns={}.{}.{}.{}", n.ip[0], n.ip[1], n.ip[2], n.ip[3], n.gw[0], n.gw[1], n.gw[2], n.gw[3], n.dns[0], n.dns[1], n.dns[2], n.dns[3]);
    } else {
        kprintln!("[NET] DHCP failed (no lease)");
    }
    // learn the gateway's MAC up front so the (non-blocking) net-thread paths can reply immediately
    let gw = net().gw;
    for _ in 0..3 {
        if arp_lookup(gw).is_some() { break; }
        nic_send(&eth_frame(BCAST, 0x0806, &arp_packet(1, [0; 6], gw)));
        for _ in 0..30 { nic_poll(|f| net_rx(f)); if arp_lookup(gw).is_some() { break; } sleep_ticks(1); }
    }
    loop {
        nic_poll(|f| net_rx(f));
        tcp_tick();
        ssh_accept_connection();
        ssh_handle_sessions();
        sleep_ticks(1);
    }
}

pub fn netinfo_string() -> String {
    let n = net();
    let m = nic_mac();
    if !nic_present() { return String::from("no network device"); }
    alloc::format!("mac={:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x} ip={}.{}.{}.{} mask={}.{}.{}.{} gw={}.{}.{}.{} dns={}.{}.{}.{} {}",
        m[0], m[1], m[2], m[3], m[4], m[5],
        n.ip[0], n.ip[1], n.ip[2], n.ip[3], n.mask[0], n.mask[1], n.mask[2], n.mask[3],
        n.gw[0], n.gw[1], n.gw[2], n.gw[3], n.dns[0], n.dns[1], n.dns[2], n.dns[3],
        if n.configured { "up" } else { "down" })
}
