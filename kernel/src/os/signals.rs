#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

// POSIX-flavoured signals for user processes.
//   pending bitmask + handler table per process; delivery happens on the way back to ring 3
//   (syscall exit and timer IRQ). A handler runs on the user stack with a saved TrapFrame below it;
//   the process-supplied "restorer" calls sigreturn (syscall 33) which restores the frame.
// handler: 0 = default action, 1 = ignore, else user address.  SIGKILL cannot be caught or ignored.

const USER_LO: u64 = 0x4000_0000;
const USER_HI: u64 = 0x8000_0000;

/// Would delivering signal `sig` to `t` do anything visible (i.e. is it not ignored)?
fn is_interrupting(t: &Task, sig: u32) -> bool {
    match t.handlers[sig as usize] {
        1 => false,
        0 => sig != SIGCHLD,
        _ => true,
    }
}

/// True if the current task has a deliverable signal or was killed: blocking syscalls bail out (EINTR).
pub fn cur_interrupted() -> bool {
    unsafe {
        let t = &(&*core::ptr::addr_of!(TASKS))[CURRENT];
        if t.killed { return true; }
        let mut p = t.pending;
        while p != 0 {
            let s = p.trailing_zeros();
            if is_interrupting(t, s) { return true; }
            p &= p - 1;
        }
        false
    }
}

/// Raise `sig` on task `i`. SIGKILL goes through kill_task. Caller has IRQs off.
pub fn send_signal(i: usize, sig: u32) -> bool {
    unsafe {
        if sig == 0 || sig >= 32 { return false; }
        if sig == SIGKILL { return kill_task(i); }
        let tasks = &mut *core::ptr::addr_of_mut!(TASKS);
        if i >= tasks.len() { return false; }
        let t = &mut tasks[i];
        if t.cr3 == 0 || t.state == T_DEAD || t.state == T_REAPED { return false; }
        if t.handlers[sig as usize] == 1 { return true; } // ignored: nothing to do
        t.pending |= 1 << sig;
        if is_interrupting(t, sig) && t.state == T_SLEEP { t.state = T_READY; } // wake blocked syscalls
        true
    }
}

fn die_now(sig: u32) -> ! {
    unsafe {
        mark_dead(CURRENT, Some(128 + sig as u64));
        loop {
            schedule();
            core::arch::asm!("sti", "hlt", "cli", options(nostack));
        }
    }
}

fn user_ok(ptr: u64, len: u64) -> bool {
    let end = match ptr.checked_add(len) { Some(e) => e, None => return false };
    if ptr < USER_LO || end > USER_HI { return false; }
    let mut page = ptr & !0xfff;
    while page < end {
        if !is_user(page) { return false; }
        page += 4096;
    }
    true
}

/// Called with IRQs off right before returning to ring 3 with trap frame `f`.
pub fn deliver_signals(f: &mut TrapFrame) {
    unsafe {
        let me = CURRENT;
        loop {
            let tasks = &mut *core::ptr::addr_of_mut!(TASKS);
            let t = &mut tasks[me];
            if t.pending == 0 || t.cr3 == 0 { return; }
            let sig = t.pending.trailing_zeros();
            t.pending &= !(1 << sig);
            let h = t.handlers[sig as usize];
            if h == 1 { continue; }
            if h == 0 {
                if sig == SIGCHLD { continue; }
                die_now(sig); // default action: terminate
            }
            // catch: build the signal frame on the user stack
            let restorer = t.restorer;
            let top = (f.rsp.wrapping_sub(128)) & !15;               // skip the red zone
            let saved = (top.wrapping_sub(core::mem::size_of::<TrapFrame>() as u64)) & !15;
            let sp = saved - 8;                                      // return address slot
            if restorer == 0 || !user_ok(sp, top - sp) { die_now(11); }
            core::ptr::write(saved as *mut TrapFrame, *f);
            core::ptr::write(sp as *mut u64, restorer);
            f.rsp = sp;
            f.rip = h;
            f.rdi = sig as u64;
            return;
        }
    }
}

/// sigreturn: restore the TrapFrame that deliver_signals saved at the current user rsp.
pub fn sys_sigreturn(f: &mut TrapFrame) -> u64 {
    let sz = core::mem::size_of::<TrapFrame>() as u64;
    if !user_ok(f.rsp, sz) { unsafe { mark_dead(CURRENT, Some(128 + 11)); } die_now(11); }
    let saved: TrapFrame = unsafe { core::ptr::read(f.rsp as *const TrapFrame) };
    if saved.rip < USER_LO || saved.rip >= USER_HI || saved.rsp < USER_LO || saved.rsp >= USER_HI {
        die_now(11);
    }
    *f = saved;
    f.cs = 0x23;
    f.ss = 0x1b;
    f.rflags = (saved.rflags & 0xcd5) | 0x202; // keep arithmetic flags; IF forced on, IOPL/NT cleared
    saved.rax
}

/// signal(sig, handler, restorer)
pub fn sys_signal(sig: u64, handler: u64, restorer: u64) -> u64 {
    if sig == 0 || sig >= 32 || sig == SIGKILL as u64 { return u64::MAX; }
    if handler > 1 && (handler < USER_LO || handler >= USER_HI) { return u64::MAX; }
    unsafe {
        let t = &mut (&mut *core::ptr::addr_of_mut!(TASKS))[CURRENT];
        t.handlers[sig as usize] = handler;
        if restorer != 0 { t.restorer = restorer; }
        if handler == 1 { t.pending &= !(1 << sig); } // ignoring discards pending
    }
    0
}
