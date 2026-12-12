#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

// virtio-net (legacy PCI transport), polled. Frames are raw Ethernet; the stack lives in net.rs.

const ST_ACK: u8 = 1;
const ST_DRIVER: u8 = 2;
const ST_DRIVER_OK: u8 = 4;
const F_MAC: u32 = 1 << 5;
const HDR: usize = 10; // virtio_net_hdr (no mergeable buffers)
const RX_BUFS: usize = 16;
const BUF_SZ: usize = 2048;

pub struct VQueue { qsize: u16, desc: u64, avail: u64, used: u64, last_used: u16 }

impl VQueue {
    fn setup(io: u16, qidx: u16) -> Option<VQueue> {
        unsafe {
            outw(io + 14, qidx);
            let q = inw(io + 12);
            if q == 0 || q > 1024 { return None; }
            let qs = q as u64;
            let avail_off = 16 * qs;
            let used_off = (avail_off + 4 + 2 * qs + 4095) & !4095;
            let pages = (used_off + 4 + 8 * qs + 2 + 4095) / 4096;
            let ring = alloc_frames_contig(pages)?;
            outl(io + 8, (ring >> 12) as u32);
            Some(VQueue { qsize: q, desc: ring, avail: ring + avail_off, used: ring + used_off, last_used: 0 })
        }
    }
    unsafe fn set_desc(&self, i: usize, addr: u64, len: u32, flags: u16) {
        let p = pptr::<u64>(self.desc + 16 * i as u64);
        core::ptr::write_volatile(p, addr);
        core::ptr::write_volatile(p.add(1) as *mut u32, len);
        core::ptr::write_volatile((p as *mut u8).add(12) as *mut u16, flags);
        core::ptr::write_volatile((p as *mut u8).add(14) as *mut u16, 0);
    }
    unsafe fn push_avail(&self, head: u16) {
        let idx = pptr::<u16>(self.avail + 2);
        let slot = core::ptr::read_volatile(idx) as usize % self.qsize as usize;
        core::ptr::write_volatile(pptr::<u16>(self.avail + 4 + 2 * slot as u64), head);
        core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
        core::ptr::write_volatile(idx, core::ptr::read_volatile(idx).wrapping_add(1));
        core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
    }
    unsafe fn pop_used(&mut self) -> Option<(u32, u32)> {
        let uidx = core::ptr::read_volatile(pptr::<u16>(self.used + 2) as *const u16);
        if uidx == self.last_used { return None; }
        core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
        let slot = self.last_used as usize % self.qsize as usize;
        let e = pptr::<u32>(self.used + 4 + 8 * slot as u64) as *const u32;
        let r = (core::ptr::read_volatile(e), core::ptr::read_volatile(e.add(1)));
        self.last_used = self.last_used.wrapping_add(1);
        Some(r)
    }
}

pub struct Nic {
    io: u16,
    pub mac: [u8; 6],
    rx: VQueue,
    tx: VQueue,
    rx_bufs: u64,
    tx_buf: u64,
    pub rx_frames: u64,
    pub tx_frames: u64,
}

pub static mut NIC: Option<Nic> = None;

pub fn nic_present() -> bool { unsafe { NIC.is_some() } }
pub fn nic_mac() -> [u8; 6] { unsafe { NIC.as_ref().map_or([0; 6], |n| n.mac) } }

pub fn virtio_net_init() -> bool {
    let d = match pci_find(0x1af4, 0x1000) { Some(d) => d, None => return false };
    unsafe {
        let cmd = pci_read32(0, d.dev as u32, 0, 4);
        pci_write32(0, d.dev as u32, 0, 4, cmd | 0x5);
        if d.bar0 & 1 == 0 { return false; }
        let io = (d.bar0 & !3) as u16;
        outb(io + 18, 0);
        outb(io + 18, ST_ACK);
        outb(io + 18, ST_ACK | ST_DRIVER);
        let host = inl(io);
        outl(io + 4, host & F_MAC);
        let rx = match VQueue::setup(io, 0) { Some(q) => q, None => return false };
        let tx = match VQueue::setup(io, 1) { Some(q) => q, None => return false };
        let rx_bufs = match alloc_frames_contig((RX_BUFS * BUF_SZ / 4096) as u64) { Some(b) => b, None => return false };
        let tx_buf = match alloc_frames_contig(1) { Some(b) => b, None => return false };
        let mut mac = [0u8; 6];
        for i in 0..6 { mac[i] = inb(io + 20 + i as u16); }
        for i in 0..RX_BUFS {
            rx.set_desc(i, rx_bufs + (i * BUF_SZ) as u64, BUF_SZ as u32, 2); // device-writable
            rx.push_avail(i as u16);
        }
        outb(io + 18, ST_ACK | ST_DRIVER | ST_DRIVER_OK);
        outw(io + 16, 0); // notify: RX buffers available
        NIC = Some(Nic { io, mac, rx, tx, rx_bufs, tx_buf, rx_frames: 0, tx_frames: 0 });
    }
    true
}

/// Transmit one Ethernet frame (synchronous).
pub fn nic_send(frame: &[u8]) -> bool {
    if frame.len() > BUF_SZ - HDR || frame.len() < 14 { return false; }
    let f = irq_save();
    let ok = unsafe {
        match NIC.as_mut() {
            None => false,
            Some(n) => {
                let buf = pptr::<u8>(n.tx_buf);
                core::ptr::write_bytes(buf, 0, HDR);
                core::ptr::copy_nonoverlapping(frame.as_ptr(), buf.add(HDR), frame.len());
                n.tx.set_desc(0, n.tx_buf, (HDR + frame.len()) as u32, 0);
                n.tx.push_avail(0);
                outw(n.io + 16, 1);
                let mut spins = 0u32;
                loop {
                    if n.tx.pop_used().is_some() { break; }
                    spins += 1;
                    if spins > 2_000_000 { break; }
                }
                n.tx_frames += 1;
                spins <= 2_000_000
            }
        }
    };
    irq_restore(f);
    ok
}

/// Deliver every pending received frame to `f`, then recycle the buffers.
pub fn nic_poll(mut f: impl FnMut(&[u8])) {
    loop {
        let item = {
            let g = irq_save();
            let r = unsafe {
                match NIC.as_mut() {
                    None => None,
                    Some(n) => n.rx.pop_used().map(|(id, len)| (id as usize, len as usize)),
                }
            };
            irq_restore(g);
            r
        };
        let (id, len) = match item { Some(x) => x, None => break };
        unsafe {
            let n = NIC.as_mut().unwrap();
            if len > HDR && id < RX_BUFS {
                let base = n.rx_bufs + (id * BUF_SZ) as u64;
                let data = core::slice::from_raw_parts(pptr::<u8>(base + HDR as u64) as *const u8, len - HDR);
                n.rx_frames += 1;
                f(data);
            }
            let g = irq_save();
            n.rx.push_avail(id as u16);
            outw(n.io + 16, 0);
            irq_restore(g);
        }
    }
}
