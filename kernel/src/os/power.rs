#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;
use core::sync::atomic::{AtomicU64, Ordering};
use alloc::string::String;

// System lifecycle: background sync daemon, clean poweroff/reboot, and the init supervisor.

pub static AUTOSYNCS: AtomicU64 = AtomicU64::new(0);
pub static AUTOSYNC_FAILS: AtomicU64 = AtomicU64::new(0);
/// Debug switch (kernel shell `autosync off`) so crash tests can control exactly which snapshots get committed.
pub static AUTOSYNC_ON: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(true);

static KLOG_FLUSHED: AtomicU64 = AtomicU64::new(0);
const KLOG_FILE: &str = "state/klog";
const KLOG_KEEP: usize = 32 * 1024;

/// Append new kernel-log bytes to /state/klog (persisted with the next snapshot; keeps the last 32 KiB across boots).
pub fn klog_persist() {
    let from = KLOG_FLUSHED.load(Ordering::Relaxed) as usize;
    if KLOG.pos() <= from { return; }
    let new = KLOG.since(from);
    KLOG_FLUSHED.store(KLOG.pos() as u64, Ordering::Relaxed);
    let f = irq_save();
    let fs = unsafe { &mut *core::ptr::addr_of_mut!(TMPFS) };
    let file = fs.entry(String::from(KLOG_FILE)).or_insert_with(alloc::vec::Vec::new);
    file.extend_from_slice(&new);
    if file.len() > KLOG_KEEP { let cut = file.len() - KLOG_KEEP; file.drain(..cut); }
    irq_restore(f);
    mark_dirty();
}

/// Called once after the persistent store is loaded: mark where this boot's log starts in the persistent file.
pub fn klog_boot_marker() {
    let (y, mo, d, h, mi, se) = civil_from_unix(unix_time());
    let f = irq_save();
    let fs = unsafe { &mut *core::ptr::addr_of_mut!(TMPFS) };
    let file = fs.entry(String::from(KLOG_FILE)).or_insert_with(alloc::vec::Vec::new);
    file.extend_from_slice(alloc::format!("\n=== boot {:04}-{:02}-{:02} {:02}:{:02}:{:02} UTC ===\n", y, mo, d, h, mi, se).as_bytes());
    irq_restore(f);
    KLOG_FLUSHED.store(0, Ordering::Relaxed); // this boot's log starts at byte 0 of the ring
}

/// Kernel thread: every 250 ms, if persisted data changed, commit a snapshot to disk (crash window ≈ 0.25 s + one sync).
pub extern "C" fn syncd_thread() {
    let mut n = 0u32;
    loop {
        sleep_ticks(25);
        n += 1;
        if n % 20 == 0 { klog_persist(); } // every ~5 s
        if blk_present() && AUTOSYNC_ON.load(Ordering::Relaxed) && FS_DIRTY.load(Ordering::Relaxed) {
            match disk_sync() {
                Ok(_) => { AUTOSYNCS.fetch_add(1, Ordering::Relaxed); }
                Err(_) => { AUTOSYNC_FAILS.fetch_add(1, Ordering::Relaxed); event(EV_SYNC_FAIL, 0, 0); }
            }
        }
    }
}

fn flush_before_exit() {
    klog_persist();
    if blk_present() {
        match disk_sync() {
            Ok(n) => kprintln!("[POWER] synced {} file(s) to disk", n),
            Err(e) => kprintln!("[POWER] sync failed: {}", e),
        }
    }
}

pub fn poweroff() -> ! {
    event(EV_POWER, 0, 0);
    kprintln!("[POWER] powering off");
    flush_before_exit();
    unsafe {
        outw(0x604, 0x2000);   // QEMU (i440fx/q35) ACPI PM1a: S5
        outw(0xB004, 0x2000);  // older Bochs/QEMU
        loop { core::arch::asm!("cli", "hlt", options(nomem, nostack)); }
    }
}

pub fn reboot() -> ! {
    event(EV_POWER, 1, 0);
    kprintln!("[POWER] rebooting");
    flush_before_exit();
    unsafe {
        outb(0x64, 0xFE);      // pulse the CPU reset line via the keyboard controller
        loop { core::arch::asm!("cli", "hlt", options(nomem, nostack)); }
    }
}

/// init supervisor: if the system image has /etc/init, run that program as the login session forever
/// (respawning it when it exits), with the capabilities listed in /etc/init.caps (default: the profile's).
pub fn init_loop() {
    let prog = match fs_find("etc/init") { Some(d) => String::from(core::str::from_utf8(d).unwrap_or("").trim()), None => return };
    if prog.is_empty() { return; }
    let caps = match fs_find("etc/init.caps") {
        Some(d) => parse_caps(core::str::from_utf8(d).unwrap_or("").trim()).unwrap_or_else(default_caps),
        None => default_caps(),
    };
    // the supervisor is a user-space process (/bin/init) when the image has one; otherwise the kernel starts the program itself
    let (prog, data) = match fs_find("bin/init") {
        Some(d) => (String::from("init"), d),
        None => match fs_find(&alloc::format!("bin/{}", prog)) { Some(d) => (prog, d), None => { kprintln!("[INIT] /bin/{} not found; staying in the kernel shell", prog); return; } },
    };
    let mut runs = 0u32;
    loop {
        runs += 1;
        kprintln!("[INIT] starting /bin/{} (caps {}){}", prog, caps_string(caps), if runs > 1 { " again" } else { "" });
        let pid = exec_with(intern(&prog), data, "", default_fds(), String::new(), caps);
        let status = wait_code(pid).unwrap_or(0);
        if prog == "init" && status == 3 {
            kprintln!("[INIT] init gave up (its program keeps crashing); staying in the kernel shell");
            return;
        }
        sleep_ticks(20); // do not spin if the program dies immediately
    }
}
