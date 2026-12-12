#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

// 4-level paging manager on top of the boot identity map (first 1 GiB, 2 MiB pages).
// 2 MiB mappings are split into 4 KiB page tables on demand.

const P_PRESENT: u64 = 1;
const P_WRITE: u64 = 2;
const P_HUGE: u64 = 0x80;
const ADDR_MASK: u64 = 0x000f_ffff_ffff_f000;

pub fn read_cr2() -> u64 {
    let v: u64;
    unsafe { core::arch::asm!("mov {}, cr2", out(reg) v, options(nomem, nostack)) };
    v
}

fn read_cr3() -> u64 {
    let v: u64;
    unsafe { core::arch::asm!("mov {}, cr3", out(reg) v, options(nomem, nostack)) };
    v & ADDR_MASK
}

fn invlpg(v: u64) {
    unsafe { core::arch::asm!("invlpg [{}]", in(reg) v, options(nostack)) };
}

/// Pointer to the PTE for `vaddr`, splitting a 2 MiB mapping if needed.
unsafe fn pte_for(vaddr: u64) -> Option<*mut u64> {
    let pml4 = read_cr3() as *mut u64;
    let e4 = *pml4.add(((vaddr >> 39) & 511) as usize);
    if e4 & P_PRESENT == 0 { return None; }
    let pdpt = (e4 & ADDR_MASK) as *mut u64;
    let e3 = *pdpt.add(((vaddr >> 30) & 511) as usize);
    if e3 & P_PRESENT == 0 || e3 & P_HUGE != 0 { return None; }
    let pd = (e3 & ADDR_MASK) as *mut u64;
    let pde = pd.add(((vaddr >> 21) & 511) as usize);
    if *pde & P_PRESENT == 0 { return None; }
    if *pde & P_HUGE != 0 {
        let base = *pde & 0x000f_ffff_ffe0_0000;
        let flags = *pde & 0xfff & !P_HUGE;
        let pt = alloc_frame()? as *mut u64;
        for i in 0..512u64 {
            *pt.add(i as usize) = (base + i * 4096) | flags;
        }
        *pde = (pt as u64) | P_PRESENT | P_WRITE;
        invlpg(vaddr);
    }
    let pt = (*pde & ADDR_MASK) as *mut u64;
    Some(pt.add(((vaddr >> 12) & 511) as usize))
}

/// Mark the 4 KiB page containing `vaddr` present/not present. Returns false if unmapped table.
pub fn set_present(vaddr: u64, present: bool) -> bool {
    unsafe {
        let f = irq_save();
        let r = match pte_for(vaddr) {
            Some(p) => {
                if present { *p |= P_PRESENT } else { *p &= !P_PRESENT }
                invlpg(vaddr);
                true
            }
            None => false,
        };
        irq_restore(f);
        r
    }
}

pub fn is_present(vaddr: u64) -> bool {
    unsafe {
        let f = irq_save();
        let r = match pte_for(vaddr) { Some(p) => *p & P_PRESENT != 0, None => false };
        irq_restore(f);
        r
    }
}

const P_USER: u64 = 4;
pub const F_USER_RW: u64 = P_PRESENT | P_WRITE | P_USER;
pub const F_USER_RO: u64 = P_PRESENT | P_USER;
pub const F_NX: u64 = 1 << 63; // no-execute (EFER.NXE is enabled in the boot stub)

unsafe fn next_table(tbl: *mut u64, idx: usize, user: u64) -> Option<*mut u64> {
    let e = tbl.add(idx);
    if *e & P_PRESENT == 0 {
        let f = alloc_frame()?;
        core::ptr::write_bytes(f as *mut u8, 0, 4096);
        *e = f | P_PRESENT | P_WRITE | user;
    } else {
        if *e & P_HUGE != 0 { return None; }
        *e |= user;
    }
    Some((*e & ADDR_MASK) as *mut u64)
}

/// Map one 4 KiB page vaddr -> paddr with `flags` (P_* bits). Creates tables as needed.
pub fn map_page(vaddr: u64, paddr: u64, flags: u64) -> bool {
    unsafe {
        let f = irq_save();
        let user = flags & P_USER;
        let ok = (|| {
            let t4 = read_cr3() as *mut u64;
            let t3 = next_table(t4, ((vaddr >> 39) & 511) as usize, user)?;
            let t2 = next_table(t3, ((vaddr >> 30) & 511) as usize, user)?;
            let t1 = next_table(t2, ((vaddr >> 21) & 511) as usize, user)?;
            *t1.add(((vaddr >> 12) & 511) as usize) = (paddr & ADDR_MASK) | flags | P_PRESENT;
            invlpg(vaddr);
            Some(())
        })().is_some();
        irq_restore(f);
        ok
    }
}

/// Unmap a 4 KiB page; returns the physical address it mapped, if any.
pub fn unmap_page(vaddr: u64) -> Option<u64> {
    unsafe {
        let f = irq_save();
        let r = match pte_for(vaddr) {
            Some(p) if *p & P_PRESENT != 0 => {
                let pa = *p & ADDR_MASK;
                *p = 0;
                invlpg(vaddr);
                Some(pa)
            }
            _ => None,
        };
        irq_restore(f);
        r
    }
}

