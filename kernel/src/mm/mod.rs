pub mod frame;
pub mod paging;
pub mod heap;

use bootloader::BootInfo;
use crate::println;

pub use frame::FrameAllocator;

pub fn init(boot_info: &BootInfo) {
    println!("Initializing memory management");
}
