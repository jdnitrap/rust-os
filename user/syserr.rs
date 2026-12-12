#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    let mut ok = 0u32;
    let mut total = 0u32;
    let mut buf = [0u8; 16];
    macro_rules! t { ($name:expr, $cond:expr) => {{ total += 1; if $cond { ok += 1; } else { write("  FAILED: "); write($name); write("\n"); } }}; }
    const KPTR: u64 = 0x100000; // kernel memory
    t!("unknown syscall", syscall(999, 0, 0, 0) == u64::MAX);
    t!("read bad fd", read(99, &mut buf).is_none());
    t!("write bad fd", write_fd(99, b"x").is_none());
    t!("close bad fd", syscall(21, 99, 0, 0) == u64::MAX);
    t!("open missing file", open("no/such/file", O_READ).is_none());
    t!("open bad flags", open("x", 7).is_none());
    t!("open empty name", open("", O_READ).is_none());
    t!("spawn missing", spawn("nonexistent", "").is_none());
    t!("read into kernel ptr", syscall(22, 0, KPTR, 16) == u64::MAX);
    t!("write from kernel ptr", syscall(23, 1, KPTR, 16) == u64::MAX);
    t!("write huge len", syscall(23, 1, buf.as_ptr() as u64, 1 << 30) == u64::MAX);
    t!("getarg kernel ptr", syscall(7, KPTR, 16, 0) == u64::MAX);
    t!("readfile kernel buf", syscall5(6, "etc/motd".as_ptr() as u64, 8, KPTR, 16, 0) == u64::MAX);
    t!("readdir kernel buf", syscall(13, 0, KPTR, 16) == u64::MAX);
    t!("readdir past end", readdir(100000, &mut buf).is_none());
    t!("pipe kernel ptr", syscall(24, KPTR, 0, 0) == u64::MAX);
    t!("unlink missing", !unlink("no/such/file"));
    t!("kill self/pid0", !kill(0) && !kill(getpid()));
    t!("kill missing pid", !kill(99999));
    t!("wait missing pid", syscall(11, 99999, 0, 0) == u64::MAX);
    t!("taskinfo past end", taskinfo(99999, &mut buf).is_none());
    t!("sbrk oversize", sbrk(1 << 30).is_none());
    t!("write to read-only fd", match open("etc/motd", O_READ) { Some(f) => { let r = write_fd(f, b"x").is_none(); close(f); r } None => false });
    t!("read from write-only fd", match open("tmp/syserr.tmp", O_WRITE) { Some(f) => { let r = read(f, &mut buf).is_none(); close(f); unlink("tmp/syserr.tmp"); r } None => false });
    write("syserr: "); write_dec(ok as u64); write("/"); write_dec(total as u64); write(" ok\n");
}
