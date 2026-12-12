#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

// ---------------- memory management ----------------
extern "C" {
    pub static _kernel_end: u8;
}

pub const IDENT_LIMIT: u64 = 1 << 30; // identity-mapped region
pub const HEAP_SIZE: usize = 4 << 20;

pub static mut REGIONS: [(u64, u64); 16] = [(0, 0); 16]; // available (start, end)
pub static mut NREGIONS: usize = 0;
pub static mut TOTAL_RAM: u64 = 0;
pub static mut FRAME_NEXT: u64 = 0;
pub static mut FRAME_END: u64 = 0;
pub static mut FREE_FRAMES: u64 = 0; // head of free list (frame addr)
pub static mut FRAMES_ALLOCATED: u64 = 0;

pub fn parse_memory_map(mbi: u64) {
    unsafe {
        let flags = *(mbi as *const u32);
        if flags & (1 << 6) == 0 {
            com1_write_string("no mmap from bootloader\n");
            return;
        }
        let mut addr = *((mbi + 48) as *const u32) as u64;
        let end = addr + *((mbi + 44) as *const u32) as u64;
        while addr < end {
            let size = *(addr as *const u32) as u64;
            let base = core::ptr::read_unaligned((addr + 4) as *const u64);
            let len = core::ptr::read_unaligned((addr + 12) as *const u64);
            let ty = *((addr + 20) as *const u32);
            if ty == 1 && NREGIONS < 16 {
                let s = base;
                let e = core::cmp::min(base + len, IDENT_LIMIT);
                if e > s {
                    REGIONS[NREGIONS] = (s, e);
                    NREGIONS += 1;
                    TOTAL_RAM += e - s;
                }
            }
            addr += size + 4;
        }
    }
}

pub fn align_up(v: u64, a: u64) -> u64 { (v + a - 1) & !(a - 1) }

/// Carve the heap and frame pool out of the region that holds the kernel.
pub static mut RESERVE_END: u64 = 0; // end of boot modules (initrd), set by fs_init

pub fn mm_init() {
    unsafe {
        let kend = align_up(core::cmp::max(core::ptr::addr_of!(_kernel_end) as u64, RESERVE_END), 4096);
        for i in 0..NREGIONS {
            let (s, e) = REGIONS[i];
            if kend >= s && kend < e {
                let heap_start = kend;
                let heap_end = heap_start + HEAP_SIZE as u64;
                if heap_end <= e {
                    HEAP.add_free(heap_start as usize, HEAP_SIZE);
                    HEAP_LO = heap_start as usize;
                    HEAP_HI = heap_end as usize;
                    FRAME_NEXT = heap_end;
                    FRAME_END = e;
                }
            }
        }
    }
}

/// `n` physically contiguous frames from the bump region (never freed; for DMA rings).
pub fn alloc_frames_contig(n: u64) -> Option<u64> {
    unsafe {
        if FRAME_NEXT + n * 4096 > FRAME_END { return None; }
        let f = FRAME_NEXT;
        FRAME_NEXT += n * 4096;
        FRAMES_ALLOCATED += n;
        core::ptr::write_bytes(f as *mut u8, 0, (n * 4096) as usize);
        Some(f)
    }
}

pub fn alloc_frame() -> Option<u64> {
    unsafe {
        let f;
        if FREE_FRAMES != 0 {
            f = FREE_FRAMES;
            FREE_FRAMES = *(f as *const u64);
        } else if FRAME_NEXT + 4096 <= FRAME_END {
            f = FRAME_NEXT;
            FRAME_NEXT += 4096;
        } else {
            return None;
        }
        FRAMES_ALLOCATED += 1;
        Some(f)
    }
}

/// Frames still available: untouched bump region + recycled frames on the free list.
pub fn frames_free() -> u64 {
    unsafe {
        let mut n = (FRAME_END - FRAME_NEXT) / 4096;
        let mut c = FREE_FRAMES;
        while c != 0 { n += 1; c = *(c as *const u64); }
        n
    }
}

