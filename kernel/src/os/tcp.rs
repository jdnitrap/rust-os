#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;
use alloc::collections::VecDeque;
use alloc::vec::Vec;

// TCP: active + passive open, in-order receive with ACKs, go-back-N retransmission with a fixed RTO,
// FIN handshakes, flow control by the peer's window. Sockets are file descriptors (Fd::Tcp).
// Known limits: no congestion control, no out-of-order buffering, no TIME_WAIT, no SACK/window scaling.

const FIN: u8 = 0x01;
const SYN: u8 = 0x02;
const RST: u8 = 0x04;
const PSH: u8 = 0x08;
const ACK: u8 = 0x10;

const MSS: usize = 1400;
const RTO_TICKS: u64 = 30;
const MAX_RETRIES: u8 = 8;
const RX_CAP: usize = 64 * 1024;
const TX_WINDOW: usize = 16 * 1024;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum St { Closed, Listen, SynSent, SynRcvd, Established, FinWait1, FinWait2, CloseWait, LastAck }

pub struct Tcp {
    pub st: St,
    lport: u16,
    rip: [u8; 4],
    rport: u16,
    snd_una: u32,
    snd_nxt: u32,
    rcv_nxt: u32,
    snd_wnd: u32,
    rx: VecDeque<u8>,
    unacked: VecDeque<u8>,
    fin_sent: bool,
    fin_rcvd: bool,
    err: bool,
    last_tx: u64,
    retries: u8,
    pub refs: usize,
    accept_q: VecDeque<usize>,
    parent: Option<usize>,
}

pub static mut TCPS: Vec<Option<Tcp>> = Vec::new();
static NEXT_PORT: core::sync::atomic::AtomicU16 = core::sync::atomic::AtomicU16::new(40000);

fn tcps() -> &'static mut Vec<Option<Tcp>> { unsafe { &mut *core::ptr::addr_of_mut!(TCPS) } }

fn new_sock(st: St, lport: u16, rip: [u8; 4], rport: u16) -> usize {
    let isn = random_u64() as u32;
    let s = Tcp {
        st, lport, rip, rport, snd_una: isn, snd_nxt: isn, rcv_nxt: 0, snd_wnd: 8192,
        rx: VecDeque::new(), unacked: VecDeque::new(), fin_sent: false, fin_rcvd: false, err: false,
        last_tx: 0, retries: 0, refs: 1, accept_q: VecDeque::new(), parent: None,
    };
    let t = tcps();
    match t.iter().position(|x| x.is_none()) {
        Some(i) => { t[i] = Some(s); i }
        None => { t.push(Some(s)); t.len() - 1 }
    }
}

fn pseudo_checksum(src: [u8; 4], dst: [u8; 4], seg: &[u8]) -> u16 {
    let mut b = Vec::with_capacity(12 + seg.len());
    b.extend_from_slice(&src); b.extend_from_slice(&dst);
    b.push(0); b.push(6);
    b.extend_from_slice(&(seg.len() as u16).to_be_bytes());
    b.extend_from_slice(seg);
    net_checksum(&b)
}

