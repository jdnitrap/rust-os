use crate::println;

pub struct VirtIODevice;

impl VirtIODevice {
    pub fn new() -> Self {
        VirtIODevice
    }
}

pub fn init() {
    println!("VirtIO bus initialized");
}
