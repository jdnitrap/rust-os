use x86_64::structures::paging::PageTableFlags;

pub const SYSCALL_PRINT: u64 = 1;
pub const SYSCALL_READ: u64 = 2;
pub const SYSCALL_WRITE: u64 = 3;
pub const SYSCALL_OPEN: u64 = 4;
pub const SYSCALL_CLOSE: u64 = 5;

pub struct SyscallHandler;

impl SyscallHandler {
    pub fn handle(syscall_id: u64, arg1: u64, arg2: u64, arg3: u64) -> u64 {
        match syscall_id {
            SYSCALL_PRINT => {
                let ptr = arg1 as *const u8;
                let len = arg2 as usize;
                unsafe {
                    for i in 0..len {
                        print!("{}", *ptr.add(i) as char);
                    }
                }
                0
            }
            SYSCALL_READ => {
                // File read syscall
                0
            }
            SYSCALL_WRITE => {
                // File write syscall
                0
            }
            SYSCALL_OPEN => {
                // File open syscall
                0
            }
            SYSCALL_CLOSE => {
                // File close syscall
                0
            }
            _ => {
                println!("Unknown syscall: {}", syscall_id);
                0
            }
        }
    }
}

pub fn init() {
    println!("Syscall handler initialized");
}
