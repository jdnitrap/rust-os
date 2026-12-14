#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

// VirtIO-GPU 2D scan-out mode driver for QEMU
// Device: vendor 0x1af4 (Red Hat), device 0x1050 (VirtIO GPU modern/legacy)
// Supports both MMIO (modern) and I/O BAR (legacy) access

#[derive(Clone, Copy)]
pub enum GpuBackend {
    VirtioGpuMmio,      // Modern MMIO/PCI caps
    VirtioGpuIo,        // Legacy I/O BAR
    BochsFb,            // Fallback: Bochs/STDVGA
    None,               // No GPU available
}

pub struct Gpu {
    backend: GpuBackend,
    io: u16,                    // I/O port base (legacy) or MMIO virt addr (MMIO)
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

/// Get GPU backend type for logging
pub fn gpu_backend() -> &'static str {
    unsafe {
        match &GPU {
            Some(g) => match g.backend {
                GpuBackend::VirtioGpuMmio => "virtio-gpu-mmio",
                GpuBackend::VirtioGpuIo => "virtio-gpu-io",
                GpuBackend::BochsFb => "bochs-fb",
                GpuBackend::None => "none",
            },
            None => "none",
        }
    }
}

/// Initialize GPU: try VirtIO-GPU (MMIO or I/O), fallback to Bochs FB. Returns true if any GPU found.
pub fn virtio_gpu_init() -> bool {
    // Debug: list all PCI devices found
    com1_write_string("[DEBUG] PCI devices found:\n");
    pci_dump();

    // Try modern VirtIO-GPU with MMIO (memory BAR)
    if let Some(d) = pci_find(0x1af4, 0x1050) {
        com1_write_string("[GPU] Found VirtIO-GPU device (MMIO)\n");
        if let Some(gpu) = init_virtio_mmio(d) {
            unsafe { GPU = Some(gpu); }
            return true;
        }
        // Try legacy VirtIO-GPU with I/O BAR if MMIO failed
        if let Some(gpu) = init_virtio_io(d) {
            unsafe { GPU = Some(gpu); }
            return true;
        }
    }

    // Fallback: Try Bochs/STDVGA framebuffer (vendor 0x1234, device 0x1111)
    if let Some(gpu) = init_bochs_fb() {
        unsafe { GPU = Some(gpu); }
        return true;
    }

    false
}

fn init_virtio_mmio(d: PciDev) -> Option<Gpu> {
    unsafe {
        let dev = d.dev as u32;

        com1_write_string("[GPU-DEBUG] init_virtio_mmio: bar0=");
        com1_write_hex(d.bar0 as u64);
        com1_write_string("\n");

        // Check for memory BAR (bit 0 == 0)
        if (d.bar0 & 1) != 0 {
            com1_write_string("[GPU-DEBUG] BAR0 is I/O port, not memory\n");
            return None;  // Not a memory BAR
        }

        if d.bar0 == 0 {
            com1_write_string("[GPU-DEBUG] BAR0 is uninitialized (0x0)\n");
            return None;
        }

        // Enable memory space + bus mastering
        let cmd = pci_read32(0, dev, 0, 4);
        pci_write32(0, dev, 0, 4, cmd | 0x6);  // bits 1 (memory) and 2 (bus master)

        let mmio_addr = d.bar0 & !0xf;  // Mask off low 4 bits (flags)
        let mmio_virt = p2v(mmio_addr as u64);  // Map to kernel virtual address

        com1_write_string("[GPU-DEBUG] mmio_addr=");
        com1_write_hex(mmio_addr as u64);
        com1_write_string(" mmio_virt=");
        com1_write_hex(mmio_virt);
        com1_write_string("\n");

        // Test MMIO access with vendor ID read (should be 0x1af4 for VirtIO)
        let vendor = unsafe { core::ptr::read_volatile((mmio_virt + 8) as *const u32) };
        com1_write_string("[GPU-DEBUG] vendor read=");
        com1_write_hex(vendor as u64);
        com1_write_string("\n");
        if vendor != 0x1af4 {
            com1_write_string("[GPU-DEBUG] vendor mismatch\n");
            return None;
        }

        // Initialize via MMIO
        init_gpu_mmio(dev, mmio_virt as u16)
    }
}

fn init_virtio_io(d: PciDev) -> Option<Gpu> {
    unsafe {
        let dev = d.dev as u32;

        // Check for I/O BAR (bit 0 == 1)
        if (d.bar0 & 1) == 0 {
            return None;  // Not an I/O BAR
        }

        // Enable I/O space + bus mastering
        let cmd = pci_read32(0, dev, 0, 4);
        pci_write32(0, dev, 0, 4, cmd | 0x5);  // bits 0 (I/O) and 2 (bus master)

        let io = (d.bar0 & !3) as u16;
        init_gpu_io(dev, io)
    }
}

