pub struct Inode {
    pub id: u32,
    pub size: u64,
}

pub struct VirtualFileSystem {
    root: Inode,
}

impl VirtualFileSystem {
    pub fn new() -> Self {
        VirtualFileSystem {
            root: Inode { id: 0, size: 0 },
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

pub fn init() {
    println!("Filesystem initialized");
}
