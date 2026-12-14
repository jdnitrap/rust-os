#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

// Week 29: Enhanced Status App - Activity graphs + Capability chips
// Real-time transparency into system state and focused process permissions

pub struct StatusApp {
    pub window_id: Option<WindowId>,
    pub focused_pid: Option<usize>,
    pub update_interval: u64,
    pub last_update: u64,
}

impl StatusApp {
    pub fn new() -> Self {
        StatusApp {
            window_id: None,
            focused_pid: None,
            update_interval: 10,  // Update every ~100ms (10 ticks at 100Hz)
            last_update: 0,
        }
    }

    pub fn should_update(&self) -> bool {
        let now = ticks();
        now.wrapping_sub(self.last_update) >= self.update_interval
    }

    pub fn set_last_update(&mut self) {
        self.last_update = ticks();
    }

    pub fn set_focused_process(&mut self, pid: usize) {
        self.focused_pid = Some(pid);
        set_focused_process_caps(pid);
    }

    pub fn render_title(&self, fb: &mut Framebuffer, x: u32, y: u32) {
        unsafe {
            let title = "System Status - Activity & Capabilities";
            DEFAULT_FONT.draw_text(
                fb, x, y, title,
                Color::rgb(0x7e, 0xba, 0xe4),
                Color::rgb(0x20, 0x20, 0x20)
            );
        }
    }

    pub fn render_cpu_metrics(&self, fb: &mut Framebuffer, mut x: u32, mut y: u32) {
        unsafe {
            let (cpu_metrics, _, _, _) = activity_get_metrics();

            DEFAULT_FONT.draw_text(
                fb, x, y, "CPU Metrics:",
                Color::rgb(0x7e, 0xba, 0xe4),
                Color::rgb(0x20, 0x20, 0x20)
            );
            y += 16;

            let total_text = alloc::format!("  Total Usage: {}%", cpu_metrics.total_usage);
            DEFAULT_FONT.draw_text(fb, x, y, &total_text, Color::WHITE, Color::rgb(0x20, 0x20, 0x20));
            y += 14;

            for core in 0..smp::cpus_online() as usize {
                let core_text = alloc::format!("    Core {}: {}%", core, cpu_metrics.core_usage[core]);
                DEFAULT_FONT.draw_text(fb, x, y, &core_text, Color::rgb(0x8d, 0xd2, 0x8a), Color::rgb(0x20, 0x20, 0x20));
                y += 12;
            }
        }
    }

    pub fn render_memory_metrics(&self, fb: &mut Framebuffer, mut x: u32, mut y: u32) {
        unsafe {
            let (_, mem_metrics, _, _) = activity_get_metrics();

            DEFAULT_FONT.draw_text(
                fb, x, y, "Memory Metrics:",
                Color::rgb(0x8d, 0xd2, 0x8a),
                Color::rgb(0x20, 0x20, 0x20)
            );
            y += 16;

            let used_pct = if mem_metrics.total_kb > 0 {
                (mem_metrics.used_kb * 100) / mem_metrics.total_kb
            } else {
                0
            };

            let mem_text = alloc::format!(
                "  Used: {} / {} KiB ({}%)",
                mem_metrics.used_kb, mem_metrics.total_kb, used_pct
            );
            DEFAULT_FONT.draw_text(fb, x, y, &mem_text, Color::WHITE, Color::rgb(0x20, 0x20, 0x20));
            y += 14;

            let avail_text = alloc::format!("  Available: {} KiB", mem_metrics.available_kb);
            DEFAULT_FONT.draw_text(fb, x, y, &avail_text, Color::rgb(0x6f, 0xd2, 0xc6), Color::rgb(0x20, 0x20, 0x20));
        }
    }

    pub fn render_capability_chips(&self, fb: &mut Framebuffer, mut x: u32, mut y: u32) {
        unsafe {
            DEFAULT_FONT.draw_text(
                fb, x, y, "Focused Process Capabilities:",
                Color::rgb(0xff, 0x9f, 0x1f),
                Color::rgb(0x20, 0x20, 0x20)
            );
            y += 16;

            if let Some(caps) = get_focused_process_caps() {
                let proc_text = alloc::format!("Process {} ({})", caps.pid, caps.prog_name);
                DEFAULT_FONT.draw_text(fb, x, y, &proc_text, Color::rgb(0xb9, 0xa0, 0xf5), Color::rgb(0x20, 0x20, 0x20));
                y += 14;

                let enabled = caps.get_enabled_chips();
                let mut enabled_text = alloc::string::String::from("  Allowed: ");
                if enabled.is_empty() {
                    enabled_text.push_str("(none)");
                } else {
                    for (i, chip) in enabled.iter().enumerate() {
                        if i > 0 { enabled_text.push_str(", "); }
                        enabled_text.push_str(chip.name);
                    }
                }
                DEFAULT_FONT.draw_text(fb, x, y, &enabled_text, Color::rgb(0x8d, 0xd2, 0x8a), Color::rgb(0x20, 0x20, 0x20));
                y += 14;

                let denied = caps.get_denied_chips();
                if !denied.is_empty() {
                    let mut denied_text = alloc::string::String::from("  Restricted: ");
                    for (i, chip) in denied.iter().enumerate() {
                        if i > 0 { denied_text.push_str(", "); }
                        denied_text.push_str(chip.name);
                    }
                    DEFAULT_FONT.draw_text(fb, x, y, &denied_text, Color::rgb(0xff, 0x74, 0x68), Color::rgb(0x20, 0x20, 0x20));
                }
            } else {
                DEFAULT_FONT.draw_text(fb, x, y, "  No process focused", Color::rgb(0xc0, 0xc0, 0xc0), Color::rgb(0x20, 0x20, 0x20));
            }
        }
    }

    pub fn render_all(&self, fb: &mut Framebuffer) {
        unsafe {
            // Update metrics before rendering
            activity_update();

            let mut y = 70u32;
            let x = 20u32;

            self.render_title(fb, x, y);
            y += 20;

            self.render_cpu_metrics(fb, x, y);
            y += 100;

            self.render_memory_metrics(fb, x, y);
            y += 70;

            self.render_capability_chips(fb, x, y);
        }
    }
}

static STATUS_APP: SpinLock<Option<StatusApp>> = SpinLock::new(None);

pub fn status_app_init() -> Option<WindowId> {
    let window_id = winmgr_create_window(
        alloc::string::String::from("System Status"),
        50,
        50,
        400,
        350,
    )?;

    let mut status = STATUS_APP.lock();
    let mut app = StatusApp::new();
    app.window_id = Some(window_id);
    *status = Some(app);

    Some(window_id)
}

pub fn status_app_set_focused(pid: usize) {
    let mut status = STATUS_APP.lock();
    if let Some(ref mut app) = *status {
        app.set_focused_process(pid);
    }
}

pub unsafe fn status_app_render(fb: &mut Framebuffer) {
    let mut status = STATUS_APP.lock();
    if let Some(ref mut app) = *status {
        if app.should_update() {
            app.set_last_update();
            app.render_all(fb);
        }
    }
}

pub extern "C" fn status_app_main() {
    if status_app_init().is_none() {
        return;
    }

    loop {
        sleep_ticks(10);
    }
}
