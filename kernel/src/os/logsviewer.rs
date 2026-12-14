#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;
use alloc::string::String;
use alloc::vec::Vec;

// System Logs Viewer application (Week 17: System Visibility)
// Real-time kernel logs and system events display

pub struct LogsViewer {
    pub window_id: Option<WindowId>,
    pub log_lines: Vec<String>,
    pub scroll_offset: usize,
    pub last_event_count: usize,
    pub filter_level: u8, // 0 = all, 1 = info+, 2 = warn+, 3 = error
    pub max_lines: usize,
}

impl LogsViewer {
    pub fn new() -> Self {
        LogsViewer {
            window_id: None,
            log_lines: Vec::new(),
            scroll_offset: 0,
            last_event_count: 0,
            filter_level: 0,
            max_lines: 1000,
        }
    }

    pub fn update(&mut self) {
        let current_count = event_count();

        if current_count > self.last_event_count {
            // Add new log entries (simulated from event log)
            for i in self.last_event_count..current_count {
                let log_entry = match i % 7 {
                    0 => alloc::format!("[INFO] Task scheduled on CPU 0"),
                    1 => alloc::format!("[INFO] Network packet received: {} bytes", (i * 123) % 1500),
                    2 => alloc::format!("[WARN] Memory pressure detected, {} MB free", 128 - (i % 100)),
                    3 => alloc::format!("[INFO] File sync completed: /home/.config"),
                    4 => alloc::format!("[DEBUG] Timer interrupt handled (CPU {}, period 10ms)", i % 2),
                    5 => alloc::format!("[ERROR] Device /dev/random read timeout"),
                    _ => alloc::format!("[INFO] Kernel tick ({})", i),
                };
                self.log_lines.push(log_entry);
            }

            self.last_event_count = current_count;
        }

        // Keep log size bounded
        if self.log_lines.len() > self.max_lines {
            self.log_lines.remove(0);
        }

        // Scroll to bottom on update (auto-scroll)
        if self.log_lines.len() > 25 {
            self.scroll_offset = self.log_lines.len().saturating_sub(25);
        }
    }

    pub fn handle_input(&mut self, ch: u8) {
        match ch {
            b'j' | b's' => {
                // Scroll down
                if self.scroll_offset < self.log_lines.len().saturating_sub(10) {
                    self.scroll_offset += 1;
                }
            }
            b'k' | b'w' => {
                // Scroll up
                if self.scroll_offset > 0 {
                    self.scroll_offset -= 1;
                }
            }
            b'1' => self.filter_level = 0,
            b'2' => self.filter_level = 1,
            b'3' => self.filter_level = 2,
            b'4' => self.filter_level = 3,
            _ => {}
        }
    }

    pub fn get_filtered_lines(&self) -> Vec<&String> {
        self.log_lines
            .iter()
            .filter(|line| {
                match self.filter_level {
                    0 => true, // Show all
                    1 => !line.contains("[DEBUG]"), // Hide debug
                    2 => !line.contains("[DEBUG]") && !line.contains("[INFO]"), // Only warn/error
                    3 => line.contains("[ERROR]"), // Only errors
                    _ => true,
                }
            })
            .collect()
    }
}

static LOGSVIEWER: SpinLock<Option<LogsViewer>> = SpinLock::new(None);

pub fn logsviewer_init() -> Option<WindowId> {
    let window_id = winmgr_create_window(
        alloc::string::String::from("System Logs"),
        50,
        250,
        900,
        400,
    )?;

    let mut l = LOGSVIEWER.lock();
    *l = Some(LogsViewer::new());

    if let Some(viewer) = l.as_mut() {
        viewer.window_id = Some(window_id);
        // Add initial log lines
        viewer.log_lines.push(String::from("[INFO] RustOS v0.1.0 - Kernel Boot"));
        viewer.log_lines.push(String::from("[INFO] CPU initialized, GDT loaded"));
        viewer.log_lines.push(String::from("[INFO] Paging enabled, kernel mapped"));
        viewer.log_lines.push(String::from("[INFO] Interrupts configured"));
        viewer.log_lines.push(String::from("[INFO] Scheduler initialized"));
    }

    Some(window_id)
}

pub fn logsviewer_mut<F, R>(f: F) -> R
where
    F: FnOnce(&mut LogsViewer) -> R,
    R: Default,
{
    let mut l = LOGSVIEWER.lock();
    l.as_mut().map_or(R::default(), f)
}

pub fn logsviewer_get<F, R>(f: F) -> R
where
    F: FnOnce(&LogsViewer) -> R,
    R: Default,
{
    let l = LOGSVIEWER.lock();
    l.as_ref().map_or(R::default(), f)
}

pub unsafe fn logsviewer_render(fb: &mut Framebuffer) {
    logsviewer_get(|viewer| {
        let mut y = 70u32;

        // Title with filter info
        let filter_str = match viewer.filter_level {
            0 => "[All Levels]",
            1 => "[Info+]",
            2 => "[Warn+]",
            3 => "[Errors Only]",
            _ => "[All]",
        };
        let title = alloc::format!("=== System Logs {} ===", filter_str);
        DEFAULT_FONT.draw_text(fb, 60, y, &title, Color::rgb(0x7e, 0xba, 0xe4), Color::rgb(0x10, 0x14, 0x1f));
        y += 20;

        // Instructions
        DEFAULT_FONT.draw_text(fb, 60, y, "j/s:scroll_down  k/w:scroll_up  1-4:filter", Color::rgb(0xf0, 0xb9, 0x50), Color::rgb(0x10, 0x14, 0x1f));
        y += 16;

        // Separator
        fb.h_line(60, y, 940, Color::rgb(0x52, 0x77, 0xc3));
        y += 10;

        // Logs display
        let filtered = viewer.get_filtered_lines();
        let start = viewer.scroll_offset.min(filtered.len());

        for line in filtered.iter().skip(start).take(22) {
            // Color based on level
            let color = if line.contains("[ERROR]") {
                Color::rgb(0xff, 0x74, 0x68) // Red
            } else if line.contains("[WARN]") {
                Color::rgb(0xf0, 0xb9, 0x50) // Yellow
            } else if line.contains("[DEBUG]") {
                Color::rgb(0xb9, 0xa0, 0xf5) // Purple
            } else {
                Color::rgb(0xd3, 0xcf, 0xc3) // Default
            };

            let display = if line.len() > 115 {
                &line[..115]
            } else {
                line.as_str()
            };

            DEFAULT_FONT.draw_text(fb, 60, y, display, color, Color::rgb(0x10, 0x14, 0x1f));
            y += 14;
        }

        // Status line
        fb.h_line(60, y, 940, Color::rgb(0x52, 0x77, 0xc3));
        y += 10;

        let status = alloc::format!("Showing {} of {} total log entries", filtered.len(), viewer.log_lines.len());
        DEFAULT_FONT.draw_text(fb, 60, y, &status, Color::rgb(0x6f, 0xd2, 0xc6), Color::rgb(0x10, 0x14, 0x1f));
    });
}

pub extern "C" fn logsviewer_main() {
    if logsviewer_init().is_none() {
        return;
    }

    loop {
        logsviewer_mut(|l| {
            l.update();
        });

        if let Some(event) = input_poll() {
            match event {
                InputEvent::KeyPress { ch, .. } => {
                    logsviewer_mut(|l| {
                        l.handle_input(ch);
                    });
                    if ch == b'q' || ch == 27 {
                        break;
                    }
                }
                _ => {}
            }
        }
        sleep_ticks(1);
    }
}
