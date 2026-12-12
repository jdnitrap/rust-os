#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

// Wall-clock time (CMOS RTC at boot + PIT ticks) and a small entropy pool.

static BOOT_UNIX: AtomicU64 = AtomicU64::new(0);
pub static RDRAND_OK: AtomicBool = AtomicBool::new(false);

fn cmos(reg: u8) -> u8 {
    unsafe { outb(0x70, reg); inb(0x71) }
}

fn bcd(v: u8) -> u8 { (v & 0x0f) + (v >> 4) * 10 }

/// Read the RTC (UTC assumed) as Unix seconds.
pub fn rtc_unix() -> u64 {
    // wait for a moment when no update is in progress, then read twice until stable
    let read = || {
        while cmos(0x0a) & 0x80 != 0 {}
        (cmos(0), cmos(2), cmos(4), cmos(7), cmos(8), cmos(9), cmos(0x32), cmos(0x0b))
    };
    let mut a = read();
    loop {
        let b = read();
        if a.0 == b.0 && a.1 == b.1 && a.2 == b.2 && a.3 == b.3 { a = b; break; }
        a = b;
    }
    let (mut sec, mut min, mut hour, mut day, mut mon, mut year, mut cent, status) = a;
    if status & 4 == 0 {
        sec = bcd(sec); min = bcd(min); day = bcd(day); mon = bcd(mon); year = bcd(year);
        cent = bcd(cent);
        hour = bcd(hour & 0x7f) | (hour & 0x80);
    }
    if status & 2 == 0 && hour & 0x80 != 0 { hour = ((hour & 0x7f) + 12) % 24; } // 12h mode PM
    let full_year = if cent >= 19 && cent <= 30 { cent as u64 * 100 + year as u64 } else { 2000 + year as u64 };
    days_from_civil(full_year as i64, mon as i64, day as i64) as u64 * 86400
        + hour as u64 * 3600 + min as u64 * 60 + sec as u64
}

// Howard Hinnant's civil-date algorithms
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

pub fn civil_from_unix(t: u64) -> (u64, u64, u64, u64, u64, u64) {
    let days = (t / 86400) as i64;
    let rem = t % 86400;
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y as u64, m as u64, d as u64, rem / 3600, (rem % 3600) / 60, rem % 60)
}

pub fn time_init() {
    BOOT_UNIX.store(rtc_unix() - ticks() / 100, Ordering::Relaxed);
}

/// Current Unix time in seconds (RTC at boot + ticks since).
pub fn unix_time() -> u64 { BOOT_UNIX.load(Ordering::Relaxed) + ticks() / 100 }

// ---------------- entropy ----------------

pub fn rdtsc() -> u64 {
    let lo: u32; let hi: u32;
    unsafe { core::arch::asm!("rdtsc", out("eax") lo, out("edx") hi, options(nomem, nostack)) };
    ((hi as u64) << 32) | lo as u64
}

fn has_rdrand() -> bool {
    let ecx: u32;
    unsafe {
        let r = core::arch::x86_64::__cpuid(1);
        ecx = r.ecx;
    }
    ecx & (1 << 30) != 0
}

fn rdrand() -> Option<u64> {
    for _ in 0..10 {
        let v: u64; let ok: u8;
        unsafe { core::arch::asm!("rdrand {v}", "setc {ok}", v = out(reg) v, ok = out(reg_byte) ok, options(nomem, nostack)) };
        if ok != 0 { return Some(v); }
    }
    None
}

static mut POOL: [u64; 4] = [0x9E3779B97F4A7C15, 0xBF58476D1CE4E5B9, 0x94D049BB133111EB, 0x2545F4914F6CDD1D];

fn splitmix(x: &mut u64) -> u64 {
    *x = x.wrapping_add(0x9E3779B97F4A7C15);
    let mut z = *x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}

/// Mix new entropy into the pool.
pub fn entropy_mix(v: u64) {
    unsafe {
        let mut s = v ^ POOL[0].rotate_left(17) ^ rdtsc();
        for i in 0..4 { POOL[i] ^= splitmix(&mut s); }
    }
}

pub fn entropy_init() {
    RDRAND_OK.store(has_rdrand(), Ordering::Relaxed);
    entropy_mix(rdtsc());
    entropy_mix(rtc_unix());
    entropy_mix(&raw const POOL as u64);
    if RDRAND_OK.load(Ordering::Relaxed) { for _ in 0..4 { if let Some(v) = rdrand() { entropy_mix(v); } } }
    for _ in 0..16 { entropy_mix(rdtsc()); }
}

/// xoshiro256** output, re-keyed with fresh timing/hardware bits on each call.
pub fn random_u64() -> u64 {
    let f = irq_save();
    let r = unsafe {
        let extra = if RDRAND_OK.load(Ordering::Relaxed) { rdrand().unwrap_or(0) } else { 0 };
        entropy_mix(rdtsc() ^ extra ^ ticks());
        let s = &mut *core::ptr::addr_of_mut!(POOL);
        let result = s[1].wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t = s[1] << 17;
        s[2] ^= s[0]; s[3] ^= s[1]; s[1] ^= s[2]; s[0] ^= s[3];
        s[2] ^= t;
        s[3] = s[3].rotate_left(45);
        result
    };
    irq_restore(f);
    r
}

pub fn fill_random(buf: &mut [u8]) {
    let mut i = 0;
    while i < buf.len() {
        let v = random_u64().to_le_bytes();
        let n = core::cmp::min(8, buf.len() - i);
        buf[i..i + n].copy_from_slice(&v[..n]);
        i += n;
    }
}