/// Build and send one segment for socket `id`. `blocking` allows ARP waits (user context only).
fn send_seg(id: usize, flags: u8, seq: u32, payload: &[u8], blocking: bool) {
    let (rip, lport, rport, ack, wnd, syn) = {
        let s = match tcps()[id].as_ref() { Some(s) => s, None => return };
        let w = (RX_CAP - s.rx.len().min(RX_CAP)).min(65535) as u16;
        (s.rip, s.lport, s.rport, s.rcv_nxt, w, flags & SYN != 0)
    };
    let hl = if syn { 24 } else { 20 };
    let mut seg = Vec::with_capacity(hl + payload.len());
    seg.extend_from_slice(&lport.to_be_bytes());
    seg.extend_from_slice(&rport.to_be_bytes());
    seg.extend_from_slice(&seq.to_be_bytes());
    seg.extend_from_slice(&(if flags & ACK != 0 { ack } else { 0 }).to_be_bytes());
    seg.push(((hl / 4) as u8) << 4);
    seg.push(flags);
    seg.extend_from_slice(&wnd.to_be_bytes());
    seg.extend_from_slice(&[0, 0, 0, 0]); // checksum, urgent
    if syn { seg.extend_from_slice(&[2, 4]); seg.extend_from_slice(&(MSS as u16).to_be_bytes()); }
    seg.extend_from_slice(payload);
    let ip = net().ip;
    let c = pseudo_checksum(ip, rip, &seg);
    seg[16] = (c >> 8) as u8; seg[17] = c as u8;
    if blocking { ip_send(rip, 6, &seg); } else { ip_send_nb(rip, 6, &seg); }
    if let Some(s) = tcps()[id].as_mut() { s.last_tx = ticks(); }
}

fn send_ack(id: usize, blocking: bool) {
    let seq = tcps()[id].as_ref().map_or(0, |s| s.snd_nxt);
    send_seg(id, ACK, seq, &[], blocking);
}

fn send_rst(dst: [u8; 4], sport: u16, dport: u16, seq: u32, ack: u32) {
    // stateless reset for segments that match no socket
    let mut seg = Vec::with_capacity(20);
    seg.extend_from_slice(&dport.to_be_bytes());
    seg.extend_from_slice(&sport.to_be_bytes());
    seg.extend_from_slice(&seq.to_be_bytes());
    seg.extend_from_slice(&ack.to_be_bytes());
    seg.push(5 << 4); seg.push(RST | ACK);
    seg.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 0]);
    let ip = net().ip;
    let c = pseudo_checksum(ip, dst, &seg);
    seg[16] = (c >> 8) as u8; seg[17] = c as u8;
    ip_send_nb(dst, 6, &seg);
}

// ---------------- API used by the fd layer / syscalls ----------------

pub fn tcp_connect(ip: [u8; 4], port: u16) -> Option<usize> {
    if tcps().iter().filter(|x| x.is_some()).count() >= 128 { return None; }
    if !net().configured { return None; }
    let lport = {
        let n = NEXT_PORT.load(core::sync::atomic::Ordering::Relaxed);
        let n = if n >= 49000 { 40000 } else { n + 1 };
        NEXT_PORT.store(n, core::sync::atomic::Ordering::Relaxed);
        n
    };
    let id = { let f = irq_save(); let i = new_sock(St::SynSent, lport, ip, port); irq_restore(f); i };
    let seq = { let s = tcps()[id].as_mut().unwrap(); s.snd_nxt = s.snd_una.wrapping_add(1); s.snd_una };
    send_seg(id, SYN, seq, &[], true);
    let t0 = ticks();
    loop {
        match tcps()[id].as_ref().map(|s| s.st) {
            Some(St::Established) => return Some(id),
            Some(St::SynSent) => {}
            _ => break,
        }
        if ticks() - t0 > 600 || cur_interrupted() { break; }
        sleep_ticks(1);
    }
    tcp_unref(id);
    None
}

pub fn tcp_listen(port: u16) -> Option<usize> {
    if tcps().iter().filter(|x| x.is_some()).count() >= 128 { return None; }
    let f = irq_save();
    let r = if tcps().iter().flatten().any(|s| s.st == St::Listen && s.lport == port) { None } else { Some(new_sock(St::Listen, port, [0; 4], 0)) };
    irq_restore(f);
    r
}

