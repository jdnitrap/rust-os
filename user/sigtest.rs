#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

use core::sync::atomic::{AtomicU64, Ordering};
static GOT: AtomicU64 = AtomicU64::new(0);

extern "C" fn on_usr1(sig: u64) { GOT.store(sig, Ordering::SeqCst); write("  [handler] got signal "); write_dec(sig); write("\n"); }
extern "C" fn on_term(_sig: u64) { write("  [child] caught SIGTERM, exiting 42\n"); exit_code(42); }

fn result(name: &str, ok: bool) { write(if ok { "PASS " } else { "FAIL " }); write(name); write("\n"); }
fn child_or_parent(f: fn()) -> u64 {
    match fork() { Some(0) => { f(); exit_code(0) } Some(p) => p, None => { write("fork failed\n"); exit_code(99) } }
}

fn main() {
    // 1. signal to self is delivered when the kill syscall returns
    signal(SIGUSR1, on_usr1);
    kill_sig(getpid(), SIGUSR1);
    result("self signal", GOT.load(Ordering::SeqCst) == SIGUSR1);
    signal_disp(SIGUSR1, 0);

    // 2. caught SIGTERM: handler runs in the child, exit status comes back
    let c = child_or_parent(|| { signal(SIGTERM, on_term); loop { sleep(10); } });
    sleep(20); kill_sig(c, SIGTERM);
    result("caught SIGTERM", wait(c) == 42);

    // 3. default action of SIGINT terminates (status 128+2)
    let c = child_or_parent(|| { loop { sleep(5); } });
    sleep(20); kill_sig(c, SIGINT);
    result("default SIGINT kills", wait(c) == 130);

    // 4. ignored SIGTERM survives, SIGKILL cannot be ignored
    let c = child_or_parent(|| { signal_disp(SIGTERM, SIG_IGN); loop { sleep(10); } });
    sleep(20); kill_sig(c, SIGTERM); sleep(20);
    let st = kill_sig(c, SIGKILL);
    result("ignored SIGTERM, SIGKILL works", st && wait(c) == 137);

    // 5. handler runs on a process that never makes a syscall (delivered from the timer IRQ)
    let c = child_or_parent(|| {
        signal(SIGUSR1, on_usr1);
        while GOT.load(Ordering::SeqCst) == 0 { core::hint::spin_loop(); }
        write("  [child] spin loop saw the signal\n");
        exit_code(5);
    });
    sleep(30); kill_sig(c, SIGUSR1);
    result("signal into a spinning process", wait(c) == 5);

    // 6. a blocked sleep is interrupted by a handled signal
    let c = child_or_parent(|| {
        signal(SIGUSR1, on_usr1);
        let t0 = ticks();
        sleep(1000);
        exit_code(if ticks() - t0 < 300 { 9 } else { 1 });
    });
    sleep(30); kill_sig(c, SIGUSR1);
    result("sleep interrupted by signal", wait(c) == 9);

    // 7. SIGKILL / bad targets
    result("kill missing pid fails", !kill_sig(99999, SIGTERM));
    result("catching SIGKILL refused", { extern "C" fn nop(_: u64) {} !signal(SIGKILL, nop) });
    write("sigtest: done\n");
}
