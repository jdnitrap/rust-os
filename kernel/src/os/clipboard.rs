#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

// Clipboard Manager: history tracking and restore
// - Maintains last 100 items in copy/paste history
// - GUI display: grid of history items (most recent first)
// - Click to restore, Clear History button
// - Caps: read from caps/state storage

pub struct ClipboardEntry {
    pub text: alloc::string::String,
    pub timestamp: u64,
}

pub struct ClipboardManager {
    pub window_id: Option<WindowId>,
    pub history: alloc::vec::Vec<ClipboardEntry>,
    pub current_text: alloc::string::String,
    pub selected: usize,
    pub max_items: usize,
}

impl ClipboardManager {
    pub fn new() -> Self {
        ClipboardManager {
            window_id: None,
            history: alloc::vec::Vec::new(),
            current_text: alloc::string::String::new(),
            selected: 0,
            max_items: 100,
        }
    }

    pub fn copy(&mut self, text: &str) {
        // Add to history if not duplicate
        if self.current_text != text {
            self.history.insert(
                0,
                ClipboardEntry {
                    text: alloc::string::String::from(text),
                    timestamp: ticks(),
                },
            );

            if self.history.len() > self.max_items {
                self.history.pop();
            }

            self.current_text = alloc::string::String::from(text);
            self.selected = 0;
        }
    }

    pub fn paste(&self) -> &str {
        &self.current_text
    }

    pub fn get_history_item(&self, idx: usize) -> Option<&ClipboardEntry> {
        self.history.get(idx)
    }

    pub fn restore(&mut self, idx: usize) {
        if let Some(entry) = self.history.get(idx) {
            self.current_text = entry.text.clone();
            self.selected = idx;
        }
    }

    pub fn clear_history(&mut self) {
        self.history.clear();
        self.current_text.clear();
        self.selected = 0;
    }

    pub fn select_prev(&mut self) {
        if self.selected > 0 {
            self.selected -= 1;
            if let Some(entry) = self.history.get(self.selected) {
                self.current_text = entry.text.clone();
            }
        }
    }

    pub fn select_next(&mut self) {
        if self.selected + 1 < self.history.len() {
            self.selected += 1;
            if let Some(entry) = self.history.get(self.selected) {
                self.current_text = entry.text.clone();
            }
        }
    }

    pub fn handle_input(&mut self, ch: u8) {
        match ch {
            b'k' | 0x26 => self.select_prev(),      // K or up
            b'j' | 0x28 => self.select_next(),      // J or down
            b'c' => self.clear_history(),           // C for clear
            b'\n' | b'\r' => {
                // Restore selected item to current
                if self.selected < self.history.len() {
                    self.restore(self.selected);
                }
            }
            _ => {}
        }
    }

    pub fn format_time(timestamp: u64) -> alloc::string::String {
        let ms = (timestamp * 10) % 60000; // Approximate ms
        let secs = (timestamp / 100) % 60;
        let mins = (timestamp / 6000) % 60;
        alloc::format!("{:02}:{:02}.{:03}", mins, secs, ms / 10)
    }
}

// Global clipboard instance
static CLIPBOARD: SpinLock<Option<ClipboardManager>> = SpinLock::new(None);

pub fn clipboard_init() {
    let mut cb = CLIPBOARD.lock();
    *cb = Some(ClipboardManager::new());
}

pub fn clipboard_copy(text: &str) {
    let mut cb = CLIPBOARD.lock();
    if let Some(ref mut clipboard) = *cb {
        clipboard.copy(text);
    }
}

pub fn clipboard_paste() -> alloc::string::String {
    let cb = CLIPBOARD.lock();
    cb.as_ref()
        .map(|c| c.current_text.clone())
        .unwrap_or_default()
}

pub fn clipboard_mut<F, R>(f: F) -> R
where
    F: FnOnce(&mut ClipboardManager) -> R,
    R: Default,
{
    let mut cb = CLIPBOARD.lock();
    cb.as_mut().map_or(R::default(), f)
}

pub fn clipboard_get<F, R>(f: F) -> R
where
    F: FnOnce(&ClipboardManager) -> R,
    R: Default,
{
    let cb = CLIPBOARD.lock();
    cb.as_ref().map_or(R::default(), f)
}
