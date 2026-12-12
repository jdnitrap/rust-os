#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;
use core::sync::atomic::{AtomicU64, Ordering};
use alloc::string::String;

// System lifecycle: background sync daemon, clean poweroff/reboot, and the init supervisor.

pub static AUTOSYNCS: AtomicU64 = AtomicU64::new(0);
pub static AUTOSYNC_FAILS: AtomicU64 = AtomicU64::new(0);

/// Kernel thread: every ~5 s, if persisted data changed, write the snapshot to disk.
pub extern "C" fn syncd_thread() {
    loop {
        sleep_ticks(500);
        if blk_present() && FS_DIRTY.swap(false, Ordering::Relaxed) {
            match disk_sync() {
                Ok(_) => { AUTOSYNCS.fetch_add(1, Ordering::Relaxed); }
                Err(_) => { AUTOSYNC_FAILS.fetch_add(1, Ordering::Relaxed); FS_DIRTY.store(true, Ordering::Relaxed); }
            }
        }
    }
}

fn flush_before_exit() {
    if blk_present() {
        match disk_sync() {
            Ok(n) => kprintln!("[POWER] synced {} file(s) to disk", n),
            Err(e) => kprintln!("[POWER] sync failed: {}", e),
        }
    }
}

pub fn poweroff() -> ! {
    kprintln!("[POWER] powering off");
    flush_before_exit();
    unsafe {
        outw(0x604, 0x2000);   // QEMU (i440fx/q35) ACPI PM1a: S5
        outw(0xB004, 0x2000);  // older Bochs/QEMU
        loop { core::arch::asm!("cli", "hlt", options(nomem, nostack)); }
    }
}

pub fn reboot() -> ! {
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
    let path = alloc::format!("bin/{}", prog);
    let data = match fs_find(&path) { Some(d) => d, None => { kprintln!("[INIT] /bin/{} not found; staying in the kernel shell", prog); return; } };
    let mut runs = 0u32;
    loop {
        runs += 1;
        kprintln!("[INIT] starting /bin/{} (caps {}){}", prog, caps_string(caps), if runs > 1 { " again" } else { "" });
        let pid = exec_with(intern(&prog), data, "", default_fds(), String::new(), caps);
        wait_pid(pid);
        sleep_ticks(20); // do not spin if the program dies immediately
    }
}
