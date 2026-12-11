pub const SYSCALL_PRINT: u64 = 1;
pub const SYSCALL_READ: u64 = 2;
pub const SYSCALL_WRITE: u64 = 3;
pub const SYSCALL_OPEN: u64 = 4;
pub const SYSCALL_CLOSE: u64 = 5;

pub fn handle(id: u64, arg1: u64, arg2: u64, arg3: u64) -> u64 {
    match id {
        SYSCALL_PRINT => {
            println!("PRINT syscall");
            0
        }
        SYSCALL_READ => {
            println!("READ syscall");
            0
        }
        SYSCALL_WRITE => {
            println!("WRITE syscall");
            0
        }
        _ => {
            println!("Unknown syscall: {}", id);
            0
        }
    }
}

pub fn init() {
    println!("Syscall interface initialized");
}
