#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

// Capabilities (M12). A process holds a bit set; each syscall that touches something sensitive requires a bit.
//   - no ambient root: there is no "uid 0"; the kernel shell hands out caps explicitly (`fg -c net,fs sh`)
//   - caps are inherited by fork/exec/spawn and can only be dropped (setcaps = intersect); exec never adds any
//   - profile (from /etc/security in the system image): strict = least privilege by default, compat = everything
// Denials are logged once per (process, capability): "[CAP] deny pid=.. prog=.. syscall=.. needs=..".

pub const CAP_NET: u32 = 1 << 0;      // network sockets, ping
pub const CAP_FS_WRITE: u32 = 1 << 1; // create/modify/delete files and directories
pub const CAP_SPAWN: u32 = 1 << 2;    // fork / exec / spawn processes
pub const CAP_SIGNAL: u32 = 1 << 3;   // signal or kill other processes
pub const CAP_SYNC: u32 = 1 << 4;     // write the persistent disk
pub const CAP_LOG: u32 = 1 << 5;       // read the kernel log (dmesg)
pub const CAP_POWER: u32 = 1 << 6;     // power off / reboot the machine
pub const CAP_MOUNT: u32 = 1 << 7;     // mount / unmount volumes
pub const CAP_ALL: u32 = 0xff;

pub static STRICT: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
pub fn is_strict() -> bool { STRICT.load(core::sync::atomic::Ordering::Relaxed) }

/// Capabilities given to programs started from the kernel shell when no `-c` list is given.
pub fn default_caps() -> u32 {
    if is_strict() { CAP_FS_WRITE | CAP_SPAWN | CAP_SIGNAL } else { CAP_ALL }
}

pub fn caps_init() {
    let strict = fs_find("etc/security").map_or(false, |d| d.starts_with(b"strict"));
    STRICT.store(strict, core::sync::atomic::Ordering::Relaxed);
    kprintln!("[SEC] profile {} (default caps {})", if strict { "strict" } else { "compat" }, caps_string(default_caps()));
}

pub fn caps_string(c: u32) -> alloc::string::String {
    let names = [(CAP_NET, "net"), (CAP_FS_WRITE, "fs"), (CAP_SPAWN, "spawn"), (CAP_SIGNAL, "signal"), (CAP_SYNC, "sync"), (CAP_LOG, "log"), (CAP_POWER, "power"), (CAP_MOUNT, "mount")];
    let v: alloc::vec::Vec<&str> = names.iter().filter(|(b, _)| c & b != 0).map(|(_, n)| *n).collect();
    if v.is_empty() { alloc::string::String::from("none") } else { v.join(",").into() }
}

/// Parse "net,fs,all,none" into a mask.
pub fn parse_caps(s: &str) -> Option<u32> {
    let mut m = 0;
    for t in s.split(',').map(|t| t.trim()).filter(|t| !t.is_empty()) {
        m |= match t {
            "net" => CAP_NET, "fs" => CAP_FS_WRITE, "spawn" => CAP_SPAWN, "signal" => CAP_SIGNAL, "sync" => CAP_SYNC, "log" => CAP_LOG, "power" => CAP_POWER, "mount" => CAP_MOUNT,
            "all" => CAP_ALL, "none" => 0, _ => return None,
        };
    }
    Some(m)
}

/// Capability a syscall needs (0 = unrestricted).
pub fn required_cap(nr: u64, a1: u64, a3: u64, me: usize) -> u32 {
    match nr {
        50..=57 => CAP_NET,
        20 if a3 != 0 => CAP_FS_WRITE,       // open for write/append
        26 | 27 | 31 => CAP_FS_WRITE,        // unlink / mkdir / rmdir
        10 | 14 | 18 | 19 => CAP_SPAWN,      // spawn / spawn2 / fork / exec
        15 if a1 as usize != me => CAP_SIGNAL,
        17 => CAP_SYNC,
        60 => CAP_LOG,
        62 | 63 => CAP_POWER,
        65 | 66 => CAP_MOUNT,
        _ => 0,
    }
}

/// Require `need` for the current process (audited once per capability). Kernel threads are trusted.
pub fn cap_require(need: u32, nr: u64) -> bool {
    unsafe {
        let me = current();
        let t = &mut tasks()[me];
        if t.cr3 == 0 || need == 0 || t.caps & need == need { return true; }
        if t.denied_logged & need != need {
            t.denied_logged |= need;
            kprintln!("[CAP] deny pid={} prog={} syscall={} needs={}", me, t.name, nr, caps_string(need));
            event(EV_CAP_DENY, me as u64, nr);
        }
        false
    }
}

/// Check + audit for a syscall entry. Returns true if allowed.
pub fn cap_check(nr: u64, a1: u64, a3: u64) -> bool {
    let me = current();
    cap_require(required_cap(nr, a1, a3, me), nr)
}

/// Capability needed to *use* an already-open descriptor (so dropping a cap also stops existing fds):
/// writing a file needs fs; any socket I/O needs net.
pub fn fd_cap_need(fd: &Fd, is_read: bool) -> u32 {
    match fd {
        Fd::File { write: true, .. } if !is_read => CAP_FS_WRITE,
        Fd::Fat { .. } if !is_read => CAP_FS_WRITE,
        Fd::Tcp(_) | Fd::Udp(_) => CAP_NET,
        _ => 0,
    }
}