/// Wait up to `timeout` ticks for a connection on listener `id`; returns (new socket, peer ip, peer port).
pub fn tcp_accept(id: usize, timeout: u64) -> Option<(usize, [u8; 4], u16)> {
    let t0 = ticks();
    loop {
        let f = irq_save();
        let mut info = None;
        while let Some(c) = tcps().get_mut(id).and_then(|s| s.as_mut()).and_then(|s| s.accept_q.pop_front()) {
            if let Some(Some(cs)) = tcps().get_mut(c) {
                if cs.st != St::Closed { cs.parent = None; cs.refs = 1; info = Some((c, cs.rip, cs.rport)); break; }
            }
        }
        irq_restore(f);
        if info.is_some() { return info; }
        if ticks() - t0 >= timeout || cur_interrupted() { return None; }
        sleep_ticks(1);
    }
}

/// Some(n > 0): data; Some(0): orderly EOF; None: reset / error / interrupted.
pub fn tcp_read(id: usize, buf: &mut [u8]) -> Option<usize> {
    loop {
        let f = irq_save();
        let r = match tcps().get_mut(id).and_then(|s| s.as_mut()) {
            None => Some(None),
            Some(s) => {
                if !s.rx.is_empty() {
                    let n = buf.len().min(s.rx.len());
                    for i in 0..n { buf[i] = s.rx.pop_front().unwrap(); }
                    Some(Some(n))
                } else if s.err { Some(None) }
                else if s.fin_rcvd || s.st == St::Closed { Some(Some(0)) }
                else { None }
            }
        };
        irq_restore(f);
        if let Some(x) = r {
            // window update after the app drained data
            return x;
        }
        if cur_interrupted() { return None; }
        sleep_ticks(1);
    }
}

pub fn tcp_write(id: usize, data: &[u8]) -> Option<usize> {
    let mut done = 0;
    while done < data.len() {
        let chunk = {
            let f = irq_save();
            let r = match tcps().get_mut(id).and_then(|s| s.as_mut()) {
                None => Err(()),
                Some(s) if s.err || !matches!(s.st, St::Established | St::CloseWait) => Err(()),
                Some(s) => {
                    let inflight = s.unacked.len();
                    let win = (s.snd_wnd as usize).min(TX_WINDOW);
                    if inflight >= win { Ok(None) } else {
                        let n = (data.len() - done).min(MSS).min(win - inflight);
                        let seq = s.snd_nxt;
                        s.unacked.extend(data[done..done + n].iter().copied());
                        s.snd_nxt = s.snd_nxt.wrapping_add(n as u32);
                        Ok(Some((seq, n)))
                    }
                }
            };
            irq_restore(f);
            r
        };
        match chunk {
            Err(()) => return if done > 0 { Some(done) } else { None },
            Ok(None) => { if cur_interrupted() { return if done > 0 { Some(done) } else { None }; } sleep_ticks(1); }
            Ok(Some((seq, n))) => {
                send_seg(id, ACK | PSH, seq, &data[done..done + n], true);
                done += n;
            }
        }
    }
    Some(done)
}

/// Application closed its last reference: finish the connection from the net thread.
pub fn tcp_unref(id: usize) {
    let f = irq_save();
    if let Some(Some(s)) = tcps().get_mut(id) {
        s.refs = s.refs.saturating_sub(1);
    }
    irq_restore(f);
}

pub fn tcp_ref(id: usize) {
    let f = irq_save();
    if let Some(Some(s)) = tcps().get_mut(id) { s.refs += 1; }
    irq_restore(f);
}

pub fn tcp_peer(id: usize) -> Option<([u8; 4], u16)> {
    tcps().get(id).and_then(|s| s.as_ref()).map(|s| (s.rip, s.rport))
}

fn begin_close(id: usize) {
    let (do_fin, seq) = match tcps()[id].as_mut() {
        Some(s) if s.st == St::Established || s.st == St::CloseWait => {
            let seq = s.snd_nxt;
            s.snd_nxt = s.snd_nxt.wrapping_add(1);
            s.fin_sent = true;
            s.st = if s.st == St::Established { St::FinWait1 } else { St::LastAck };
            (true, seq)
        }
        _ => (false, 0),
    };
    if do_fin { send_seg(id, FIN | ACK, seq, &[], false); }
}

