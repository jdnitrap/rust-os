use spin::Mutex;
use lazy_static::lazy_static;

/// Virtual inode representing a file or directory
#[derive(Debug, Clone)]
pub struct Inode {
    pub id: u32,
    pub name: [u8; 32],
    pub size: u64,
    pub is_dir: bool,
    pub data: Option<&'static [u8]>,  // For built-in files
}

/// File descriptor (handle)
pub struct FileDesc {
    pub inode_id: u32,
    pub offset: u64,
    pub read_only: bool,
}

/// Simple Virtual File System (ramfs-based)
pub struct VirtualFileSystem {
    inodes: [Option<Inode>; 32],
    inode_count: u32,
    open_files: [Option<FileDesc>; 16],
}

impl VirtualFileSystem {
    pub fn new() -> Self {
        let mut vfs = VirtualFileSystem {
            inodes: Default::default(),
            inode_count: 0,
            open_files: Default::default(),
        };

        // Create root directory
        vfs.inodes[0] = Some(Inode {
            id: 0,
            name: [b'/', 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            size: 0,
            is_dir: true,
            data: None,
        });
        vfs.inode_count = 1;

        vfs
    }

    /// Create or register a file in the filesystem
    pub fn add_file(&mut self, name: &str, data: &'static [u8]) -> Option<u32> {
        if self.inode_count >= 32 {
            return None;
        }

        let id = self.inode_count;
        let mut inode_name = [0u8; 32];
        for (i, &b) in name.as_bytes().iter().enumerate() {
            if i >= 32 { break; }
            inode_name[i] = b;
        }

        self.inodes[id as usize] = Some(Inode {
            id,
            name: inode_name,
            size: data.len() as u64,
            is_dir: false,
            data: Some(data),
        });

        self.inode_count += 1;
        Some(id)
    }

    /// Open a file by name
    pub fn open(&mut self, path: &str) -> Option<u32> {
        // Search for file by name
        for i in 0..self.inode_count as usize {
            if let Some(inode) = &self.inodes[i] {
                // Extract inode name as string
                let name_len = inode.name.iter().position(|&b| b == 0).unwrap_or(32);
                let inode_name = core::str::from_utf8(&inode.name[..name_len]).ok()?;

                if inode_name == path && !inode.is_dir {
                    // Find a free file descriptor
                    for fd in 0..16 {
                        if self.open_files[fd].is_none() {
                            self.open_files[fd] = Some(FileDesc {
                                inode_id: inode.id,
                                offset: 0,
                                read_only: true,
                            });
                            return Some(fd as u32);
                        }
                    }
                }
            }
        }
        None
    }

    /// Read from open file
    pub fn read(&mut self, fd: u32, buf: &mut [u8]) -> usize {
        if fd as usize >= 16 {
            return 0;
        }

        if let Some(file) = &mut self.open_files[fd as usize] {
            let inode_id = file.inode_id as usize;
            if let Some(inode) = &self.inodes[inode_id] {
                if let Some(data) = inode.data {
                    let start = file.offset as usize;
                    let available = data.len().saturating_sub(start);
                    let to_read = buf.len().min(available);

                    buf[..to_read].copy_from_slice(&data[start..start + to_read]);
                    file.offset += to_read as u64;

                    return to_read;
                }
            }
        }
        0
    }

    /// Write to file (not implemented for ramfs)
    pub fn write(&self, fd: u32, _data: &[u8]) -> usize {
        if fd as usize < 16 {
            if let Some(file) = &self.open_files[fd as usize] {
                if file.read_only {
                    return 0;  // Error: file is read-only
                }
            }
        }
        0
    }

    /// Close open file
    pub fn close(&mut self, fd: u32) {
        if fd as usize < 16 {
            self.open_files[fd as usize] = None;
        }
    }

    pub fn file_count(&self) -> u32 {
        self.inode_count
    }
}

lazy_static! {
    static ref VFS: Mutex<VirtualFileSystem> = Mutex::new(VirtualFileSystem::new());
}

pub fn init() {
    if let Ok(mut vfs) = VFS.lock() {
        // Register some test files
        static BOOT_MSG: &[u8] = b"Rust OS v0.1.0 - Boot message from filesystem";
        static README: &[u8] = b"This is a test README file stored in ramfs.";

        vfs.add_file("boot.txt", BOOT_MSG);
        vfs.add_file("readme.txt", README);
    }

    println!("[M7] Virtual File System initialized (ramfs)");
}

pub fn open_file(path: &str) -> Option<u32> {
    VFS.try_lock().ok()?.open(path)
}

pub fn read_file(fd: u32, buf: &mut [u8]) -> usize {
    VFS.try_lock().ok().map(|mut vfs| vfs.read(fd, buf)).unwrap_or(0)
}

pub fn close_file(fd: u32) {
    if let Ok(mut vfs) = VFS.try_lock() {
        vfs.close(fd);
    }
}
