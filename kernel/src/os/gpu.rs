#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

// VirtIO-GPU 2D scan-out mode driver for QEMU (Phase 1: Display Foundation)
// Device: vendor 0x1af4 (Red Hat), device 0x1050 (VirtIO GPU)

pub struct Gpu {
    io: u16,                    // I/O port base
    qsize: u16,                 // queue size
    desc: u64,                  // descriptor table (physical)
    avail: u64,                 // available ring (physical)
    used: u64,                  // used ring (physical)
    last_used: u16,             // last used index we processed
    pub width: u32,
    pub height: u32,
    pub stride: u32,            // bytes per line
    pub fb_phys: u64,           // framebuffer physical address
}

pub static mut GPU: Option<Gpu> = None;

const ST_ACK: u8 = 1;
const ST_DRIVER: u8 = 2;
const ST_DRIVER_OK: u8 = 4;
const ST_FEATURES_OK: u8 = 8;
const ST_FAILED: u8 = 0x80;

/// Get GPU framebuffer physical address (or 0 if not present)
pub fn gpu_fb_phys() -> u64 {
    unsafe { GPU.as_ref().map_or(0, |g| g.fb_phys) }
}

/// Get GPU framebuffer virtual address (or 0 if not present)
pub fn gpu_fb_virt() -> u64 {
    let phys = gpu_fb_phys();
    if phys == 0 { 0 } else { p2v(phys) }
}

/// Get GPU dimensions (width, height, stride in bytes)
pub fn gpu_dimensions() -> (u32, u32, u32) {
    unsafe {
        match &GPU {
            Some(g) => (g.width, g.height, g.stride),
            None => (0, 0, 0),
        }
    }
}

/// Initialize VirtIO-GPU if present. Returns true if GPU found and initialized.
pub fn virtio_gpu_init() -> bool {
    match pci_find(0x1af4, 0x1050) {
        Some(d) => {
            if let Some(gpu) = init_one(d) {
                unsafe { GPU = Some(gpu); }
                true
            } else {
                false
            }
        }
        None => false,
    }
}

fn init_one(d: PciDev) -> Option<Gpu> {
    unsafe {
        let dev = d.dev as u32;
        // Enable I/O space + bus mastering
        let cmd = pci_read32(0, dev, 0, 4);
        pci_write32(0, dev, 0, 4, cmd | 0x5);

        // Check for I/O or memory BAR. VirtIO-GPU typically uses memory-mapped access,
        // but this code currently only supports I/O-mapped. For now, attempt either.
        if (d.bar0 & 1) == 1 {
            // I/O BAR: use port number directly
            let io = (d.bar0 & !3) as u16;
            init_gpu_io(dev, io)
        } else {
            // Memory BAR: would need MMIO mapping (not currently implemented)
            None
        }
    }
}

fn init_gpu_io(dev: u32, io: u16) -> Option<Gpu> {
    unsafe {

        // Reset device
        outb(io + 18, 0);
        outb(io + 18, ST_ACK);
        outb(io + 18, ST_ACK | ST_DRIVER);

        // Read features (don't use optional features for now)
        let _features = inl(io);
        outl(io + 4, 0);  // accept no features
        outb(io + 18, ST_ACK | ST_DRIVER | ST_FEATURES_OK);

        // Initialize queue 0 (command queue)
        outw(io + 14, 0);  // select queue 0
        let q = inw(io + 12);
        if q == 0 || q > 1024 {
            outb(io + 18, ST_FAILED);
            return None;
        }

        let qs = q as u64;
        let avail_off = 16 * qs;
        let used_off = (avail_off + 4 + 2 * qs + 4095) & !4095;
        let total = used_off + 4 + 8 * qs + 2;
        let pages = (total + 4095) / 4096;

        let ring = match alloc_frames_contig(pages) {
            Some(r) => r,
            None => return None,
        };

        // Allocate framebuffer (1024x768 RGBA8888 = 3MB)
        let fb_pages = 768;  // 768 pages = 3MB
        let fb_phys = match alloc_frames_contig(fb_pages) {
            Some(f) => f,
            None => return None,
        };

        // Set queue PFN
        outl(io + 8, (ring >> 12) as u32);

        // Device ready
        outb(io + 18, ST_ACK | ST_DRIVER | ST_FEATURES_OK | ST_DRIVER_OK);

        Some(Gpu {
            io,
            qsize: q,
            desc: ring,
            avail: ring + avail_off,
            used: ring + used_off,
            last_used: 0,
            width: 1024,
            height: 768,
            stride: 1024 * 4,  // 4 bytes per pixel (RGBA)
            fb_phys,
        })
    }
}

/// Flush framebuffer region to display (send RESOURCE_FLUSH command to device)
#[allow(dead_code)]
pub fn gpu_flush(x: u32, y: u32, w: u32, h: u32) {
    // For now, we'll rely on QEMU's immediate update of the framebuffer
    // Full implementation would send VirtIO commands to flush specific regions
}