// ---------------- receive path (net thread) ----------------

pub fn tcp_input(sip: [u8; 4], seg: &[u8]) {
    if seg.len() < 20 { return; }
    let ip = net().ip;
    if pseudo_checksum(sip, ip, seg) != 0 { return; } // bad checksum
    let (sport, dport) = (u16::from_be_bytes([seg[0], seg[1]]), u16::from_be_bytes([seg[2], seg[3]]));
    let seq = u32::from_be_bytes([seg[4], seg[5], seg[6], seg[7]]);
    let ack = u32::from_be_bytes([seg[8], seg[9], seg[10], seg[11]]);
    let off = ((seg[12] >> 4) as usize) * 4;
    let flags = seg[13];
    let wnd = u16::from_be_bytes([seg[14], seg[15]]) as u32;
    if off < 20 || off > seg.len() { return; }
    let payload = &seg[off..];

    let f = irq_save();
    // exact match first, else a listener for SYN
    let t = tcps();
    let mut sid = t.iter().position(|s| matches!(s, Some(s) if s.lport == dport && s.rip == sip && s.rport == sport && s.st != St::Listen && s.st != St::Closed));
    if sid.is_none() && flags & SYN != 0 && flags & ACK == 0 {
        if let Some(l) = t.iter().position(|s| matches!(s, Some(s) if s.st == St::Listen && s.lport == dport)) {
            if t.iter().filter(|x| x.is_some()).count() >= 128 { irq_restore(f); return; } // table full: drop the SYN
            let c = new_sock(St::SynRcvd, dport, sip, sport);
            let s = tcps()[c].as_mut().unwrap();
            s.rcv_nxt = seq.wrapping_add(1);
            s.snd_nxt = s.snd_una.wrapping_add(1);
            s.parent = Some(l);
            s.refs = 0; // owned by the listener until accepted
            let isn = s.snd_una;
            send_seg(c, SYN | ACK, isn, &[], false);
            irq_restore(f);
            return;
        }
    }
    let id = match sid.take() {
        Some(i) => i,
        None => {
            if flags & RST == 0 {
                let plen = payload.len() as u32 + (flags & (SYN | FIN)).count_ones();
                if flags & ACK != 0 { send_rst(sip, sport, dport, ack, 0); } else { send_rst(sip, sport, dport, 0, seq.wrapping_add(plen)); }
            }
            irq_restore(f);
            return;
        }
    };
    let s = tcps()[id].as_mut().unwrap();
    if flags & RST != 0 {
        s.err = true; s.st = St::Closed;
        irq_restore(f);
        return;
    }
    match s.st {
        St::SynSent => {
            if flags & (SYN | ACK) == (SYN | ACK) && ack == s.snd_nxt {
                s.rcv_nxt = seq.wrapping_add(1);
                s.snd_una = ack;
                s.snd_wnd = wnd;
                s.st = St::Established;
                s.retries = 0;
                send_ack(id, false);
            }
        }
        St::SynRcvd => {
            if flags & ACK != 0 && ack == s.snd_nxt {
                s.snd_una = ack; s.snd_wnd = wnd; s.st = St::Established; s.retries = 0;
                if let Some(p) = s.parent {
                    if let Some(Some(l)) = tcps().get_mut(p) { l.accept_q.push_back(id); }
                }
                // fall through to data handling below only for payload-bearing ACKs
                if !payload.is_empty() { /* handled on next retransmit */ }
            }
        }
        St::Established | St::FinWait1 | St::FinWait2 | St::CloseWait | St::LastAck => {
            if flags & ACK != 0 {
                let diff = ack.wrapping_sub(s.snd_una) as i32;
                let outstanding = s.snd_nxt.wrapping_sub(s.snd_una) as i32;
                if diff > 0 && diff <= outstanding {
                    let fin_acked = s.fin_sent && ack == s.snd_nxt;
                    let data_acked = (diff as usize).saturating_sub(if fin_acked { 1 } else { 0 });
                    for _ in 0..data_acked.min(s.unacked.len()) { s.unacked.pop_front(); }
                    s.snd_una = ack;
                    s.retries = 0;
                    if fin_acked {
                        match s.st { St::FinWait1 => s.st = St::FinWait2, St::LastAck => s.st = St::Closed, _ => {} }
                    }
                }
                s.snd_wnd = wnd;
            }
            let can_recv = matches!(s.st, St::Established | St::FinWait1 | St::FinWait2);
            let mut need_ack = false;
            if can_recv && !payload.is_empty() {
                if seq == s.rcv_nxt && s.rx.len() + payload.len() <= RX_CAP {
                    s.rx.extend(payload.iter().copied());
                    s.rcv_nxt = s.rcv_nxt.wrapping_add(payload.len() as u32);
                }
                need_ack = true; // also covers duplicates / out-of-order (dup ACK)
            }
            if flags & FIN != 0 && seq.wrapping_add(payload.len() as u32) == s.rcv_nxt && !s.fin_rcvd {
                s.rcv_nxt = s.rcv_nxt.wrapping_add(1);
                s.fin_rcvd = true;
                need_ack = true;
                s.st = match s.st {
                    St::Established => St::CloseWait,
                    St::FinWait1 | St::FinWait2 => St::Closed,
                    other => other,
                };
            }
            if need_ack { send_ack(id, false); }
        }
        _ => {}
    }
    irq_restore(f);
}

