use bootloader::BootInfo;
use x86_64::PhysAddr;

/// Physical frame number (4KB pages)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Frame {
    pub number: u64,
}

impl Frame {
    /// Create frame from physical address
    pub fn from_phys_addr(addr: PhysAddr) -> Self {
        Frame {
            number: addr.as_u64() / 4096,
        }
    }

    /// Get starting physical address of this frame
    pub fn start_address(&self) -> PhysAddr {
        PhysAddr::new(self.number * 4096)
    }
}

/// Simple bump allocator for physical frames
/// SAFETY: Only one instance should exist; not thread-safe currently
pub struct FrameAllocator {
    next_free_frame: u64,
    total_frames: u64,
}

impl FrameAllocator {
    /// Create new frame allocator from bootloader memory map
    pub fn new(boot_info: &BootInfo) -> Self {
        let mut total_frames = 0;

        // Calculate total frames from bootloader 0.9 memory map
        for region in boot_info.memory_map.iter() {
            let start = region.range.start_addr();
            let end = region.range.end_addr();
            total_frames += (end - start) / 4096;
        }

        // Skip frame 0 (NULL) to catch null pointer dereferences
        FrameAllocator {
            next_free_frame: 1,
            total_frames,
        }
    }

    /// Allocate a single physical frame
    pub fn allocate_frame(&mut self) -> Option<Frame> {
        if self.next_free_frame < self.total_frames {
            let frame = Frame {
                number: self.next_free_frame,
            };
            self.next_free_frame += 1;
            Some(frame)
        } else {
            None
        }
    }

    /// Allocate N contiguous physical frames
    pub fn allocate_frames(&mut self, count: u64) -> Option<Frame> {
        if self.next_free_frame + count <= self.total_frames {
            let frame = Frame {
                number: self.next_free_frame,
            };
            self.next_free_frame += count;
            Some(frame)
        } else {
            None
        }
    }

    /// Count of remaining free frames
    pub fn free_frames(&self) -> u64 {
        self.total_frames.saturating_sub(self.next_free_frame)
    }
}
