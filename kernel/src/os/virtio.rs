#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

// PCI config scan + legacy (transitional) virtio-blk driver, polled, one request at a time.

fn pci_addr(bus: u32, dev: u32, func: u32, off: u32) -> u32 {
    0x8000_0000 | (bus << 16) | (dev << 11) | (func << 8) | (off & 0xfc)
}
pub fn pci_read32(bus: u32, dev: u32, func: u32, off: u32) -> u32 {
    unsafe { outl(0xCF8, pci_addr(bus, dev, func, off)); inl(0xCFC) }
}
pub fn pci_write32(bus: u32, dev: u32, func: u32, off: u32, v: u32) {
    unsafe { outl(0xCF8, pci_addr(bus, dev, func, off)); outl(0xCFC, v) }
}

pub struct Blk {
    io: u16,
    qsize: u16,
    desc: u64,
    avail: u64,
    used: u64,
    dma: u64,
    last_used: u16,
    pub sectors: u64,
}

pub static mut BLK: Option<Blk> = None;
static mut BLK_BUSY: bool = false;

const ST_ACK: u8 = 1;
const ST_DRIVER: u8 = 2;
const ST_DRIVER_OK: u8 = 4;
const ST_FAILED: u8 = 0x80;

pub fn blk_present() -> bool { unsafe { BLK.is_some() } }
pub fn blk_sectors() -> u64 { unsafe { BLK.as_ref().map_or(0, |b| b.sectors) } }

/// Find and initialise the first virtio-blk PCI device. Returns false if none.
pub fn virtio_blk_init() -> bool {
    unsafe {
        for dev in 0..32u32 {
            let id = pci_read32(0, dev, 0, 0);
            if id & 0xffff != 0x1af4 || (id >> 16) != 0x1001 { continue; }
            // enable I/O space + bus mastering
            let cmd = pci_read32(0, dev, 0, 4);
            pci_write32(0, dev, 0, 4, cmd | 0x5);
            let bar0 = pci_read32(0, dev, 0, 0x10);
            if bar0 & 1 == 0 { return false; } // need an I/O BAR (legacy interface)
            let io = (bar0 & !3) as u16;
            outb(io + 18, 0);                  // reset
            outb(io + 18, ST_ACK);
            outb(io + 18, ST_ACK | ST_DRIVER);
            let _features = inl(io);
            outl(io + 4, 0);                   // accept no optional features
            outw(io + 14, 0);                  // select queue 0
            let q = inw(io + 12);
            if q == 0 || q > 1024 { outb(io + 18, ST_FAILED); return false; }
            let qs = q as u64;
            let avail_off = 16 * qs;
            let used_off = (avail_off + 4 + 2 * qs + 4095) & !4095;
            let total = used_off + 4 + 8 * qs + 2;
            let pages = (total + 4095) / 4096;
            let ring = match alloc_frames_contig(pages) { Some(r) => r, None => return false };
            let dma = match alloc_frames_contig(1) { Some(r) => r, None => return false };
            outl(io + 8, (ring >> 12) as u32); // queue PFN
            outb(io + 18, ST_ACK | ST_DRIVER | ST_DRIVER_OK);
            let cap_lo = inl(io + 20) as u64;
            let cap_hi = inl(io + 24) as u64;
            BLK = Some(Blk {
                io, qsize: q, desc: ring, avail: ring + avail_off, used: ring + used_off, dma,
                last_used: 0, sectors: cap_lo | (cap_hi << 32),
            });
            return true;
        }
        false
    }
}

fn blk_xfer(sector: u64, write: bool, buf: &mut [u8; 512]) -> bool {
    unsafe {
        // single in-flight request
        loop {
            let f = irq_save();
            let free = !BLK_BUSY;
            if free { BLK_BUSY = true; }
            irq_restore(f);
            if free { break; }
            sleep_ticks(1);
        }
        let ok = blk_xfer_locked(sector, write, buf);
        BLK_BUSY = false;
        ok
    }
}

unsafe fn blk_xfer_locked(sector: u64, write: bool, buf: &mut [u8; 512]) -> bool {
    let b = match BLK.as_mut() { Some(b) => b, None => return false };
    if sector >= b.sectors { return false; }
    let dma = b.dma;
    let data = dma + 512;
    let status = dma + 16;
    core::ptr::write_volatile(dma as *mut u32, if write { 1 } else { 0 }); // type
    core::ptr::write_volatile((dma + 4) as *mut u32, 0);
    core::ptr::write_volatile((dma + 8) as *mut u64, sector);
    core::ptr::write_volatile(status as *mut u8, 0xff);
    if write { core::ptr::copy_nonoverlapping(buf.as_ptr(), data as *mut u8, 512); }
    // descriptors: header -> data -> status
    let d = b.desc as *mut u64;
    let desc = |i: usize, addr: u64, len: u32, flags: u16, next: u16| {
        let p = d.add(i * 2);
        core::ptr::write_volatile(p, addr);
        core::ptr::write_volatile(p.add(1) as *mut u32, len);
        core::ptr::write_volatile((p as *mut u8).add(12) as *mut u16, flags);
        core::ptr::write_volatile((p as *mut u8).add(14) as *mut u16, next);
    };
    desc(0, dma, 16, 1, 1);
    desc(1, data, 512, 1 | if write { 0 } else { 2 }, 2);
    desc(2, status, 1, 2, 0);
    // avail ring: [flags u16][idx u16][ring u16 ...]
    let aidx = (b.avail + 2) as *mut u16;
    let slot = core::ptr::read_volatile(aidx) as usize % b.qsize as usize;
    core::ptr::write_volatile((b.avail + 4 + 2 * slot as u64) as *mut u16, 0);
    core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
    core::ptr::write_volatile(aidx, core::ptr::read_volatile(aidx).wrapping_add(1));
    core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
    outw(b.io + 16, 0); // notify queue 0
    // poll the used ring
    let uidx = (b.used + 2) as *const u16;
    let mut spins = 0u32;
    while core::ptr::read_volatile(uidx) == b.last_used {
        spins += 1;
        if spins > 200 { sleep_ticks(1); }
        if spins > 1200 { return false; } // ~10 s
    }
    b.last_used = b.last_used.wrapping_add(1);
    core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
    if core::ptr::read_volatile(status as *const u8) != 0 { return false; }
    if !write { core::ptr::copy_nonoverlapping(data as *const u8, buf.as_mut_ptr(), 512); }
    true
}

pub fn blk_read(sector: u64, buf: &mut [u8; 512]) -> bool { blk_xfer(sector, false, buf) }
pub fn blk_write(sector: u64, buf: &[u8; 512]) -> bool {
    let mut tmp = *buf;
    blk_xfer(sector, true, &mut tmp)
}
