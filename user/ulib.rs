// Tiny user-space runtime for RustOS: int 0x80 syscalls.
use core::arch::asm;

#[inline(always)]
pub fn syscall(nr: u64, a: u64, b: u64, c: u64) -> u64 {
    let ret: u64;
    unsafe {
        asm!("syscall", inlateout("rax") nr => ret, in("rdi") a, in("rsi") b, in("rdx") c, out("rcx") _, out("r11") _, options(nostack));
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
        asm!("syscall", inlateout("rax") nr => ret, in("rdi") a, in("rsi") b, in("rdx") c, in("r8") d, in("r9") e, out("rcx") _, out("r11") _, options(nostack));
    }
    ret
}
pub fn exit() -> ! { exit_code(0) }
pub fn exit_code(code: u64) -> ! { loop { syscall(2, code, 0, 0); } }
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
        asm!("syscall", inlateout("rax") nr => ret, in("rdi") a, in("rsi") b, in("rdx") c, in("r8") d, out("rcx") _, out("r11") _, options(nostack));
    }
    ret
}
pub fn getpid() -> u64 { syscall(8, 0, 0, 0) }
pub fn getppid() -> u64 { syscall(64, 0, 0, 0) }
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
pub fn kill_sig(pid: u64, sig: u64) -> bool { syscall(15, pid, sig, 0) != u64::MAX }

pub const SIGINT: u64 = 2;
pub const SIGKILL: u64 = 9;
pub const SIGUSR1: u64 = 10;
pub const SIGTERM: u64 = 15;
pub const SIG_IGN: u64 = 1;

// Return trampoline for signal handlers: the kernel pushes its address as the handler's return address.
core::arch::global_asm!(".global __sigreturn", "__sigreturn:", "mov eax, 33", "int 0x80", "2: jmp 2b");
extern "C" { fn __sigreturn(); }

