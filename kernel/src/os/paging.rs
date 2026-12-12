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
    let pml4 = pptr::<u64>(read_cr3());
    let e4 = *pml4.add(((vaddr >> 39) & 511) as usize);
    if e4 & P_PRESENT == 0 { return None; }
    let pdpt = pptr::<u64>(e4 & ADDR_MASK);
    let e3 = *pdpt.add(((vaddr >> 30) & 511) as usize);
    if e3 & P_PRESENT == 0 || e3 & P_HUGE != 0 { return None; }
    let pd = pptr::<u64>(e3 & ADDR_MASK);
    let pde = pd.add(((vaddr >> 21) & 511) as usize);
    if *pde & P_PRESENT == 0 { return None; }
    if *pde & P_HUGE != 0 {
        let base = *pde & 0x000f_ffff_ffe0_0000;
        let flags = (*pde & 0xfff & !P_HUGE) | (*pde & F_NX); // keep no-execute when splitting a huge page
        let ptf = alloc_frame()?;
        let pt = pptr::<u64>(ptf);
        for i in 0..512u64 {
            *pt.add(i as usize) = (base + i * 4096) | flags;
        }
        *pde = ptf | P_PRESENT | P_WRITE;
        invlpg(vaddr);
    }
    let pt = pptr::<u64>(*pde & ADDR_MASK);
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
        core::ptr::write_bytes(pptr::<u8>(f), 0, 4096);
        *e = f | P_PRESENT | P_WRITE | user;
    } else {
        if *e & P_HUGE != 0 { return None; }
        *e |= user;
    }
    Some(pptr::<u64>(*e & ADDR_MASK))
}

