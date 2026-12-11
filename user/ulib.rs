// Tiny user-space runtime for RustOS: int 0x80 syscalls.
use core::arch::asm;

#[inline(always)]
pub fn syscall(nr: u64, a: u64, b: u64, c: u64) -> u64 {
    let ret: u64;
    unsafe {
        asm!("int 0x80", inlateout("rax") nr => ret, in("rdi") a, in("rsi") b, in("rdx") c, options(nostack));
    }
    ret
}

pub fn write(s: &str) { write_bytes(s.as_bytes()); }
/// Write to stdout (fd 1); handles partial writes.
pub fn write_bytes(b: &[u8]) { write_fd(1, b); }
pub fn write_fd(fd: u64, b: &[u8]) -> Option<usize> {
    let r = syscall(23, fd, b.as_ptr() as u64, b.len() as u64);
    if r == u64::MAX { None } else { Some(r as usize) }
}
/// Read from fd; Some(0) = EOF.
pub fn read(fd: u64, b: &mut [u8]) -> Option<usize> {
    let r = syscall(22, fd, b.as_mut_ptr() as u64, b.len() as u64);
    if r == u64::MAX { None } else { Some(r as usize) }
}
pub const O_READ: u64 = 0;
pub const O_WRITE: u64 = 1;
pub const O_APPEND: u64 = 2;
pub fn open(path: &str, flags: u64) -> Option<u64> {
    let r = syscall(20, path.as_ptr() as u64, path.len() as u64, flags);
    if r == u64::MAX { None } else { Some(r) }
}
pub fn close(fd: u64) { syscall(21, fd, 0, 0); }
pub fn unlink(path: &str) -> bool { syscall(26, path.as_ptr() as u64, path.len() as u64, 0) != u64::MAX }
pub fn pipe() -> Option<(u64, u64)> {
    let mut fds = [0u32; 2];
    if syscall(24, fds.as_mut_ptr() as u64, 0, 0) == u64::MAX { None } else { Some((fds[0] as u64, fds[1] as u64)) }
}
pub const INHERIT: u64 = 0xffff;
/// Spawn with explicit stdin/stdout fds (INHERIT = same as caller's).
pub fn spawn_io(name: &str, args: &str, stdin: u64, stdout: u64) -> Option<u64> {
    let r = syscall5(14, name.as_ptr() as u64, name.len() as u64, args.as_ptr() as u64, args.len() as u64, stdin | (stdout << 16));
    if r == u64::MAX { None } else { Some(r) }
}
pub fn syscall5(nr: u64, a: u64, b: u64, c: u64, d: u64, e: u64) -> u64 {
    let ret: u64;
    unsafe {
        asm!("int 0x80", inlateout("rax") nr => ret, in("rdi") a, in("rsi") b, in("rdx") c, in("r8") d, in("r9") e, options(nostack));
    }
    ret
}
pub fn exit() -> ! { loop { syscall(2, 0, 0, 0); } }
pub fn sleep(ticks: u64) { syscall(3, ticks, 0, 0); }
pub fn ticks() -> u64 { syscall(4, 0, 0, 0) }
pub fn yield_now() { syscall(5, 0, 0, 0); }
/// Read a file from the initrd into `buf`; returns file size or None.
pub fn readfile(name: &str, buf: &mut [u8]) -> Option<usize> {
    let n = syscall_rf(name, buf);
    if n == u64::MAX { None } else { Some(n as usize) }
}
fn syscall_rf(name: &str, buf: &mut [u8]) -> u64 {
    // rdi=name ptr, rsi=name len, rdx=buf ptr, r8=buf len
    let ret: u64;
    unsafe {
        asm!("int 0x80", inlateout("rax") 6u64 => ret, in("rdi") name.as_ptr() as u64,
             in("rsi") name.len() as u64, in("rdx") buf.as_mut_ptr() as u64, in("r8") buf.len() as u64,
             options(nostack));
    }
    ret
}
pub fn syscall4(nr: u64, a: u64, b: u64, c: u64, d: u64) -> u64 {
    let ret: u64;
    unsafe {
        asm!("int 0x80", inlateout("rax") nr => ret, in("rdi") a, in("rsi") b, in("rdx") c, in("r8") d, options(nostack));
    }
    ret
}
pub fn getpid() -> u64 { syscall(8, 0, 0, 0) }
/// Grow the heap by n bytes; returns the old break (start of new memory) or None.
pub fn sbrk(n: u64) -> Option<*mut u8> {
    let r = syscall(9, n, 0, 0);
    if r == u64::MAX { None } else { Some(r as *mut u8) }
}
pub fn spawn(name: &str, args: &str) -> Option<u64> {
    let r = syscall4(10, name.as_ptr() as u64, name.len() as u64, args.as_ptr() as u64, args.len() as u64);
    if r == u64::MAX { None } else { Some(r) }
}
pub fn kill(pid: u64) -> bool { syscall(15, pid, 0, 0) != u64::MAX }
pub fn taskinfo(i: u64, buf: &mut [u8]) -> Option<usize> {
    let r = syscall(16, i, buf.as_mut_ptr() as u64, buf.len() as u64);
    if r == u64::MAX { None } else { Some(r as usize) }
}
pub fn wait(pid: u64) { syscall(11, pid, 0, 0); }
pub fn getchar() -> u8 { syscall(12, 0, 0, 0) as u8 }
pub fn readdir(i: u64, buf: &mut [u8]) -> Option<usize> {
    let r = syscall(13, i, buf.as_mut_ptr() as u64, buf.len() as u64);
    if r == u64::MAX { None } else { Some(r as usize) }
}
/// Copy the command-line argument string into `buf`; returns its length.
pub fn getarg(buf: &mut [u8]) -> usize {
    syscall(7, buf.as_mut_ptr() as u64, buf.len() as u64, 0) as usize
}
pub fn write_dec(mut v: u64) {
    let mut b = [0u8; 20];
    let mut i = 20;
    if v == 0 { write("0"); return; }
    while v > 0 { i -= 1; b[i] = b'0' + (v % 10) as u8; v /= 10; }
    write_bytes(&b[i..]);
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    write("user panic\n");
    exit()
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    crate::main();
    exit()
}
