use core::alloc::{GlobalAlloc, Layout};
use core::ptr::NonNull;
use spin::Mutex;

pub struct LinkedListAllocator {
    head: *mut Node,
}

struct Node {
    size: usize,
    next: Option<&'static mut Node>,
}

impl LinkedListAllocator {
    pub const unsafe fn new() -> Self {
        LinkedListAllocator { head: core::ptr::null_mut() }
    }

    pub unsafe fn init(&mut self, _heap_start: usize, _heap_size: usize) {
        // Basic initialization - no-op for now
    }

    pub fn alloc(&mut self, layout: Layout) -> Result<NonNull<u8>, ()> {
        let size = layout.size() + core::mem::size_of::<Node>();
        let ptr = unsafe {
            libc_alloc(size)
        };
        NonNull::new(ptr as *mut u8).ok_or(())
    }

    pub unsafe fn dealloc(&mut self, _ptr: NonNull<u8>, _layout: Layout) {
        // No-op
    }
}

unsafe fn libc_alloc(size: usize) -> *mut u8 {
    // Simplified: allocate from a simple bump allocator in the kernel
    static mut HEAP: [u8; 65536] = [0; 65536];
    static mut HEAP_PTR: usize = 0;

    if HEAP_PTR + size > HEAP.len() {
        return core::ptr::null_mut();
    }

    let ptr = &mut HEAP[HEAP_PTR];
    HEAP_PTR += size;
    ptr as *mut u8
}

static mut ALLOCATOR: LinkedListAllocator = unsafe { LinkedListAllocator::new() };

pub fn init() {
    println!("Heap allocator initialized");
}

#[alloc_error_handler]
fn alloc_error_handler(layout: Layout) -> ! {
    panic!("allocation error: {:?}", layout)
}

unsafe impl GlobalAlloc for Mutex<LinkedListAllocator> {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        self.lock()
            .alloc(layout)
            .ok()
            .map(|nn| nn.as_ptr())
            .unwrap_or(core::ptr::null_mut())
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        self.lock().dealloc(NonNull::new_unchecked(ptr), layout)
    }
}

#[global_allocator]
static GLOBAL_ALLOCATOR: Mutex<LinkedListAllocator> = Mutex::new(unsafe { LinkedListAllocator::new() });