/// Map one 4 KiB page vaddr -> paddr with `flags` (P_* bits). Creates tables as needed.
pub fn map_page(vaddr: u64, paddr: u64, flags: u64) -> bool {
    unsafe {
        let f = irq_save();
        let user = flags & P_USER;
        let ok = (|| {
            let t4 = pptr::<u64>(read_cr3());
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
        let t4 = pptr::<u64>(read_cr3());
        let e4 = *t4.add(((vaddr >> 39) & 511) as usize);
        if e4 & (P_PRESENT | P_USER) != (P_PRESENT | P_USER) { return false; }
        let e3 = *(pptr::<u64>(e4 & ADDR_MASK)).add(((vaddr >> 30) & 511) as usize);
        if e3 & (P_PRESENT | P_USER) != (P_PRESENT | P_USER) || e3 & P_HUGE != 0 { return false; }
        let e2 = *(pptr::<u64>(e3 & ADDR_MASK)).add(((vaddr >> 21) & 511) as usize);
        if e2 & (P_PRESENT | P_USER) != (P_PRESENT | P_USER) || e2 & P_HUGE != 0 { return false; }
        let e1 = *(pptr::<u64>(e2 & ADDR_MASK)).add(((vaddr >> 12) & 511) as usize);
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
        let kpml4 = pptr::<u64>(KERNEL_CR3.load(core::sync::atomic::Ordering::Relaxed));
        let kpdpt = pptr::<u64>(*kpml4 & ADDR_MASK);
        let root = alloc_frame()?;
        let pdpt = match alloc_frame() { Some(f) => f, None => { free_frame(root); return None; } };
        core::ptr::copy_nonoverlapping(kpml4, pptr::<u64>(root), 512);
        core::ptr::write_bytes(pptr::<u8>(pdpt), 0, 4096);
        *pptr::<u64>(pdpt) = *kpdpt; // slot 0: shared 1 GiB identity mapping (kernel image, heap)
        *pptr::<u64>(root) = pdpt | P_PRESENT | P_WRITE | P_USER; // (slot 256, the direct map, was copied above)
        Some(root)
    }
}

/// Free page tables of a process space (not its data frames; the caller frees those).
pub fn free_address_space(root: u64) {
    unsafe {
        let pml4 = pptr::<u64>(root);
        let pdpt_phys = *pml4 & ADDR_MASK;
        let pdpt = pptr::<u64>(pdpt_phys);
        for i in 1..512 {
            let e3 = *pdpt.add(i);
            if e3 & P_PRESENT == 0 { continue; }
            let pd_phys = e3 & ADDR_MASK;
            let pd = pptr::<u64>(pd_phys);
            for j in 0..512 {
                let e2 = *pd.add(j);
                if e2 & P_PRESENT != 0 && e2 & P_HUGE == 0 { free_frame(e2 & ADDR_MASK); }
            }
            free_frame(pd_phys);
        }
        free_frame(pdpt_phys);
        free_frame(root);
    }
}

/// Map in an arbitrary root (which must be a process space; slot 0 PDPT entry is kernel-shared).
pub fn map_page_in(root: u64, vaddr: u64, paddr: u64, flags: u64) -> bool {
    unsafe {
        let f = irq_save();
        let user = flags & P_USER;
        let ok = (|| {
            let t3 = next_table(pptr::<u64>(root), ((vaddr >> 39) & 511) as usize, user)?;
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
        let t4 = pptr::<u64>(read_cr3());
        let e4 = *t4.add(((vaddr >> 39) & 511) as usize);
        if e4 & need != need { return false; }
        let e3 = *(pptr::<u64>(e4 & ADDR_MASK)).add(((vaddr >> 30) & 511) as usize);
        if e3 & need != need || e3 & P_HUGE != 0 { return false; }
        let e2 = *(pptr::<u64>(e3 & ADDR_MASK)).add(((vaddr >> 21) & 511) as usize);
        if e2 & need != need || e2 & P_HUGE != 0 { return false; }
        let e1 = *(pptr::<u64>(e2 & ADDR_MASK)).add(((vaddr >> 12) & 511) as usize);
        e1 & need == need
    }
}

extern "C" {
    static _text_end: u8;
    static _rodata_end: u8;
}

/// Kernel W^X on the boot identity map (first 1 GiB): text = read+execute only, rodata = read-only/no-exec,
/// everything else (data, bss, heap, stacks, low memory) = read/write but never executable; then turn on CR0.WP so the
/// kernel itself cannot write through read-only mappings. Splits the first 2 MiB into 4 KiB pages.
pub fn kernel_wx_init() {
    unsafe {
        let pml4 = pptr::<u64>(read_cr3());
        let pdpt = pptr::<u64>(*pml4 & ADDR_MASK);
        let pd = pptr::<u64>(*pdpt & ADDR_MASK);
        // everything from 2 MiB up (heap, free RAM, device windows): not executable
        for i in 1..512 { if *pd.add(i) & P_PRESENT != 0 { *pd.add(i) |= F_NX; } }
        let text_end = ((core::ptr::addr_of!(_text_end) as u64) + 0xfff) & !0xfff;
        let ro_end = ((core::ptr::addr_of!(_rodata_end) as u64) + 0xfff) & !0xfff;
        let ptf = alloc_frame().expect("kernel_wx_init: no frame");
        let pt = pptr::<u64>(ptf);
        for i in 0..512u64 {
            let a = i * 4096;
            let flags = if a >= 0x10_0000 && a < text_end { P_PRESENT }                      // text: R+X
                else if a >= text_end && a < ro_end { P_PRESENT | F_NX }                     // rodata: R
                else { P_PRESENT | P_WRITE | F_NX };                                         // everything else: RW, no exec
            *pt.add(i as usize) = a | flags;
        }
        *pd = ptf | P_PRESENT | P_WRITE;
        core::arch::asm!("mov {t}, cr3", "mov cr3, {t}", t = out(reg) _, options(nostack)); // flush
        // CR0.WP: supervisor writes honour read-only pages
        core::arch::asm!("mov {t}, cr0", "or {t}, 0x10000", "mov cr0, {t}", t = out(reg) _, options(nostack));
    }
}
