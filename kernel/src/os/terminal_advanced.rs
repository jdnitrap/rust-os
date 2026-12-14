#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

// Week 32: Terminal Enhancements
// Themes, font sizes, URL detection, copy/paste optimization

#[derive(Clone, Copy, Debug)]
pub enum TerminalTheme {
    Default,  // Green on black (classic)
    Solarized, // Solarized dark
    Dracula,   // Dracula theme
    Github,    // GitHub light theme
}

pub struct TerminalSettings {
    pub theme: TerminalTheme,
    pub font_size: u32,  // 10, 12, 14 pixels
    pub cursor_blink: bool,
    pub copy_on_select: bool,
    pub url_detection: bool,
}

impl TerminalSettings {
    pub fn new() -> Self {
        TerminalSettings {
            theme: TerminalTheme::Default,
            font_size: 12,
            cursor_blink: true,
            copy_on_select: false,
            url_detection: true,
        }
    }

    pub fn get_colors(&self) -> (Color, Color) {
        // Returns (foreground, background)
        match self.theme {
            TerminalTheme::Default => (Color::rgb(0x00, 0xff, 0x00), Color::rgb(0x00, 0x00, 0x00)),
            TerminalTheme::Solarized => (Color::rgb(0x83, 0x94, 0x96), Color::rgb(0x00, 0x2b, 0x36)),
            TerminalTheme::Dracula => (Color::rgb(0xf8, 0xf8, 0xf2), Color::rgb(0x28, 0x2a, 0x36)),
            TerminalTheme::Github => (Color::rgb(0x24, 0x29, 0x2e), Color::rgb(0xff, 0xff, 0xff)),
        }
    }
}

pub struct TerminalTab {
    pub title: alloc::string::String,
    pub pid: usize,
    pub is_active: bool,
}

impl TerminalTab {
    pub fn new(pid: usize) -> Self {
        let title = alloc::format!("Terminal {}", pid);
        TerminalTab {
            title,
            pid,
            is_active: false,
        }
    }
}

pub struct MultiTabTerminal {
    pub tabs: alloc::vec::Vec<TerminalTab>,
    pub active_tab: usize,
    pub settings: TerminalSettings,
}

impl MultiTabTerminal {
    pub fn new() -> Self {
        let mut tabs = alloc::vec::Vec::new();
        let first_tab = TerminalTab::new(1);
        tabs.push(first_tab);

        MultiTabTerminal {
            tabs,
            active_tab: 0,
            settings: TerminalSettings::new(),
        }
    }

    pub fn new_tab(&mut self, pid: usize) {
        self.tabs.push(TerminalTab::new(pid));
        self.active_tab = self.tabs.len() - 1;
    }

    pub fn close_tab(&mut self, idx: usize) {
        if idx < self.tabs.len() {
            self.tabs.remove(idx);
            if self.active_tab >= self.tabs.len() && self.active_tab > 0 {
                self.active_tab -= 1;
            }
        }
    }

    pub fn switch_tab(&mut self, idx: usize) {
        if idx < self.tabs.len() {
            self.active_tab = idx;
        }
    }

    pub fn get_active_tab_pid(&self) -> usize {
        if self.active_tab < self.tabs.len() {
            self.tabs[self.active_tab].pid
        } else {
            0
        }
    }

    pub fn set_theme(&mut self, theme: TerminalTheme) {
        self.settings.theme = theme;
    }

    pub fn set_font_size(&mut self, size: u32) {
        if matches!(size, 10 | 12 | 14) {
            self.settings.font_size = size;
        }
    }
}

// URL detection in terminal output
pub struct UrlInTerminal {
    pub url: alloc::string::String,
    pub line: u32,
    pub col: u32,
}

pub fn detect_urls_in_line(line: &str) -> alloc::vec::Vec<UrlInTerminal> {
    let mut urls = alloc::vec::Vec::new();

    // Simple URL detection: look for http://, https://, ftp://
    let prefixes = ["http://", "https://", "ftp://"];

    for prefix in &prefixes {
        if let Some(start) = line.find(prefix) {
            // Find end of URL (space, tab, or end of line)
            let rest = &line[start..];
            let mut end = rest.len();
            for (i, c) in rest.chars().enumerate() {
                if c == ' ' || c == '\t' || c == '\n' {
                    end = i;
                    break;
                }
            }

            let url = alloc::string::String::from(&rest[..end]);
            urls.push(UrlInTerminal {
                url,
                line: 0,
                col: start as u32,
            });
        }
    }

    urls
}

// Copy-on-select optimization
pub struct SelectionBuffer {
    pub text: alloc::string::String,
    pub selected: bool,
}

impl SelectionBuffer {
    pub fn new() -> Self {
        SelectionBuffer {
            text: alloc::string::String::new(),
            selected: false,
        }
    }

    pub fn start_selection(&mut self) {
        self.text.clear();
        self.selected = true;
    }

    pub fn end_selection(&mut self, copy_to_clipboard: bool) {
        self.selected = false;
        if copy_to_clipboard && !self.text.is_empty() {
            // Copy to clipboard (would call clipboard module)
        }
    }

    pub fn add_to_selection(&mut self, text: &str) {
        self.text.push_str(text);
    }

    pub fn get_selection(&self) -> &str {
        &self.text
    }
}

pub static AVAILABLE_THEMES: [&str; 4] = ["Default", "Solarized", "Dracula", "Github"];

pub fn theme_from_name(name: &str) -> TerminalTheme {
    match name {
        "Solarized" => TerminalTheme::Solarized,
        "Dracula" => TerminalTheme::Dracula,
        "Github" => TerminalTheme::Github,
        _ => TerminalTheme::Default,
    }
}
