#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;
use core::sync::atomic::{AtomicU64, Ordering};

// Physical memory access. The kernel never assumes RAM is identity-mapped:
//   - before `directmap_install` the boot identity map (first 1 GiB) is all there is, so phys == virt;
//   - afterwards every byte of RAM is reachable at DIRECT_MAP_BASE + phys (supervisor-only, no-execute).
// All code that touches a *frame* (page tables, user pages, DMA rings/buffers) goes through p2v/pptr.

/// The kernel image is linked here + its physical address (see linker.ld): virtual = KERNEL_VIRT_OFFSET + physical.
pub const KERNEL_VIRT_OFFSET: u64 = 0xFFFF_FFFF_8000_0000;
/// Physical address of a symbol/static inside the kernel image.
pub fn kernel_phys(v: u64) -> u64 { v - KERNEL_VIRT_OFFSET }

pub const DIRECT_MAP_BASE: u64 = 0xFFFF_8000_0000_0000;
pub const DIRECT_MAP_PML4_SLOT: usize = 256;
static DIRECT_BASE: AtomicU64 = AtomicU64::new(0);
pub static DIRECT_MAP_BYTES: AtomicU64 = AtomicU64::new(0);

#[inline(always)]
pub fn p2v(p: u64) -> u64 { p + DIRECT_BASE.load(Ordering::Relaxed) }

/// Pointer to the byte at physical address `p`.
#[inline(always)]
pub fn pptr<T>(p: u64) -> *mut T { p2v(p) as *mut T }

pub fn directmap_active() -> bool { DIRECT_BASE.load(Ordering::Relaxed) != 0 }

/// Map [0, max_phys) at DIRECT_MAP_BASE with 2 MiB pages (RW, NX, supervisor). `tables` supplies zeroable frames that are
/// reachable through the boot identity map (1 PDPT + one PD per GiB).
pub fn directmap_install(max_phys: u64, mut tables: impl FnMut() -> u64) -> bool {
    let gibs = (max_phys + (1 << 30) - 1) >> 30;
    if gibs == 0 || gibs > 256 { return false; }
    let pdpt = tables();
    unsafe {
        core::ptr::write_bytes(pdpt as *mut u8, 0, 4096);
        for g in 0..gibs {
            let pd = tables();
            let pdv = pd as *mut u64;
            for i in 0..512u64 {
                *pdv.add(i as usize) = (g << 30 | i << 21) | 0x83 | (1 << 63); // P | W | PS | NX
            }
            *(pdpt as *mut u64).add(g as usize) = pd | 0x3;
        }
        let pml4 = (read_cr3_raw() & 0x000f_ffff_ffff_f000) as *mut u64;
        *pml4.add(DIRECT_MAP_PML4_SLOT) = pdpt | 0x3;
        core::arch::asm!("mov {t}, cr3", "mov cr3, {t}", t = out(reg) _, options(nostack)); // flush
    }
    DIRECT_MAP_BYTES.store(gibs << 30, Ordering::Relaxed);
    DIRECT_BASE.store(DIRECT_MAP_BASE, Ordering::Relaxed);
    true
}

/// Drop the boot identity map (PML4[0]). After this the kernel is reachable only through its higher-half image and the direct map,
/// and new address spaces (which copy the kernel PML4) contain no low kernel memory at all.
pub fn remove_identity_map() {
    unsafe {
        let pml4 = pptr::<u64>(read_cr3_raw() & 0x000f_ffff_ffff_f000);
        *pml4 = 0;
        core::arch::asm!("mov {t}, cr3", "mov cr3, {t}", t = out(reg) _, options(nostack));
    }
}

fn read_cr3_raw() -> u64 {
    let v: u64;
    unsafe { core::arch::asm!("mov {}, cr3", out(reg) v, options(nomem, nostack)) };
    v
}