/// Install `handler` (an `extern "C" fn(u64)`) for `sig`.
pub fn signal(sig: u64, handler: extern "C" fn(u64)) -> bool {
    syscall(32, sig, handler as usize as u64, __sigreturn as usize as u64) != u64::MAX
}
/// Set a signal's disposition to ignore (SIG_IGN) or back to default (0).
pub fn signal_disp(sig: u64, disp: u64) -> bool { syscall(32, sig, disp, __sigreturn as usize as u64) != u64::MAX }
pub fn taskinfo(i: u64, buf: &mut [u8]) -> Option<usize> {
    let r = syscall(16, i, buf.as_mut_ptr() as u64, buf.len() as u64);
    if r == u64::MAX { None } else { Some(r as usize) }
}
pub fn mkdir(p: &str) -> bool { syscall(27, p.as_ptr() as u64, p.len() as u64, 0) != u64::MAX }
pub fn chdir(p: &str) -> bool { syscall(28, p.as_ptr() as u64, p.len() as u64, 0) != u64::MAX }
pub fn rmdir(p: &str) -> bool { syscall(31, p.as_ptr() as u64, p.len() as u64, 0) != u64::MAX }
pub fn getcwd(buf: &mut [u8]) -> usize { syscall(29, buf.as_mut_ptr() as u64, buf.len() as u64, 0) as usize }
/// Entry `i` of directory `path`: "d|f size name".
pub fn readdir2(path: &str, i: u64, buf: &mut [u8]) -> Option<usize> {
    let r = syscall5(30, path.as_ptr() as u64, path.len() as u64, i, buf.as_mut_ptr() as u64, buf.len() as u64);
    if r == u64::MAX { None } else { Some(r as usize) }
}
/// Wait for `pid` and return its exit status (128+sig if killed, 139 on a fault).
/// Unix time in seconds (UTC).
pub fn time() -> u64 { syscall(41, 0, 0, 0) }
pub fn getrandom(buf: &mut [u8]) -> bool { syscall(40, buf.as_mut_ptr() as u64, buf.len() as u64, 0) != u64::MAX }
// ---- networking ----
pub fn netinfo(buf: &mut [u8]) -> usize {
    let r = syscall(50, buf.as_mut_ptr() as u64, buf.len() as u64, 0);
    if r == u64::MAX { 0 } else { r as usize }
}
/// Parse "a.b.c.d" into a big-endian u32.
pub fn parse_ip(s: &str) -> Option<u32> {
    let mut v = 0u32;
    let mut n = 0;
    for part in s.split('.') {
        let x: u32 = part.trim().parse().ok()?;
        if x > 255 { return None; }
        v = (v << 8) | x;
        n += 1;
    }
    if n == 4 { Some(v) } else { None }
}
pub fn write_ip(v: u32) {
    for (i, b) in v.to_be_bytes().iter().enumerate() { if i > 0 { write("."); } write_dec(*b as u64); }
}
/// UDP socket bound to `port` (0 = ephemeral); returns an fd (close it with close()).
pub fn udp_socket(port: u16) -> Option<u64> {
    let r = syscall(51, port as u64, 0, 0);
    if r == u64::MAX { None } else { Some(r) }
}
pub fn sendto(fd: u64, ip: u32, port: u16, data: &[u8]) -> bool {
    syscall5(52, fd, ip as u64, port as u64, data.as_ptr() as u64, data.len() as u64) != u64::MAX
}
/// Wait up to `timeout` ticks (10 ms each); returns (length, source ip, source port).
pub fn recvfrom(fd: u64, buf: &mut [u8], timeout: u64) -> Option<(usize, u32, u16)> {
    let mut src = [0u32; 2];
    let r = syscall5(53, fd, buf.as_mut_ptr() as u64, buf.len() as u64, timeout, src.as_mut_ptr() as u64);
    if r == u64::MAX { None } else { Some((r as usize, src[0], src[1] as u16)) }
}
pub fn tcp_connect(ip: u32, port: u16) -> Option<u64> {
    let r = syscall(55, ip as u64, port as u64, 0);
    if r == u64::MAX { None } else { Some(r) }
}
pub fn tcp_listen(port: u16) -> Option<u64> {
    let r = syscall(56, port as u64, 0, 0);
    if r == u64::MAX { None } else { Some(r) }
}
/// Wait up to `timeout` ticks for a connection; returns (fd, peer ip, peer port).
pub fn tcp_accept(listener: u64, timeout: u64) -> Option<(u64, u32, u16)> {
    let mut peer = [0u32; 2];
    let r = syscall(57, listener, timeout, peer.as_mut_ptr() as u64);
    if r == u64::MAX { None } else { Some((r, peer[0], peer[1] as u16)) }
}
/// ICMP echo; returns the round-trip time in ticks.
pub fn ping(ip: u32, timeout: u64) -> Option<u64> {
    let r = syscall(54, ip as u64, timeout, 0);
    if r == u64::MAX { None } else { Some(r) }
}
pub const CAP_LOG: u64 = 32;
pub const CAP_POWER: u64 = 64;
pub const CAP_NET: u64 = 1; pub const CAP_FS: u64 = 2; pub const CAP_SPAWN: u64 = 4; pub const CAP_SIGNAL: u64 = 8; pub const CAP_SYNC: u64 = 16;
/// Drop capabilities: keeps only those in `mask` (caps can never be added back). Returns the new set.
pub fn setcaps(mask: u64) -> u64 { syscall(58, mask, 0, 0) }
pub fn getcaps() -> u64 { syscall(59, 0, 0, 0) }
/// Read kernel log bytes starting at `skip` (needs the `log` capability); returns the number of bytes copied.
pub fn klog(buf: &mut [u8], skip: usize) -> Option<usize> {
    let r = syscall(60, buf.as_mut_ptr() as u64, buf.len() as u64, skip as u64);
    if r == u64::MAX { None } else { Some(r as usize) }
}
pub fn sysinfo(buf: &mut [u8]) -> usize {
    let r = syscall(61, buf.as_mut_ptr() as u64, buf.len() as u64, 0);
    if r == u64::MAX { 0 } else { r as usize }
}
/// Sync the disk and power the machine off (needs the `power` capability); returns only on failure.
pub fn poweroff() -> bool { syscall(62, 0, 0, 0); false }
pub fn reboot() -> bool { syscall(63, 0, 0, 0); false }
/// Call `f` for each line (without the newline; lines longer than 256 bytes are truncated) read from `fd` until EOF.
pub fn for_each_line(fd: u64, mut f: impl FnMut(&[u8])) {
    let mut buf = [0u8; 512];
    let mut line = [0u8; 256];
    let mut ll = 0usize;
    loop {
        match read(fd, &mut buf) {
            Some(0) | None => break,
            Some(k) => {
                for &c in &buf[..k] {
                    if c == b'\n' { f(&line[..ll]); ll = 0; } else if ll < line.len() { line[ll] = c; ll += 1; }
                }
            }
        }
    }
    if ll > 0 { f(&line[..ll]); }
}
/// fd for a file argument, or stdin (0) when the argument is empty. None if the file cannot be opened.
pub fn input_fd(path: &str) -> Option<u64> { if path.is_empty() { Some(0) } else { open(path, O_READ) } }
pub fn parse_num(s: &str) -> Option<u64> { let mut v = 0u64; let mut any = false; for c in s.bytes() { if !c.is_ascii_digit() { return None; } v = v * 10 + (c - b'0') as u64; any = true; } if any { Some(v) } else { None } }
pub fn wait(pid: u64) -> u64 { syscall(11, pid, 0, 0) }
/// fork(): Some(0) in the child, Some(pid) in the parent.
pub fn fork() -> Option<u64> {
    let r = syscall(18, 0, 0, 0);
    if r == u64::MAX { None } else { Some(r) }
}
/// exec(program, args): replaces this process; returns only on failure.
pub fn exec(name: &str, args: &str) -> bool {
    syscall4(19, name.as_ptr() as u64, name.len() as u64, args.as_ptr() as u64, args.len() as u64);
    false
}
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
    exit_code(101)
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    crate::main();
    exit()
}

/// The legacy software-interrupt entry (still supported by the kernel); used by tests to prove both paths work.
pub fn syscall_int80(nr: u64, a: u64, b: u64, c: u64) -> u64 {
    let ret: u64;
    unsafe { asm!("int 0x80", inlateout("rax") nr => ret, in("rdi") a, in("rsi") b, in("rdx") c, options(nostack)); }
    ret
}
