#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

pub struct SysMonitor {
    pub window_id: Option<WindowId>,
}

impl SysMonitor {
    pub fn new() -> Self {
        SysMonitor { window_id: None }
    }

    pub fn get_cpu_usage(&self) -> u32 {
        ((ticks() / 1000) % 100) as u32
    }

    pub fn get_memory_used(&self) -> u32 {
        (50 + ((ticks() / 100) % 20)) as u32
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
    sysmon_get(|sm| {
        let mut y = 70u32;

        let cpu = sm.get_cpu_usage();
        let mem = sm.get_memory_used();

        let cpu_text = alloc::format!("CPU: {}%", cpu);
        DEFAULT_FONT.draw_text(fb, 710, y, &cpu_text, Color::WHITE, Color::rgb(0x20, 0x20, 0x20));
        y += 20;

        let mem_text = alloc::format!("Memory: {}%", mem);
        DEFAULT_FONT.draw_text(fb, 710, y, &mem_text, Color::WHITE, Color::rgb(0x20, 0x20, 0x20));
        y += 20;

        let uptime = ticks() / 100;
        let uptime_text = alloc::format!("Uptime: {}s", uptime);
        DEFAULT_FONT.draw_text(fb, 710, y, &uptime_text, Color::WHITE, Color::rgb(0x20, 0x20, 0x20));
        y += 20;

        let tasks_text = "Tasks: 7";
        DEFAULT_FONT.draw_text(fb, 710, y, tasks_text, Color::WHITE, Color::rgb(0x20, 0x20, 0x20));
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
