use bootloader::BootInfo;
use x86_64::{VirtAddr, structures::paging::{PageTable, OffsetPageTable}};
use crate::allocator::LinkedListAllocator;

pub struct FrameAllocator {
    next_frame: u64,
    total_frames: u64,
}

impl FrameAllocator {
    pub fn new(boot_info: &BootInfo) -> Self {
        let mut total_frames = 0;
        for region in &boot_info.memory_regions {
            total_frames = total_frames.max((region.end - region.start) / 4096);
        }

        FrameAllocator {
            next_frame: 1,
            total_frames,
        }
    }

    pub fn allocate_frame(&mut self) -> Option<u64> {
        if self.next_frame < self.total_frames {
            let frame = self.next_frame;
            self.next_frame += 1;
            Some(frame)
        } else {
            None
        }
    }
}

pub unsafe fn init(boot_info: &BootInfo) {
    println!("Initializing memory management");
}