/// Called every tick by the net thread: retransmissions, orphan cleanup.
pub fn tcp_tick() {
    let f = irq_save();
    let now = ticks();
    let n = tcps().len();
    for id in 0..n {
        let (st, refs, due, retries) = match tcps()[id].as_ref() {
            None => continue,
            Some(s) => (s.st, s.refs, now.wrapping_sub(s.last_tx) > RTO_TICKS, s.retries),
        };
        // free fully closed, unreferenced sockets
        let unaccepted = tcps()[id].as_ref().map_or(false, |s| s.parent.is_some());
        if refs == 0 && (st == St::Closed || st == St::Listen) { tcps()[id] = None; continue; }
        if unaccepted && st != St::Closed { /* owned by the listener's queue */ }
        // application is gone but the connection is still open: close it politely
        if refs == 0 && !unaccepted && matches!(st, St::Established | St::CloseWait) { begin_close(id); continue; }
        if refs == 0 && st == St::SynSent { tcps()[id] = None; continue; }
        let s = tcps()[id].as_ref().unwrap();
        let pending = matches!(st, St::SynSent | St::SynRcvd) || !s.unacked.is_empty() || (s.fin_sent && s.snd_una != s.snd_nxt);
        if !pending || !due { continue; }
        if retries >= MAX_RETRIES {
            let s = tcps()[id].as_mut().unwrap();
            s.err = true; s.st = St::Closed;
            continue;
        }
        let (una, nxt, fin) = { let s = tcps()[id].as_mut().unwrap(); s.retries += 1; (s.snd_una, s.snd_nxt, s.fin_sent) };
        match st {
            St::SynSent => send_seg(id, SYN, una, &[], false),
            St::SynRcvd => send_seg(id, SYN | ACK, una, &[], false),
            _ => {
                let data: Vec<u8> = tcps()[id].as_ref().unwrap().unacked.iter().copied().collect();
                let mut off = 0;
                while off < data.len() {
                    let n = (data.len() - off).min(MSS);
                    send_seg(id, ACK | PSH, una.wrapping_add(off as u32), &data[off..off + n], false);
                    off += n;
                }
                if fin && data.len() as u32 + 1 == nxt.wrapping_sub(una) {
                    send_seg(id, FIN | ACK, una.wrapping_add(data.len() as u32), &[], false);
                }
            }
        }
    }
    irq_restore(f);
}
