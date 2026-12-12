#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;
use core::sync::atomic::{AtomicU64, Ordering};

// Fast system-call entry via the SYSCALL instruction (EFER.SCE + STAR/LSTAR/SFMASK).
//   entry : switch to the current task's kernel stack, build the same TrapFrame an `int 0x80` would, and join `isr_common`.
//   exit  : always `iretq` (never `sysretq`): fork/exec/sigreturn rewrite the saved frame, which sysret cannot express, and
//           iretq is correct for every frame. SFMASK clears IF/TF/DF on entry, so the kernel runs with interrupts off exactly
//           as it does through the int-0x80 gate. `int 0x80` stays supported.
// Single-CPU: the kernel stack pointer lives in a global that the scheduler updates with TSS.rsp0. For SMP this becomes
// per-CPU data reached through swapgs (docs/SMP-INVENTORY.md).

#[no_mangle]
pub static SYSCALL_KSTACK: AtomicU64 = AtomicU64::new(0);
#[no_mangle]
pub static SYSCALL_USER_RSP: AtomicU64 = AtomicU64::new(0);

core::arch::global_asm!(r#"
.section .text
.code64
.global syscall_entry
syscall_entry:                       # rcx = user rip, r11 = user rflags, rsp = still the USER stack
    mov [rip + SYSCALL_USER_RSP], rsp
    mov rsp, [rip + SYSCALL_KSTACK]
    push 0x1b                        # ss
    push qword ptr [rip + SYSCALL_USER_RSP]
    push r11                         # rflags
    push 0x23                        # cs
    push rcx                         # rip
    push 0                           # err
    push 128                         # vec = syscall
    jmp isr_common
"#);

extern "C" { fn syscall_entry(); }

pub fn wrmsr(msr: u32, v: u64) {
    unsafe { core::arch::asm!("wrmsr", in("ecx") msr, in("eax") v as u32, in("edx") (v >> 32) as u32, options(nomem, nostack)) };
}
pub fn rdmsr(msr: u32) -> u64 {
    let (lo, hi): (u32, u32);
    unsafe { core::arch::asm!("rdmsr", in("ecx") msr, out("eax") lo, out("edx") hi, options(nomem, nostack)) };
    ((hi as u64) << 32) | lo as u64
}

pub fn syscall_init() {
    wrmsr(0xC000_0080, rdmsr(0xC000_0080) | 1);                 // EFER.SCE
    wrmsr(0xC000_0081, (0x10u64 << 48) | (0x08u64 << 32));      // STAR: kernel CS=0x08 (SS=0x10); sysret base 0x10 (unused: we return with iretq)
    wrmsr(0xC000_0082, syscall_entry as usize as u64);          // LSTAR
    wrmsr(0xC000_0084, 0x200 | 0x100 | 0x400);                  // SFMASK: clear IF, TF, DF on entry
}

/// Called by the scheduler together with TSS.rsp0.
pub fn set_syscall_kstack(top: u64) { SYSCALL_KSTACK.store(top, Ordering::Relaxed); }