fn init_bochs_fb() -> Option<Gpu> {
    // Try to find Bochs/STDVGA device (1234:1111) for fallback framebuffer
    if let Some(_d) = pci_find(0x1234, 0x1111) {
        unsafe {
            // Read actual VBE register values from Bochs/STDVGA
            let vbe_id = vbe_read(0);        // VBE_DISPI_INDEX_ID - should be 0xB0C0+ for Bochs
            let width = vbe_read(1);         // VBE_DISPI_INDEX_XRES
            let height = vbe_read(2);        // VBE_DISPI_INDEX_YRES
            let bpp = vbe_read(3);           // VBE_DISPI_INDEX_BPP
            let enable = vbe_read(4);        // VBE_DISPI_INDEX_ENABLE
            let bank = vbe_read(5);          // VBE_DISPI_INDEX_BANK (deprecated)

            com1_write_string("[GPU] Bochs VBE: id=");
            com1_write_hex(vbe_id as u64);
            com1_write_string(" xres=");
            com1_write_hex(width as u64);
            com1_write_string(" yres=");
            com1_write_hex(height as u64);
            com1_write_string(" bpp=");
            com1_write_hex(bpp as u64);
            com1_write_string(" enable=");
            com1_write_hex(enable as u64);
            com1_write_string(" bank=");
            com1_write_hex(bank as u64);
            com1_write_string("\n");

            // Use defaults if registers are uninitialized
            // QEMU Bochs defaults: 1024x768 32-bit (BGRX8888)
            let (w, h, bpp_final) = if width == 0 || height == 0 {
                (1024u32, 768u32, 32u32)
            } else {
                (width as u32, height as u32, if bpp == 0 { 32 } else { bpp as u32 })
            };

            // Configure VBE mode (write mode, not just read)
            vbe_write(1, w as u16);         // Set width
            vbe_write(2, h as u16);         // Set height
            vbe_write(3, bpp_final as u16); // Set bits per pixel
            vbe_write(4, 1);                // Enable the display

            com1_write_string("[GPU] Bochs VBE: configured ");
            com1_write_hex(w as u64);
            com1_write_string("x");
            com1_write_hex(h as u64);
            com1_write_string(" ");
            com1_write_hex(bpp_final as u64);
            com1_write_string("bpp enabled\n");

            // Calculate stride: Bochs always uses linear stride (width * bytes_per_pixel)
            let bytes_per_pixel = (bpp_final + 7) / 8;
            let stride = w * bytes_per_pixel;

            // Use real QEMU Bochs framebuffer location (0xfd000000, device memory)
            let fb_phys = 0xfd000000u64;

            com1_write_string("[GPU] Bochs FB: ");
            com1_write_hex(w as u64);
            com1_write_string("x");
            com1_write_hex(h as u64);
            com1_write_string(" ");
            com1_write_hex(bpp_final as u64);
            com1_write_string("bpp stride=");
            com1_write_hex(stride as u64);
            com1_write_string(" fb=");
            com1_write_hex(fb_phys);
            com1_write_string("\n");

            return Some(Gpu {
                backend: GpuBackend::BochsFb,
                io: 0,
                qsize: 0,
                desc: 0,
                avail: 0,
                used: 0,
                last_used: 0,
                width: w,
                height: h,
                stride,
                fb_phys,
            });
        }
    }
    None
}

/// Read Bochs VBE register at given index
/// VBE registers are accessed via I/O ports 0x1ce (index) and 0x1cf (data)
unsafe fn vbe_read(index: u16) -> u16 {
    outw(0x1ce, index);
    inw(0x1cf)
}

unsafe fn vbe_write(index: u16, value: u16) {
    outw(0x1ce, index);
    outw(0x1cf, value);
}

fn init_gpu_mmio(dev: u32, mmio_virt: u16) -> Option<Gpu> {
    unsafe {
        let mmio = mmio_virt as u64;

        // Reset device
        core::ptr::write_volatile((mmio + 18) as *mut u8, 0);
        core::ptr::write_volatile((mmio + 18) as *mut u8, ST_ACK);
        core::ptr::write_volatile((mmio + 18) as *mut u8, ST_ACK | ST_DRIVER);

        // Read features and accept none for now
        let _features = core::ptr::read_volatile((mmio) as *const u32);
        core::ptr::write_volatile((mmio + 4) as *mut u32, 0);
        core::ptr::write_volatile((mmio + 18) as *mut u8, ST_ACK | ST_DRIVER | ST_FEATURES_OK);

        // Initialize queue 0
        core::ptr::write_volatile((mmio + 14) as *mut u16, 0);
        let q = core::ptr::read_volatile((mmio + 12) as *const u16);
        if q == 0 || q > 1024 {
            core::ptr::write_volatile((mmio + 18) as *mut u8, ST_FAILED);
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

        let fb_pages = 768;  // 3MB framebuffer
        let fb_phys = match alloc_frames_contig(fb_pages) {
            Some(f) => f,
            None => return None,
        };

        // Set queue PFN via MMIO
        core::ptr::write_volatile((mmio + 8) as *mut u32, (ring >> 12) as u32);

        // Device ready
        core::ptr::write_volatile((mmio + 18) as *mut u8, ST_ACK | ST_DRIVER | ST_FEATURES_OK | ST_DRIVER_OK);

        Some(Gpu {
            backend: GpuBackend::VirtioGpuMmio,
            io: mmio_virt,
            qsize: q,
            desc: ring,
            avail: ring + avail_off,
            used: ring + used_off,
            last_used: 0,
            width: 1024,
            height: 768,
            stride: 1024 * 4,
            fb_phys,
        })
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
            backend: GpuBackend::VirtioGpuIo,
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
