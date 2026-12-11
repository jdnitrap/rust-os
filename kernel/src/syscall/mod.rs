use crate::println;

/// Syscall numbers (x86_64 System V ABI convention)
pub const SYSCALL_PRINT: u64 = 1;      // print(message_ptr, len) → len
pub const SYSCALL_READ: u64 = 2;       // read(fd, buf_ptr, len) → bytes_read
pub const SYSCALL_WRITE: u64 = 3;      // write(fd, data_ptr, len) → bytes_written
pub const SYSCALL_OPEN: u64 = 4;       // open(path_ptr, flags) → fd
pub const SYSCALL_CLOSE: u64 = 5;      // close(fd) → 0
pub const SYSCALL_EXIT: u64 = 60;      // exit(code)

/// Syscall handler - dispatches userspace requests
///
/// Arguments (x86_64 ABI):
///   RAX = syscall number
///   RDI, RSI, RDX, R10, R8, R9 = args 1-6
///
/// Return:
///   RAX = result (negative = error code)
pub fn handle(id: u64, arg1: u64, arg2: u64, arg3: u64, arg4: u64, _arg5: u64) -> u64 {
    match id {
        SYSCALL_PRINT => syscall_print(arg1, arg2),
        SYSCALL_READ => syscall_read(arg1 as u32, arg2 as *mut u8, arg3),
        SYSCALL_WRITE => syscall_write(arg1 as u32, arg2 as *const u8, arg3),
        SYSCALL_OPEN => syscall_open(arg1 as *const u8, arg2),
        SYSCALL_CLOSE => syscall_close(arg1 as u32),
        SYSCALL_EXIT => syscall_exit(arg1 as i32),
        _ => {
            println!("[SYSCALL] Unknown syscall: {}", id);
            (-1i64) as u64  // Error
        }
    }
}

/// Print syscall: write to kernel serial log
/// args: ptr to message, length
fn syscall_print(msg_ptr: u64, len: u64) -> u64 {
    let len = len.min(256) as usize;  // Limit to prevent overruns

    // SAFETY: Assume user provided valid pointer and length
    // (In production: validate userspace pointer via page tables)
    unsafe {
        let slice = core::slice::from_raw_parts(msg_ptr as *const u8, len);
        if let Ok(s) = core::str::from_utf8(slice) {
            crate::serial::print_serial(format_args!("[USER] {}", s));
        }
    }

    len as u64
}

/// Read syscall: read from file (stub for M7)
fn syscall_read(_fd: u32, _buf: *mut u8, _len: u64) -> u64 {
    // M7: Implement filesystem read
    0
}

/// Write syscall: write to file (stub for M7)
fn syscall_write(_fd: u32, _data: *const u8, _len: u64) -> u64 {
    // M7: Implement filesystem write
    0
}

/// Open syscall: open file (stub for M7)
fn syscall_open(_path: *const u8, _flags: u64) -> u64 {
    // M7: Implement filesystem open
    0
}

/// Close syscall: close file (stub for M7)
fn syscall_close(_fd: u32) -> u64 {
    // M7: Implement filesystem close
    0
}

/// Exit syscall: terminate process
fn syscall_exit(code: i32) -> u64 {
    println!("[M6] Userspace process exited with code: {}", code);
    0
}

pub fn init() {
    println!("[M6] Syscall interface initialized");
    println!("     Available syscalls: print, read, write, open, close, exit");
}
