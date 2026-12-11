pub struct VirtIOBlockDevice;

impl VirtIOBlockDevice {
    pub fn new() -> Self {
        VirtIOBlockDevice
    }

    pub fn read_block(&self, block: u64) -> [u8; 512] {
        [0; 512]
    }

    pub fn write_block(&self, block: u64, data: &[u8; 512]) {
        // Write block
    }
}

pub struct SimpleFileSystem {
    block_device: VirtIOBlockDevice,
}

impl SimpleFileSystem {
    pub fn new() -> Self {
        SimpleFileSystem {
            block_device: VirtIOBlockDevice::new(),
        }
    }

    pub fn open(&self, path: &str) -> Option<u32> {
        None
    }

    pub fn read(&self, fd: u32, buf: &mut [u8]) -> usize {
        0
    }

    pub fn write(&self, fd: u32, data: &[u8]) -> usize {
        0
    }
}

static mut FS: Option<SimpleFileSystem> = None;

pub fn init() {
    unsafe {
        FS = Some(SimpleFileSystem::new());
    }
    println!("Filesystem initialized");
}
