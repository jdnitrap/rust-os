use core::alloc::{GlobalAlloc, Layout};
use core::ptr::NonNull;
use spin::Mutex;
use crate::println;

/// Simple bump heap for early boot. Not freed; enough for lazy_static / small allocs.
pub struct BumpAllocator {
    next: usize,
    end: usize,
}

unsafe impl Send for BumpAllocator {}
unsafe impl Sync for BumpAllocator {}

impl BumpAllocator {
    pub const fn new() -> Self {
        BumpAllocator { next: 0, end: 0 }
    }

    pub unsafe fn init(&mut self, heap_start: usize, heap_size: usize) {
        self.next = heap_start;
        self.end = heap_start + heap_size;
    }

    pub fn alloc(&mut self, layout: Layout) -> Result<NonNull<u8>, ()> {
        let alloc_start = align_up(self.next, layout.align());
        let alloc_end = alloc_start.checked_add(layout.size()).ok_or(())?;
        if alloc_end > self.end {
            return Err(());
        }
        self.next = alloc_end;
        NonNull::new(alloc_start as *mut u8).ok_or(())
    }

    pub unsafe fn dealloc(&mut self, _ptr: NonNull<u8>, _layout: Layout) {
        // bump allocator does not free
    }
}

fn align_up(addr: usize, align: usize) -> usize {
    (addr + align - 1) & !(align - 1)
}

static mut HEAP_MEM: [u8; 64 * 1024] = [0; 64 * 1024];

/// Newtype wrapper to allow GlobalAlloc implementation
pub struct LockedBump(Mutex<BumpAllocator>);

unsafe impl GlobalAlloc for LockedBump {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        self.0
            .lock()
            .alloc(layout)
            .ok()
            .map(|nn| nn.as_ptr())
            .unwrap_or(core::ptr::null_mut())
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        self.0.lock().dealloc(NonNull::new_unchecked(ptr), layout)
    }
}

#[global_allocator]
static ALLOCATOR: LockedBump = LockedBump(Mutex::new(BumpAllocator::new()));

pub fn init() {
    let heap_start = unsafe { HEAP_MEM.as_mut_ptr() as usize };
    let heap_size = unsafe { HEAP_MEM.len() };
    unsafe {
        ALLOCATOR.0.lock().init(heap_start, heap_size);
    }
    println!("Heap allocator initialized ({} KiB bump)", heap_size / 1024);
}
