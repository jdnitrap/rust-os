#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;
use alloc::vec::Vec;

// Tiny device model, part 1: PCI bus 0 enumeration into a table that drivers query (`pci_find`); config-space access lives here.
// Drivers: virtio-blk (virtio.rs), virtio-net (netdev.rs) — both probe via `pci_find`; no driver scans the bus itself any more. `lspci` in the kernel shell lists everything found.

fn pci_addr(bus: u32, dev: u32, func: u32, off: u32) -> u32 {
    0x8000_0000 | (bus << 16) | (dev << 11) | (func << 8) | (off & 0xfc)
}
pub fn pci_read32(bus: u32, dev: u32, func: u32, off: u32) -> u32 {
    unsafe { outl(0xCF8, pci_addr(bus, dev, func, off)); inl(0xCFC) }
}
pub fn pci_write32(bus: u32, dev: u32, func: u32, off: u32, v: u32) {
    unsafe { outl(0xCF8, pci_addr(bus, dev, func, off)); outl(0xCFC, v) }
}

#[derive(Clone, Copy)]
pub struct PciDev {
    pub bus: u8, pub dev: u8, pub func: u8,
    pub vendor: u16, pub device: u16,
    pub class: u8, pub subclass: u8,
    pub bar0: u32, pub irq: u8,
}

pub static mut PCI_DEVS: Vec<PciDev> = Vec::new();

pub fn pci_scan() {
    let devs = unsafe { &mut *core::ptr::addr_of_mut!(PCI_DEVS) };
    devs.clear();
    for dev in 0..32u32 {
        for func in 0..8u32 {
            let id = pci_read32(0, dev, func, 0);
            if id & 0xffff == 0xffff { if func == 0 { break; } else { continue; } }
            let cls = pci_read32(0, dev, func, 8);
            let hdr = (pci_read32(0, dev, func, 0x0c) >> 16) as u8;
            devs.push(PciDev {
                bus: 0, dev: dev as u8, func: func as u8,
                vendor: (id & 0xffff) as u16, device: (id >> 16) as u16,
                class: (cls >> 24) as u8, subclass: (cls >> 16) as u8,
                bar0: pci_read32(0, dev, func, 0x10),
                irq: (pci_read32(0, dev, func, 0x3c) & 0xff) as u8,
            });
            if func == 0 && hdr & 0x80 == 0 { break; } // single-function device
        }
    }
}

pub fn pci_find(vendor: u16, device: u16) -> Option<PciDev> {
    unsafe { (&*core::ptr::addr_of!(PCI_DEVS)).iter().find(|d| d.vendor == vendor && d.device == device).copied() }
}

pub fn pci_find_all(vendor: u16, device: u16) -> Vec<PciDev> {
    unsafe { (&*core::ptr::addr_of!(PCI_DEVS)).iter().filter(|d| d.vendor == vendor && d.device == device).copied().collect() }
}

pub fn pci_class_name(class: u8, sub: u8) -> &'static str {
    match (class, sub) {
        (0x01, 0x01) => "IDE controller", (0x01, 0x06) => "SATA controller", (0x01, _) => "storage controller",
        (0x02, 0x00) => "ethernet controller", (0x02, _) => "network controller",
        (0x03, 0x00) => "VGA controller", (0x03, _) => "display controller",
        (0x06, 0x00) => "host bridge", (0x06, 0x01) => "ISA bridge", (0x06, _) => "bridge",
        (0x0c, 0x03) => "USB controller", (0x00, _) => "unclassified",
        _ => "other",
    }
}

pub fn pci_dump() {
    for d in unsafe { (&*core::ptr::addr_of!(PCI_DEVS)).iter() } {
        kprintln!("{:02x}:{:02x}.{} {:04x}:{:04x} {} bar0={:#x} irq={}", d.bus, d.dev, d.func, d.vendor, d.device,
            pci_class_name(d.class, d.subclass), d.bar0, d.irq);
    }
}