/// True if `vaddr` is mapped and accessible from ring 3 at every level.
pub fn is_user(vaddr: u64) -> bool {
    unsafe {
        let t4 = read_cr3() as *mut u64;
        let e4 = *t4.add(((vaddr >> 39) & 511) as usize);
        if e4 & (P_PRESENT | P_USER) != (P_PRESENT | P_USER) { return false; }
        let e3 = *((e4 & ADDR_MASK) as *mut u64).add(((vaddr >> 30) & 511) as usize);
        if e3 & (P_PRESENT | P_USER) != (P_PRESENT | P_USER) || e3 & P_HUGE != 0 { return false; }
        let e2 = *((e3 & ADDR_MASK) as *mut u64).add(((vaddr >> 21) & 511) as usize);
        if e2 & (P_PRESENT | P_USER) != (P_PRESENT | P_USER) || e2 & P_HUGE != 0 { return false; }
        let e1 = *((e2 & ADDR_MASK) as *mut u64).add(((vaddr >> 12) & 511) as usize);
        e1 & (P_PRESENT | P_USER) == (P_PRESENT | P_USER)
    }
}

pub static KERNEL_CR3: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

pub fn current_root() -> u64 { read_cr3() }
pub fn write_cr3(v: u64) { unsafe { core::arch::asm!("mov cr3, {}", in(reg) v, options(nostack)) }; }

/// New root table sharing the kernel's identity map (PDPT[0] entries), with a private PDPT
/// whose slots 1..511 (virtual 0x4000_0000 and up) are empty and belong to the process.
pub fn new_address_space() -> Option<u64> {
    unsafe {
        let kpml4 = KERNEL_CR3.load(core::sync::atomic::Ordering::Relaxed) as *mut u64;
        let kpdpt = (*kpml4 & ADDR_MASK) as *mut u64;
        let root = alloc_frame()?;
        let pdpt = match alloc_frame() { Some(f) => f, None => { free_frame(root); return None; } };
        core::ptr::copy_nonoverlapping(kpml4, root as *mut u64, 512);
        core::ptr::write_bytes(pdpt as *mut u8, 0, 4096);
        *(pdpt as *mut u64) = *kpdpt; // slot 0: shared 1 GiB identity mapping
        *(root as *mut u64) = pdpt | P_PRESENT | P_WRITE | P_USER;
        Some(root)
    }
}

/// Free page tables of a process space (not its data frames; the caller frees those).
pub fn free_address_space(root: u64) {
    unsafe {
        let pml4 = root as *mut u64;
        let pdpt = (*pml4 & ADDR_MASK) as *mut u64;
        for i in 1..512 {
            let e3 = *pdpt.add(i);
            if e3 & P_PRESENT == 0 { continue; }
            let pd = (e3 & ADDR_MASK) as *mut u64;
            for j in 0..512 {
                let e2 = *pd.add(j);
                if e2 & P_PRESENT != 0 && e2 & P_HUGE == 0 { free_frame(e2 & ADDR_MASK); }
            }
            free_frame(pd as u64);
        }
        free_frame(pdpt as u64);
        free_frame(root);
    }
}

/// Map in an arbitrary root (which must be a process space; slot 0 PDPT entry is kernel-shared).
pub fn map_page_in(root: u64, vaddr: u64, paddr: u64, flags: u64) -> bool {
    unsafe {
        let f = irq_save();
        let user = flags & P_USER;
        let ok = (|| {
            let t3 = next_table(root as *mut u64, ((vaddr >> 39) & 511) as usize, user)?;
            let t2 = next_table(t3, ((vaddr >> 30) & 511) as usize, user)?;
            let t1 = next_table(t2, ((vaddr >> 21) & 511) as usize, user)?;
            *t1.add(((vaddr >> 12) & 511) as usize) = (paddr & ADDR_MASK) | flags | P_PRESENT;
            Some(())
        })().is_some();
        if root == read_cr3() { invlpg(vaddr); }
        irq_restore(f);
        ok
    }
}

/// Like `is_user`, but when `write` is set every level must also be writable.
pub fn is_user_flags(vaddr: u64, write: bool) -> bool {
    unsafe {
        let need = P_PRESENT | P_USER | if write { P_WRITE } else { 0 };
        let t4 = read_cr3() as *mut u64;
        let e4 = *t4.add(((vaddr >> 39) & 511) as usize);
        if e4 & need != need { return false; }
        let e3 = *((e4 & ADDR_MASK) as *mut u64).add(((vaddr >> 30) & 511) as usize);
        if e3 & need != need || e3 & P_HUGE != 0 { return false; }
        let e2 = *((e3 & ADDR_MASK) as *mut u64).add(((vaddr >> 21) & 511) as usize);
        if e2 & need != need || e2 & P_HUGE != 0 { return false; }
        let e1 = *((e2 & ADDR_MASK) as *mut u64).add(((vaddr >> 12) & 511) as usize);
        e1 & need == need
    }
}
