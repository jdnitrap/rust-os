#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;
use core::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

// Flight recorder (lite): the last 128 structured kernel events — page-fault kills, capability denials, signals, process
// lifecycle, syncs, network lifecycle, power. Lock-free and allocation-free (atomics only), so it is safe to record from
// IRQ context and to dump from the panic handler.

pub const EV_SPAWN: u8 = 1;      // a = pid, b = parent
pub const EV_EXIT: u8 = 2;       // a = pid, b = exit status
pub const EV_FAULT: u8 = 3;      // a = pid, b = fault address / rip
pub const EV_CAP_DENY: u8 = 4;   // a = pid, b = syscall number
pub const EV_SIGNAL: u8 = 5;     // a = target pid, b = signal
pub const EV_SYNC_OK: u8 = 6;    // a = snapshot sequence, b = files
pub const EV_SYNC_FAIL: u8 = 7;  // a = 0
pub const EV_NET_UP: u8 = 8;     // a = ip as big-endian u32
pub const EV_POWER: u8 = 9;      // a = 0 poweroff, 1 reboot
pub const EV_OOM: u8 = 10;       // a = what was refused (1 proc limit, 2 fd limit, 3 frames)

const N: usize = 128;
static TICK: [AtomicU64; N] = [const { AtomicU64::new(0) }; N];
static WHAT: [AtomicU64; N] = [const { AtomicU64::new(0) }; N]; // kind in the top byte, a in the low 56 bits
static ARG: [AtomicU64; N] = [const { AtomicU64::new(0) }; N];
static NEXT: AtomicUsize = AtomicUsize::new(0);

pub fn event(kind: u8, a: u64, b: u64) {
    let i = NEXT.fetch_add(1, Ordering::Relaxed) % N;
    TICK[i].store(ticks(), Ordering::Relaxed);
    WHAT[i].store(((kind as u64) << 56) | (a & 0x00ff_ffff_ffff_ffff), Ordering::Relaxed);
    ARG[i].store(b, Ordering::Relaxed);
}

pub fn event_count() -> usize { NEXT.load(Ordering::Relaxed) }

fn kind_name(k: u8) -> &'static str {
    match k {
        EV_SPAWN => "spawn", EV_EXIT => "exit", EV_FAULT => "fault", EV_CAP_DENY => "cap-deny", EV_SIGNAL => "signal",
        EV_SYNC_OK => "sync-ok", EV_SYNC_FAIL => "sync-fail", EV_NET_UP => "net-up", EV_POWER => "power", EV_OOM => "refused",
        _ => "?",
    }
}

/// Print the most recent `last` events, oldest first.
pub fn events_dump(last: usize) {
    let total = NEXT.load(Ordering::Relaxed);
    let n = last.min(total).min(N);
    kprintln!("-- last {} of {} events --", n, total);
    for k in (total - n)..total {
        let i = k % N;
        let w = WHAT[i].load(Ordering::Relaxed);
        kprintln!("[{:>6}.{:02}] {:<9} a={:#x} b={:#x}", TICK[i].load(Ordering::Relaxed) / 100, TICK[i].load(Ordering::Relaxed) % 100,
            kind_name((w >> 56) as u8), w & 0x00ff_ffff_ffff_ffff, ARG[i].load(Ordering::Relaxed));
    }
}
