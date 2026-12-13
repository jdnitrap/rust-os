#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

pub struct Settings {
    pub window_id: Option<WindowId>,
    pub theme: u8,  // 0=dark, 1=light
    pub volume: u8, // 0-100
    pub brightness: u8, // 0-100
    pub selected_option: usize,
}

impl Settings {
    pub fn new() -> Self {
        Settings {
            window_id: None,
            theme: 0,
            volume: 80,
            brightness: 100,
            selected_option: 0,
        }
    }

    pub fn prev_option(&mut self) {
        if self.selected_option > 0 {
            self.selected_option -= 1;
        }
    }

    pub fn next_option(&mut self) {
        if self.selected_option < 2 {
            self.selected_option += 1;
        }
    }

    pub fn adjust_value(&mut self, increase: bool) {
        match self.selected_option {
            0 => {
                self.theme = if self.theme == 0 { 1 } else { 0 };
            }
            1 => {
                if increase && self.volume < 100 {
                    self.volume += 5;
                } else if !increase && self.volume > 0 {
                    self.volume -= 5;
                }
            }
            2 => {
                if increase && self.brightness < 100 {
                    self.brightness += 5;
                } else if !increase && self.brightness > 0 {
                    self.brightness -= 5;
                }
            }
            _ => {}
        }
    }
}

static SETTINGS: SpinLock<Option<Settings>> = SpinLock::new(None);

pub fn settings_init() -> Option<WindowId> {
    let window_id = winmgr_create_window(
        alloc::string::String::from("Settings"),
        400,
        300,
        400,
        280,
    )?;

    let mut s = SETTINGS.lock();
    *s = Some(Settings::new());

    if let Some(settings) = s.as_mut() {
        settings.window_id = Some(window_id);
    }

    Some(window_id)
}

pub fn settings_mut<F, R>(f: F) -> R
where
    F: FnOnce(&mut Settings) -> R,
    R: Default,
{
    let mut s = SETTINGS.lock();
    s.as_mut().map_or(R::default(), f)
}

pub fn settings_get<F, R>(f: F) -> R
where
    F: FnOnce(&Settings) -> R,
    R: Default,
{
    let s = SETTINGS.lock();
    s.as_ref().map_or(R::default(), f)
}

pub unsafe fn settings_render(fb: &mut Framebuffer) {
    settings_get(|sets| {
        let mut y = 320u32;

        // Theme option
        let theme_text = alloc::format!(
            "Theme: {}",
            if sets.theme == 0 { "Dark" } else { "Light" }
        );
        let (fg, bg) = if sets.selected_option == 0 {
            (Color::WHITE, Color::rgb(0x20, 0x60, 0xc0))
        } else {
            (Color::BLACK, Color::rgb(0xf0, 0xf0, 0xf0))
        };
        DEFAULT_FONT.draw_text(fb, 410, y, &theme_text, fg, bg);
        y += 20;

        // Volume option
        let vol_text = alloc::format!("Volume: {}%", sets.volume);
        let (fg, bg) = if sets.selected_option == 1 {
            (Color::WHITE, Color::rgb(0x20, 0x60, 0xc0))
        } else {
            (Color::BLACK, Color::rgb(0xf0, 0xf0, 0xf0))
        };
        DEFAULT_FONT.draw_text(fb, 410, y, &vol_text, fg, bg);
        y += 20;

        // Brightness option
        let bright_text = alloc::format!("Brightness: {}%", sets.brightness);
        let (fg, bg) = if sets.selected_option == 2 {
            (Color::WHITE, Color::rgb(0x20, 0x60, 0xc0))
        } else {
            (Color::BLACK, Color::rgb(0xf0, 0xf0, 0xf0))
        };
        DEFAULT_FONT.draw_text(fb, 410, y, &bright_text, fg, bg);
        y += 20;

        // Help
        let help = "arrow keys: select, +/-: adjust";
        DEFAULT_FONT.draw_text(fb, 410, y + 20, help, Color::rgb(0x80, 0x80, 0x80), Color::rgb(0xf0, 0xf0, 0xf0));
    });
}

pub extern "C" fn settings_main() {
    if settings_init().is_none() {
        return;
    }

    loop {
        if let Some(event) = input_poll() {
            match event {
                InputEvent::KeyPress { ch, .. } => {
                    match ch {
                        b'k' => settings_mut(|s| s.prev_option()),
                        b'j' => settings_mut(|s| s.next_option()),
                        b'+' | b'=' => settings_mut(|s| s.adjust_value(true)),
                        b'-' => settings_mut(|s| s.adjust_value(false)),
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        sleep_ticks(1);
    }
}
