#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

// ---------------- memory management ----------------
extern "C" {
    pub static _kernel_end: u8;
}

pub const HEAP_MIN: usize = 4 << 20;
pub const HEAP_MAX: usize = 256 << 20;
pub static mut HEAP_SIZE: usize = HEAP_MIN; // sized from RAM in mm_init: ~1/64 of memory, 4..256 MiB

pub static mut REGIONS: [(u64, u64); 16] = [(0, 0); 16]; // available (start, end)
pub static mut NREGIONS: usize = 0;
pub static mut TOTAL_RAM: u64 = 0;
/// Free physical ranges [start, end) for frame allocation, handed out top-down (highest addresses first, so that
/// machines with more than 1 GiB of RAM exercise the direct map from the first allocation).
pub static mut POOL: [(u64, u64); 16] = [(0, 0); 16];
pub static mut NPOOL: usize = 0;
/// Allocation bitmap: one bit per physical 4 KiB frame (set = handed out). Makes double-free / free-of-unallocated detection O(1).
static BITMAP_PHYS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
static BITMAP_BYTES: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
/// Frames reserved low (identity-reachable) for the direct map's own page tables.
static BOOT_NEXT: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
static BOOT_END: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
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
                let e = base + len;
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
        let kend = align_up(core::cmp::max(kernel_phys(core::ptr::addr_of!(_kernel_end) as u64), RESERVE_END), 4096);
        let max_end = (0..NREGIONS).map(|i| REGIONS[i].1).max().unwrap_or(0);
        let bitmap_bytes = ((max_end >> 12) + 7) / 8;
        let table_frames = 1 + ((max_end + (1 << 30) - 1) >> 30) + (bitmap_bytes + 4095) / 4096; // PDPT + one PD per GiB + the bitmap
        let want = ((TOTAL_RAM / 64) as usize).clamp(HEAP_MIN, HEAP_MAX) & !0xfff;
        let mut heap_phys = (0u64, 0usize);
        for i in 0..NREGIONS {
            let (s, e) = REGIONS[i];
            let s = core::cmp::max(s, 1 << 20); // never hand out the BIOS/boot-info area below 1 MiB
            if e <= s { continue; }
            if kend >= s && kend < e {
                // use the wanted heap if this region can hold it (plus the direct-map tables), else fall back to the minimum
                let size = if kend + want as u64 + table_frames * 4096 <= e { want } else { HEAP_MIN };
                let heap_end = kend + size as u64;
                let tables_end = heap_end + table_frames * 4096;
                if tables_end <= e {
                    HEAP_SIZE = size;
                    heap_phys = (kend, size);
                    BOOT_NEXT.store(heap_end, core::sync::atomic::Ordering::Relaxed);
                    BOOT_END.store(tables_end, core::sync::atomic::Ordering::Relaxed);
                    if e > tables_end && NPOOL < 16 { POOL[NPOOL] = (tables_end, e); NPOOL += 1; }
                }
            } else if NPOOL < 16 {
                POOL[NPOOL] = (s, e); NPOOL += 1;
            }
        }
        // highest range last: allocation takes from the end of the last range
        let pool = &mut *core::ptr::addr_of_mut!(POOL);
        pool[..NPOOL].sort_unstable();
        // map every byte of RAM (and the holes between ranges) into the high half
        let ok = directmap_install(max_end, || BOOT_NEXT.fetch_add(4096, core::sync::atomic::Ordering::Relaxed));
        if !ok || rd(&BOOT_NEXT) > rd(&BOOT_END) { panic!("mm: cannot build the direct map (max physical address {:#x})", max_end); }
        BITMAP_PHYS.store(rd(&BOOT_NEXT), core::sync::atomic::Ordering::Relaxed);
        BITMAP_BYTES.store(bitmap_bytes, core::sync::atomic::Ordering::Relaxed);
        BOOT_NEXT.fetch_add((bitmap_bytes + 4095) & !4095, core::sync::atomic::Ordering::Relaxed);
        if rd(&BOOT_NEXT) > rd(&BOOT_END) { panic!("mm: no room for the frame bitmap"); }
        core::ptr::write_bytes(pptr::<u8>(rd(&BITMAP_PHYS)), 0, bitmap_bytes as usize);
        // the kernel heap lives in the direct map (high half), never at a low identity address
        if heap_phys.1 == 0 { panic!("mm: no region can hold the kernel heap"); }
        let hv = p2v(heap_phys.0) as usize;
        HEAP.add_free(hv, heap_phys.1);
        HEAP_LO = hv;
        HEAP_HI = hv + heap_phys.1;
    }
}

