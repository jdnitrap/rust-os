#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

// Week 29: Capability Chips - visual representation of process capabilities
// Shows what operations a focused app is allowed/denied to perform

#[derive(Clone, Copy, Debug)]
pub struct CapChip {
    pub cap: u32,
    pub name: &'static str,
    pub icon: char,
    pub description: &'static str,
}

impl CapChip {
    pub fn all() -> [CapChip; 8] {
        [
            CapChip {
                cap: CAP_NET,
                name: "net",
                icon: '🌐',
                description: "Network I/O, sockets, DNS",
            },
            CapChip {
                cap: CAP_FS_WRITE,
                name: "fs",
                icon: '📁',
                description: "Read/write files, modify filesystem",
            },
            CapChip {
                cap: CAP_SPAWN,
                name: "spawn",
                icon: '🚀',
                description: "Create processes, fork, exec",
            },
            CapChip {
                cap: CAP_SIGNAL,
                name: "signal",
                icon: '⚡',
                description: "Send signals to other processes",
            },
            CapChip {
                cap: CAP_SYNC,
                name: "sync",
                icon: '💾',
                description: "Write to persistent disk storage",
            },
            CapChip {
                cap: CAP_LOG,
                name: "log",
                icon: '📋',
                description: "Read kernel and system logs",
            },
            CapChip {
                cap: CAP_POWER,
                name: "power",
                icon: '🔌',
                description: "Reboot or power off system",
            },
            CapChip {
                cap: CAP_MOUNT,
                name: "mount",
                icon: '🔧',
                description: "Mount and unmount filesystems",
            },
        ]
    }
}

#[derive(Clone)]
pub struct ProcessCapabilities {
    pub pid: usize,
    pub prog_name: alloc::string::String,
    pub caps_mask: u32,
    pub denied_once: u32,  // Capabilities that have been denied at least once
}

impl ProcessCapabilities {
    pub fn new(pid: usize, prog: &str, caps: u32) -> Self {
        ProcessCapabilities {
            pid,
            prog_name: alloc::string::String::from(prog),
            caps_mask: caps,
            denied_once: 0,
        }
    }

    pub fn has_cap(&self, cap: u32) -> bool {
        self.caps_mask & cap == cap
    }

    pub fn get_enabled_chips(&self) -> alloc::vec::Vec<CapChip> {
        let mut v = alloc::vec::Vec::new();
        for chip in CapChip::all() {
            if self.has_cap(chip.cap) {
                v.push(chip);
            }
        }
        v
    }

    pub fn get_denied_chips(&self) -> alloc::vec::Vec<CapChip> {
        let mut v = alloc::vec::Vec::new();
        for chip in CapChip::all() {
            if !self.has_cap(chip.cap) {
                v.push(chip);
            }
        }
        v
    }

    pub fn format_chips(&self) -> alloc::string::String {
        let mut s = alloc::string::String::new();
        s.push_str(&alloc::format!("Process {} ({}):\n", self.pid, self.prog_name));
        s.push_str("Allowed: ");

        let enabled = self.get_enabled_chips();
        if enabled.is_empty() {
            s.push_str("(none)");
        } else {
            for (i, chip) in enabled.iter().enumerate() {
                if i > 0 { s.push_str(" | "); }
                s.push_str(&alloc::format!("{} {}", chip.icon, chip.name));
            }
        }
        s.push_str("\n");

        // Show denied capabilities if any
        let denied = self.get_denied_chips();
        if !denied.is_empty() {
            s.push_str("Restricted: ");
            for (i, chip) in denied.iter().enumerate() {
                if i > 0 { s.push_str(" | "); }
                s.push_str(&alloc::format!("{} {}", chip.icon, chip.name));
            }
            s.push_str("\n");
        }

        s
    }
}

static FOCUSED_PROCESS_CAPS: SpinLock<Option<ProcessCapabilities>> = SpinLock::new(None);

pub fn set_focused_process_caps(pid: usize) {
    let mut caps_lock = FOCUSED_PROCESS_CAPS.lock();
    let tasks = tasks();
    if pid < tasks.len() && tasks[pid].state != T_DEAD && tasks[pid].state != T_REAPED {
        let t = &tasks[pid];
        *caps_lock = Some(ProcessCapabilities::new(
            pid,
            t.name,
            t.caps,
        ));
    } else {
        *caps_lock = None;
    }
}

pub fn get_focused_process_caps() -> Option<ProcessCapabilities> {
    let caps_lock = FOCUSED_PROCESS_CAPS.lock();
    caps_lock.clone()
}

pub fn format_focused_caps() -> alloc::string::String {
    let caps_lock = FOCUSED_PROCESS_CAPS.lock();
    match caps_lock.as_ref() {
        Some(pc) => pc.format_chips(),
        None => alloc::string::String::from("No focused process"),
    }
}