pub fn free_frame(f: u64) {
    unsafe {
        if f % 4096 != 0 || f >= FRAME_NEXT {
            panic!("frame: free of a frame that was never allocated: {:#x}", f);
        }
        let mut c = FREE_FRAMES;
        while c != 0 {
            if c == f { panic!("frame: double free of {:#x}", f); }
            c = *(c as *const u64);
        }
        *(f as *mut u64) = FREE_FRAMES;
        FREE_FRAMES = f;
        FRAMES_ALLOCATED -= 1;
    }
}

// First-fit free-list heap with coalescing. All blocks are multiples of 16 bytes.
#[repr(C)]
pub struct Node {
    size: usize,
    next: *mut Node,
}

pub struct Heap {
    head: *mut Node,
}

impl Heap {
    unsafe fn add_free(&mut self, addr: usize, size: usize) {
        if HEAP_HI != 0 && (addr < HEAP_LO || addr + size > HEAP_HI || addr % 16 != 0) {
            panic!("heap: free of pointer outside the heap: {:#x} (+{})", addr, size);
        }
        let node = addr as *mut Node;
        let mut prev: *mut Node = core::ptr::null_mut();
        let mut cur = self.head;
        while !cur.is_null() && (cur as usize) < addr {
            prev = cur;
            cur = (*cur).next;
        }
        // double free / overlap: the block must not intersect an existing free block
        if (!prev.is_null() && prev as usize + (*prev).size > addr)
            || (!cur.is_null() && addr + size > cur as usize)
        {
            panic!("heap: double free or overlapping free at {:#x} (+{})", addr, size);
        }
        (*node).size = size;
        (*node).next = cur;
        if prev.is_null() { self.head = node } else { (*prev).next = node }
        // coalesce with next
        if !cur.is_null() && addr + size == cur as usize {
            (*node).size += (*cur).size;
            (*node).next = (*cur).next;
        }
        // coalesce with prev
        if !prev.is_null() && prev as usize + (*prev).size == addr {
            (*prev).size += (*node).size;
            (*prev).next = (*node).next;
        }
    }
}

pub struct KernelAlloc;

pub static mut HEAP: Heap = Heap { head: core::ptr::null_mut() };
pub static mut HEAP_USED: usize = 0;
pub static mut HEAP_LO: usize = 0;
pub static mut HEAP_HI: usize = 0;

unsafe impl core::alloc::GlobalAlloc for KernelAlloc {
    unsafe fn alloc(&self, l: core::alloc::Layout) -> *mut u8 {
        let f = irq_save();
        let r = self.alloc_inner(l);
        irq_restore(f);
        r
    }
    unsafe fn dealloc(&self, p: *mut u8, l: core::alloc::Layout) {
        let f = irq_save();
        self.dealloc_inner(p, l);
        irq_restore(f);
    }
}

impl KernelAlloc {
    unsafe fn alloc_inner(&self, l: core::alloc::Layout) -> *mut u8 {
        if l.align() > 16 { return core::ptr::null_mut(); }
        let size = core::cmp::max((l.size() + 15) & !15, 16);
        let heap = &mut *core::ptr::addr_of_mut!(HEAP);
        let mut prev: *mut Node = core::ptr::null_mut();
        let mut cur = heap.head;
        while !cur.is_null() {
            if (*cur).size >= size {
                let rest = (*cur).size - size;
                let next = if rest >= 16 {
                    let n = (cur as usize + size) as *mut Node;
                    (*n).size = rest;
                    (*n).next = (*cur).next;
                    n
                } else {
                    (*cur).next
                };
                if prev.is_null() { heap.head = next } else { (*prev).next = next }
                HEAP_USED += size;
                return cur as *mut u8;
            }
            prev = cur;
            cur = (*cur).next;
        }
        core::ptr::null_mut()
    }
    unsafe fn dealloc_inner(&self, p: *mut u8, l: core::alloc::Layout) {
        let size = core::cmp::max((l.size() + 15) & !15, 16);
        HEAP_USED -= size;
        (*core::ptr::addr_of_mut!(HEAP)).add_free(p as usize, size);
    }
}

#[global_allocator]
static ALLOCATOR: KernelAlloc = KernelAlloc;

pub fn heap_free_bytes() -> usize {
    unsafe {
        let mut n = 0;
        let mut c = (*core::ptr::addr_of!(HEAP)).head;
        while !c.is_null() { n += (*c).size; c = (*c).next; }
        n
    }
}

