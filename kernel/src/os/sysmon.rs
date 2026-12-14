#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

pub struct SysMonitor {
    pub window_id: Option<WindowId>,
    pub focused_pid: Option<usize>,
}

impl SysMonitor {
    pub fn new() -> Self {
        SysMonitor {
            window_id: None,
            focused_pid: None,
        }
    }

    pub fn get_cpu_usage(&self) -> u32 {
        let (cpu_metrics, _, _, _) = activity_get_metrics();
        cpu_metrics.total_usage as u32
    }

    pub fn get_memory_used(&self) -> u32 {
        let (_, mem_metrics, _, _) = activity_get_metrics();
        if mem_metrics.total_kb > 0 {
            ((mem_metrics.used_kb * 100) / mem_metrics.total_kb) as u32
        } else {
            0
        }
    }

    pub fn get_core_usage(&self, core: usize) -> u32 {
        let (cpu_metrics, _, _, _) = activity_get_metrics();
        if core < 8 {
            cpu_metrics.core_usage[core] as u32
        } else {
            0
        }
    }

    pub fn set_focused_process(&mut self, pid: usize) {
        self.focused_pid = Some(pid);
        set_focused_process_caps(pid);
    }
}

static SYSMON: SpinLock<Option<SysMonitor>> = SpinLock::new(None);

pub fn sysmon_init() -> Option<WindowId> {
    let window_id = winmgr_create_window(
        alloc::string::String::from("System Monitor"),
        700,
        50,
        300,
        200,
    )?;

    let mut sm = SYSMON.lock();
    *sm = Some(SysMonitor::new());

    if let Some(s) = sm.as_mut() {
        s.window_id = Some(window_id);
    }

    Some(window_id)
}

pub fn sysmon_get<F, R>(f: F) -> R
where
    F: FnOnce(&SysMonitor) -> R,
    R: Default,
{
    let sm = SYSMON.lock();
    sm.as_ref().map_or(R::default(), f)
}

pub unsafe fn sysmon_render(fb: &mut Framebuffer) {
    // Update activity metrics before rendering
    activity_update();

    sysmon_get(|sm| {
        let mut y = 70u32;
        let (cpu_metrics, mem_metrics, disk_metrics, net_metrics) = activity_get_metrics();

        // CPU section
        let cpu_text = alloc::format!("CPU Total: {}%", cpu_metrics.total_usage);
        DEFAULT_FONT.draw_text(fb, 710, y, &cpu_text, Color::rgb(0x7e, 0xba, 0xe4), Color::rgb(0x20, 0x20, 0x20));
        y += 20;

        // Per-core CPU usage
        for core in 0..smp::cpus_online() as usize {
            let core_text = alloc::format!("  Core {}: {}%", core, cpu_metrics.core_usage[core]);
            DEFAULT_FONT.draw_text(fb, 710, y, &core_text, Color::WHITE, Color::rgb(0x20, 0x20, 0x20));
            y += 15;
        }
        y += 5;

        // Memory section
        let mem_text = alloc::format!("Memory: {}/{} KiB ({}%)",
            mem_metrics.used_kb, mem_metrics.total_kb,
            if mem_metrics.total_kb > 0 { (mem_metrics.used_kb * 100) / mem_metrics.total_kb } else { 0 }
        );
        DEFAULT_FONT.draw_text(fb, 710, y, &mem_text, Color::rgb(0x8d, 0xd2, 0x8a), Color::rgb(0x20, 0x20, 0x20));
        y += 20;

        // Disk I/O section
        let disk_text = alloc::format!("Disk I/O: R {} B/s W {} B/s", disk_metrics.read_bps, disk_metrics.write_bps);
        DEFAULT_FONT.draw_text(fb, 710, y, &disk_text, Color::rgb(0x6f, 0xd2, 0xc6), Color::rgb(0x20, 0x20, 0x20));
        y += 20;

        // Network section
        let net_text = alloc::format!("Network: ↑ {} B/s ↓ {} B/s", net_metrics.upload_bps, net_metrics.download_bps);
        DEFAULT_FONT.draw_text(fb, 710, y, &net_text, Color::rgb(0xb9, 0xa0, 0xf5), Color::rgb(0x20, 0x20, 0x20));
        y += 20;

        // Uptime
        let uptime = ticks() / 100;
        let uptime_text = alloc::format!("Uptime: {}s", uptime);
        DEFAULT_FONT.draw_text(fb, 710, y, &uptime_text, Color::WHITE, Color::rgb(0x20, 0x20, 0x20));
        y += 20;

        // Task count
        let tasks = tasks();
        let live_tasks = tasks.iter().filter(|t| t.state != 1 && t.state != 2).count();
        let tasks_text = alloc::format!("Tasks: {} live", live_tasks);
        DEFAULT_FONT.draw_text(fb, 710, y, &tasks_text, Color::WHITE, Color::rgb(0x20, 0x20, 0x20));
        y += 20;

        // Capability chips for focused process
        y += 10;
        if let Some(caps) = get_focused_process_caps() {
            let caps_title = "Focused Process Capabilities:";
            DEFAULT_FONT.draw_text(fb, 710, y, caps_title, Color::rgb(0xff, 0x9f, 0x1f), Color::rgb(0x20, 0x20, 0x20));
            y += 15;

            let enabled = caps.get_enabled_chips();
            let mut chips_text = alloc::string::String::from("Allowed: ");
            if enabled.is_empty() {
                chips_text.push_str("(none)");
            } else {
                for (i, chip) in enabled.iter().enumerate() {
                    if i > 0 { chips_text.push_str(", "); }
                    chips_text.push_str(chip.name);
                }
            }
            DEFAULT_FONT.draw_text(fb, 710, y, &chips_text, Color::rgb(0x8d, 0xd2, 0x8a), Color::rgb(0x20, 0x20, 0x20));
            y += 15;

            let denied = caps.get_denied_chips();
            if !denied.is_empty() {
                let mut denied_text = alloc::string::String::from("Restricted: ");
                for (i, chip) in denied.iter().enumerate() {
                    if i > 0 { denied_text.push_str(", "); }
                    denied_text.push_str(chip.name);
                }
                DEFAULT_FONT.draw_text(fb, 710, y, &denied_text, Color::rgb(0xff, 0x74, 0x68), Color::rgb(0x20, 0x20, 0x20));
            }
        }
    });
}

pub extern "C" fn sysmon_main() {
    if sysmon_init().is_none() {
        return;
    }

    loop {
        sleep_ticks(10);
    }
}
