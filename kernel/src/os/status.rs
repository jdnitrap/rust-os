#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;
use alloc::string::String;

// Observability: one place that describes the running system (kernel shell `status`, user `status`, ready banner).

fn etc_line(name: &str, default: &str) -> String {
    match fs_find(name) {
        Some(d) => String::from(core::str::from_utf8(d).unwrap_or(default).trim()),
        None => String::from(default),
    }
}

pub fn generation() -> String { etc_line("etc/generation", "dev") }
pub fn hostname() -> String { etc_line("etc/hostname", "rustos") }

pub fn status_string() -> String {
    let (y, mo, d, h, mi, se) = civil_from_unix(unix_time());
    let (live, total) = {
        let f = irq_save();
        let t = { tasks() };
        let r = (t.iter().filter(|x| x.state == T_READY || x.state == T_SLEEP).count(), t.len());
        irq_restore(f);
        r
    };
    let disk = if blk_present() { alloc::format!("virtio-blk {} KiB", blk_sectors() / 2) } else { String::from("none") };
    alloc::format!(
        "RustOS v0.1.0  host={} generation={} profile={}\n\
         uptime: {} s   time: {:04}-{:02}-{:02} {:02}:{:02}:{:02} UTC\n\
         memory: {} KiB usable, heap {} B used / {} B free, frames {} allocated / {} free\n\
         tasks: {} live, {} slots ever used   irqs: timer={} kbd={} serial={} other={}\n\
         net: {}\n\
         disk: {}   files: {}   autosyncs: {} (failed {})   events recorded: {}\n",
        hostname(), generation(), if is_strict() { "strict" } else { "compat" },
        ticks() / 100, y, mo, d, h, mi, se,
        unsafe { TOTAL_RAM } / 1024, unsafe { HEAP_USED }, heap_free_bytes(), unsafe { FRAMES_ALLOCATED },
        frames_free(),
        live, total, irq_counts()[0], irq_counts()[1], irq_counts()[2], irq_counts()[3], netinfo_string(), disk, vfs_list().len(), AUTOSYNCS.load(core::sync::atomic::Ordering::Relaxed), AUTOSYNC_FAILS.load(core::sync::atomic::Ordering::Relaxed), event_count(),
    )
}

/// The mount table, one line per mount.
pub fn mounts_string() -> String {
    let mut s = String::new();
    s.push_str("/            initrd (tar)   ro\n");
    s.push_str("/home        tmpfs          rw  persisted\n/state       tmpfs          rw  persisted\n/tmp         tmpfs          rw  volatile\n");
    if fat_mounted() { s.push_str(&alloc::format!("/{:<11} {} (disk {})   {}\n", MOUNT_POINT, fat_kind_name(), fat_dev(), if fat_is_rw() { "rw  not journaled" } else { "ro" })); }
    s
}

pub fn ready_banner() {
    kprintln!("[READY] {} generation {} profile {} -- type 'help' (kernel shell) or 'fg sh' (user shell)",
        hostname(), generation(), if is_strict() { "strict" } else { "compat" });
}
