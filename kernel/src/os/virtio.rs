#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

// Legacy (transitional) virtio-blk driver, polled, one request at a time. Devices come from the shared table in pci.rs.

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

/// Up to MAX_BLK virtio disks in PCI order. Disk 0 is the system disk (persistent snapshot store); the others are data disks (mounted by fat.rs).
pub const MAX_BLK: usize = 4;
pub static mut BLKS: [Option<Blk>; MAX_BLK] = [const { None }; MAX_BLK];
static BLK_BUSY: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

const ST_ACK: u8 = 1;
const ST_DRIVER: u8 = 2;
const ST_DRIVER_OK: u8 = 4;
const ST_FAILED: u8 = 0x80;

/// Is the system disk (device 0) present?
pub fn blk_present() -> bool { blk_present_dev(0) }
pub fn blk_sectors() -> u64 { blk_sectors_dev(0) }
pub fn blk_present_dev(d: usize) -> bool { d < MAX_BLK && unsafe { BLKS[d].is_some() } }
pub fn blk_sectors_dev(d: usize) -> u64 { if d < MAX_BLK { unsafe { BLKS[d].as_ref().map_or(0, |b| b.sectors) } } else { 0 } }
pub fn blk_count() -> usize { (0..MAX_BLK).filter(|&d| blk_present_dev(d)).count() }

/// Initialise every virtio-blk PCI device found by the shared PCI scan. Returns false if there is none.
pub fn virtio_blk_init() -> bool {
    let mut n = 0;
    for d in pci_find_all(0x1af4, 0x1001) {
        if n >= MAX_BLK { break; }
        if let Some(b) = init_one(d) { unsafe { BLKS[n] = Some(b); } n += 1; }
    }
    n > 0
}

fn init_one(d: PciDev) -> Option<Blk> {
    unsafe {
        let dev = d.dev as u32;
        // enable I/O space + bus mastering
        let cmd = pci_read32(0, dev, 0, 4);
        pci_write32(0, dev, 0, 4, cmd | 0x5);
        if d.bar0 & 1 == 0 { return None; } // need an I/O BAR (legacy interface)
        let io = (d.bar0 & !3) as u16;
        outb(io + 18, 0);                  // reset
        outb(io + 18, ST_ACK);
        outb(io + 18, ST_ACK | ST_DRIVER);
        let _features = inl(io);
        outl(io + 4, 0);                   // accept no optional features
        outw(io + 14, 0);                  // select queue 0
        let q = inw(io + 12);
        if q == 0 || q > 1024 { outb(io + 18, ST_FAILED); return None; }
        let qs = q as u64;
        let avail_off = 16 * qs;
        let used_off = (avail_off + 4 + 2 * qs + 4095) & !4095;
        let total = used_off + 4 + 8 * qs + 2;
        let pages = (total + 4095) / 4096;
        let ring = match alloc_frames_contig(pages) { Some(r) => r, None => return None };
        let dma = match alloc_frames_contig(1) { Some(r) => r, None => return None };
        outl(io + 8, (ring >> 12) as u32); // queue PFN
        outb(io + 18, ST_ACK | ST_DRIVER | ST_DRIVER_OK);
        let cap_lo = inl(io + 20) as u64;
        let cap_hi = inl(io + 24) as u64;
        Some(Blk {
            io, qsize: q, desc: ring, avail: ring + avail_off, used: ring + used_off, dma,
            last_used: 0, sectors: cap_lo | (cap_hi << 32),
        })
    }
}

fn blk_xfer(dev: usize, sector: u64, write: bool, buf: &mut [u8; 512]) -> bool {
    unsafe {
        // single in-flight request
        loop {
            let f = irq_save();
            let free = !BLK_BUSY.load(core::sync::atomic::Ordering::Relaxed);
            if free { BLK_BUSY.store(true, core::sync::atomic::Ordering::Relaxed); }
            irq_restore(f);
            if free { break; }
            sleep_ticks(1);
        }
        let ok = blk_xfer_locked(dev, sector, write, buf);
        BLK_BUSY.store(false, core::sync::atomic::Ordering::Relaxed);
        ok
    }
}

unsafe fn blk_xfer_locked(dev: usize, sector: u64, write: bool, buf: &mut [u8; 512]) -> bool {
    if dev >= MAX_BLK { return false; }
    let b = match BLKS[dev].as_mut() { Some(b) => b, None => return false };
    if sector >= b.sectors { return false; }
    let dma = b.dma;
    let data = dma + 512;
    let status = dma + 16;
    core::ptr::write_volatile(pptr::<u32>(dma), if write { 1 } else { 0 }); // type
    core::ptr::write_volatile(pptr::<u32>(dma + 4), 0);
    core::ptr::write_volatile(pptr::<u64>(dma + 8), sector);
    core::ptr::write_volatile(pptr::<u8>(status), 0xff);
    if write { core::ptr::copy_nonoverlapping(buf.as_ptr(), pptr::<u8>(data), 512); }
    // descriptors: header -> data -> status
    let d = pptr::<u64>(b.desc);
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
    let aidx = pptr::<u16>(b.avail + 2);
    let slot = core::ptr::read_volatile(aidx) as usize % b.qsize as usize;
    core::ptr::write_volatile(pptr::<u16>(b.avail + 4 + 2 * slot as u64), 0);
    core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
    core::ptr::write_volatile(aidx, core::ptr::read_volatile(aidx).wrapping_add(1));
    core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
    outw(b.io + 16, 0); // notify queue 0
    // poll the used ring
    let uidx = pptr::<u16>(b.used + 2) as *const u16;
    let mut spins = 0u32;
    while core::ptr::read_volatile(uidx) == b.last_used {
        spins += 1;
        // callers may hold IRQs off (FAT write-back runs inside critical sections): only sleep when a timer tick can wake us
        if spins > 200 && irqs_enabled() { sleep_ticks(1); }
        if spins > if irqs_enabled() { 1200 } else { 40_000_000 } { return false; } // ~10 s
    }
    b.last_used = b.last_used.wrapping_add(1);
    core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
    if core::ptr::read_volatile(pptr::<u8>(status) as *const u8) != 0 { return false; }
    if !write { core::ptr::copy_nonoverlapping(pptr::<u8>(data) as *const u8, buf.as_mut_ptr(), 512); }
    true
}

pub fn blk_read(sector: u64, buf: &mut [u8; 512]) -> bool { blk_xfer(0, sector, false, buf) }
pub fn blk_write(sector: u64, buf: &[u8; 512]) -> bool {
    let mut tmp = *buf;
    blk_xfer(0, sector, true, &mut tmp)
}
/// Write a sector of data disk `dev`.
pub fn blk_write_dev(dev: usize, sector: u64, buf: &[u8; 512]) -> bool {
    let mut tmp = *buf;
    blk_xfer(dev, sector, true, &mut tmp)
}
/// Read a sector of data disk `dev` (0 = the system disk).
pub fn blk_read_dev(dev: usize, sector: u64, buf: &mut [u8; 512]) -> bool { blk_xfer(dev, sector, false, buf) }