fn rd(a: &core::sync::atomic::AtomicU64) -> u64 { a.load(core::sync::atomic::Ordering::Relaxed) }
fn bit_pos(f: u64) -> (usize, u8) { (((f >> 12) / 8) as usize, 1u8 << ((f >> 12) % 8)) }

/// Mark frame `f` allocated. Panics if it already was (allocator corruption).
fn mark_allocated(f: u64) {
    unsafe {
        let (i, m) = bit_pos(f);
        if i as u64 >= rd(&BITMAP_BYTES) { panic!("frame: {:#x} is beyond the tracked physical range", f); }
        let b = pptr::<u8>(rd(&BITMAP_PHYS) + i as u64);
        if *b & m != 0 { panic!("frame: {:#x} handed out twice (allocator state corrupted)", f); }
        *b |= m;
    }
}

/// Mark frame `f` free; false if it was not allocated (double free or never allocated).
fn mark_freed(f: u64) -> bool {
    unsafe {
        let (i, m) = bit_pos(f);
        if i as u64 >= rd(&BITMAP_BYTES) { return false; }
        let b = pptr::<u8>(rd(&BITMAP_PHYS) + i as u64);
        if *b & m == 0 { return false; }
        *b &= !m;
        true
    }
}

/// `n` physically contiguous frames (never freed; for DMA rings), taken from the top of the highest range.
pub fn alloc_frames_contig(n: u64) -> Option<u64> {
    unsafe {
        let mut k = NPOOL;
        while k > 0 {
            k -= 1;
            let (s, e) = POOL[k];
            if e - s >= n * 4096 {
                let f = e - n * 4096;
                POOL[k].1 = f;
                for i in 0..n { mark_allocated(f + i * 4096); }
                FRAMES_ALLOCATED += n;
                core::ptr::write_bytes(pptr::<u8>(f), 0, (n * 4096) as usize);
                return Some(f);
            }
        }
        None
    }
}

pub fn alloc_frame() -> Option<u64> {
    unsafe {
        let f;
        if FREE_FRAMES != 0 {
            f = FREE_FRAMES;
            FREE_FRAMES = *pptr::<u64>(f);
        } else {
            let mut k = NPOOL;
            let mut got = None;
            while k > 0 {
                k -= 1;
                let (s, e) = POOL[k];
                if e - s >= 4096 { POOL[k].1 = e - 4096; got = Some(e - 4096); break; }
            }
            f = got?;
        }
        mark_allocated(f);
        FRAMES_ALLOCATED += 1;
        Some(f)
    }
}

/// Frames still available: untouched pool ranges + recycled frames on the free list.
pub fn frames_free() -> u64 {
    unsafe {
        let mut n: u64 = (0..NPOOL).map(|k| (POOL[k].1 - POOL[k].0) / 4096).sum();
        let mut c = FREE_FRAMES;
        while c != 0 { n += 1; c = *pptr::<u64>(c); }
        n
    }
}

/// Is `f` inside RAM that the kernel is allowed to treat as frames?
pub fn frame_is_managed(f: u64) -> bool {
    unsafe { (0..NREGIONS).any(|i| f >= REGIONS[i].0 && f + 4096 <= REGIONS[i].1) }
}

pub fn free_frame(f: u64) {
    unsafe {
        if f % 4096 != 0 || !frame_is_managed(f) {
            panic!("frame: free of a frame that was never allocated: {:#x}", f);
        }
        if !mark_freed(f) { panic!("frame: double free of {:#x} (or it was never allocated)", f); }
        *pptr::<u64>(f) = FREE_FRAMES;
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

