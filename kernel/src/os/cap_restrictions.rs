#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

// Week 29: Dynamic capability restrictions - UI feedback when capabilities are denied
// Gray out UI elements, show toast notifications for denied operations

#[derive(Clone, Copy, Debug)]
pub struct CapRestrictionEvent {
    pub pid: usize,
    pub cap_needed: u32,
    pub operation: &'static str,
    pub timestamp: u64,
}

pub struct CapRestrictionTracker {
    pub recent_events: [Option<CapRestrictionEvent>; 16],
    pub event_count: usize,
}

impl CapRestrictionTracker {
    pub fn new() -> Self {
        CapRestrictionTracker {
            recent_events: [None; 16],
            event_count: 0,
        }
    }

    pub fn record_event(&mut self, pid: usize, cap: u32, op: &'static str) {
        let idx = self.event_count % 16;
        self.recent_events[idx] = Some(CapRestrictionEvent {
            pid,
            cap_needed: cap,
            operation: op,
            timestamp: ticks(),
        });
        self.event_count += 1;
    }

    pub fn get_recent_for_process(&self, pid: usize) -> Option<CapRestrictionEvent> {
        for event in self.recent_events.iter().flatten() {
            if event.pid == pid {
                return Some(*event);
            }
        }
        None
    }

    pub fn should_show_toast(&self, pid: usize) -> bool {
        // Show toast if there's a recent event (last 50 ticks)
        if let Some(event) = self.get_recent_for_process(pid) {
            let age = ticks().wrapping_sub(event.timestamp);
            age < 50
        } else {
            false
        }
    }

    pub fn get_toast_text(&self, pid: usize) -> alloc::string::String {
        if let Some(event) = self.get_recent_for_process(pid) {
            let cap_name = match event.cap_needed {
                CAP_NET => "net",
                CAP_FS_WRITE => "fs",
                CAP_SPAWN => "spawn",
                CAP_SIGNAL => "signal",
                CAP_SYNC => "sync",
                CAP_LOG => "log",
                CAP_POWER => "power",
                CAP_MOUNT => "mount",
                _ => "unknown",
            };
            alloc::format!("Denied: {} requires {} capability", event.operation, cap_name)
        } else {
            alloc::string::String::new()
        }
    }
}

static CAP_TRACKER: SpinLock<CapRestrictionTracker> = SpinLock::new(CapRestrictionTracker {
    recent_events: [None; 16],
    event_count: 0,
});

pub fn cap_restrict_record(pid: usize, cap: u32, op: &'static str) {
    let mut tracker = CAP_TRACKER.lock();
    tracker.record_event(pid, cap, op);
}

pub fn cap_restrict_should_show_toast(pid: usize) -> bool {
    let tracker = CAP_TRACKER.lock();
    tracker.should_show_toast(pid)
}

pub fn cap_restrict_get_toast(pid: usize) -> alloc::string::String {
    let tracker = CAP_TRACKER.lock();
    tracker.get_toast_text(pid)
}

pub fn cap_is_enabled_for_process(pid: usize, cap: u32) -> bool {
    unsafe {
        let tasks = tasks();
        if pid < tasks.len() && tasks[pid].state != T_DEAD && tasks[pid].state != T_REAPED {
            tasks[pid].caps & cap == cap
        } else {
            false
        }
    }
}

pub fn widget_should_be_enabled(pid: usize, cap_required: u32) -> bool {
    cap_is_enabled_for_process(pid, cap_required)
}

pub fn widget_should_be_grayed(pid: usize, cap_required: u32) -> bool {
    !widget_should_be_enabled(pid, cap_required)
}

pub fn render_capability_indicator(fb: &mut Framebuffer, x: u32, y: u32, pid: usize, cap: u32) {
    if widget_should_be_enabled(pid, cap) {
        // Draw green indicator
        let indicator = "✓";
        unsafe {
            DEFAULT_FONT.draw_text(fb, x, y, indicator, Color::rgb(0x8d, 0xd2, 0x8a), Color::rgb(0x20, 0x20, 0x20));
        }
    } else {
        // Draw red X indicator
        let indicator = "✗";
        unsafe {
            DEFAULT_FONT.draw_text(fb, x, y, indicator, Color::rgb(0xff, 0x74, 0x68), Color::rgb(0x20, 0x20, 0x20));
        }
    }
}

pub fn render_toast_notification(fb: &mut Framebuffer, x: u32, y: u32, pid: usize) {
    if cap_restrict_should_show_toast(pid) {
        let toast_text = cap_restrict_get_toast(pid);
        unsafe {
            fb.fill_rect(x, y, 400, 40, Color::rgb(0x2a, 0x2a, 0x2a));
            fb.rect(x, y, 400, 40, Color::rgb(0xff, 0x74, 0x68));
            DEFAULT_FONT.draw_text(fb, x + 10, y + 15, &toast_text, Color::rgb(0xff, 0x74, 0x68), Color::rgb(0x2a, 0x2a, 0x2a));
        }
    }
}
