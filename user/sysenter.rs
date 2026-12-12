#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use core::arch::asm;
use ulib::*;

fn main() {
    // Both kernel entries must agree: SYSCALL (the library default) and the legacy `int 0x80` gate.
    let a = getpid();
    let b = syscall_int80(8, 0, 0, 0);
    write("sysenter: syscall pid="); write_dec(a); write(", int80 pid="); write_dec(b);
    write(if a == b { " (agree)\n" } else { " (MISMATCH)\n" });
    // registers other than rax/rcx/r11 must survive a syscall; a long run mixes both paths with timer preemption in between
    let mut ok = true;
    for i in 0..2000u64 {
        let t1 = ticks();
        let t2 = syscall_int80(4, 0, 0, 0);
        if t2 < t1 { ok = false; }
        if i % 500 == 0 { yield_now(); }
    }
    write(if ok { "sysenter: 2000 mixed syscall/int80 round trips ok\n" } else { "sysenter: time went backwards (BUG)\n" });
    // a syscall issued with a hostile user stack pointer must not crash the kernel (the kernel uses its own stack)
    let r: u64;
    unsafe { asm!("mov r15, rsp", "mov rsp, 0x1000", "syscall", "mov rsp, r15", inlateout("rax") 8u64 => r, out("rcx") _, out("r11") _, out("r15") _, options(nostack)); }
    write(if r == a { "sysenter: syscall with a bogus user rsp works (kernel stack is used)\n" } else { "sysenter: bogus-rsp syscall misbehaved\n" });
}
