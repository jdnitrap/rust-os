#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;
use alloc::string::String;
use alloc::vec::Vec;

// Text Editor application (Phase 3: System Apps)
// Simple line-based text editor with file operations

pub struct TextEditor {
    pub window_id: Option<WindowId>,
    pub filename: String,
    pub lines: Vec<String>,
    pub cursor_line: usize,
    pub cursor_col: usize,
    pub dirty: bool,
    pub scroll_top: usize,
}

impl TextEditor {
    pub fn new() -> Self {
        let mut editor = TextEditor {
            window_id: None,
            filename: String::from("untitled.txt"),
            lines: Vec::new(),
            cursor_line: 0,
            cursor_col: 0,
            dirty: false,
            scroll_top: 0,
        };
        editor.lines.push(String::new());
        editor
    }

    /// Load file into editor
    pub fn open_file(&mut self, filename: &str) {
        self.filename = String::from(filename);
        self.lines.clear();
        self.lines.push(String::new());
        self.cursor_line = 0;
        self.cursor_col = 0;
        self.dirty = false;
    }

    /// Insert character at cursor
    pub fn insert_char(&mut self, ch: u8) {
        if self.cursor_line >= self.lines.len() {
            self.lines.push(String::new());
        }

        let line = &mut self.lines[self.cursor_line];
        if self.cursor_col > line.len() {
            self.cursor_col = line.len();
        }

        line.insert(self.cursor_col, ch as char);
        self.cursor_col += 1;
        self.dirty = true;
    }

    /// Delete character before cursor (backspace)
    pub fn backspace(&mut self) {
        if self.cursor_col > 0 {
            if self.cursor_line < self.lines.len() {
                self.lines[self.cursor_line].remove(self.cursor_col - 1);
            }
            self.cursor_col -= 1;
            self.dirty = true;
        } else if self.cursor_line > 0 {
            // Join with previous line
            let prev_len = self.lines[self.cursor_line - 1].len();
            let curr_line = self.lines[self.cursor_line].clone();
            self.lines[self.cursor_line - 1].push_str(&curr_line);
            self.lines.remove(self.cursor_line);
            self.cursor_line -= 1;
            self.cursor_col = prev_len;
            self.dirty = true;
        }
    }

    /// Insert newline
    pub fn newline(&mut self) {
        if self.cursor_line >= self.lines.len() {
            self.lines.push(String::new());
        }

        let line = &mut self.lines[self.cursor_line];
        let rest = line.split_off(self.cursor_col);
        self.lines.insert(self.cursor_line + 1, rest);
        self.cursor_line += 1;
        self.cursor_col = 0;
        self.dirty = true;
    }

    /// Move cursor left
    pub fn cursor_left(&mut self) {
        if self.cursor_col > 0 {
            self.cursor_col -= 1;
        } else if self.cursor_line > 0 {
            self.cursor_line -= 1;
            if self.cursor_line < self.lines.len() {
                self.cursor_col = self.lines[self.cursor_line].len();
            }
        }
    }

    /// Move cursor right
    pub fn cursor_right(&mut self) {
        if self.cursor_line < self.lines.len() {
            let line_len = self.lines[self.cursor_line].len();
            if self.cursor_col < line_len {
                self.cursor_col += 1;
            } else if self.cursor_line + 1 < self.lines.len() {
                self.cursor_line += 1;
                self.cursor_col = 0;
            }
        }
    }

    /// Move cursor up
    pub fn cursor_up(&mut self) {
        if self.cursor_line > 0 {
            self.cursor_line -= 1;
            if self.cursor_line < self.lines.len() {
                let line_len = self.lines[self.cursor_line].len();
                if self.cursor_col > line_len {
                    self.cursor_col = line_len;
                }
            }
        }
    }

    /// Move cursor down
    pub fn cursor_down(&mut self) {
        if self.cursor_line + 1 < self.lines.len() {
            self.cursor_line += 1;
            if self.cursor_line < self.lines.len() {
                let line_len = self.lines[self.cursor_line].len();
                if self.cursor_col > line_len {
                    self.cursor_col = line_len;
                }
            }
        }
    }
}

static EDITOR: SpinLock<Option<TextEditor>> = SpinLock::new(None);

pub fn editor_init() -> Option<WindowId> {
    let window_id = winmgr_create_window(
        String::from("Text Editor"),
        150,
        150,
        500,
        350,
    )?;

    let mut ed = EDITOR.lock();
    *ed = Some(TextEditor::new());

    if let Some(e) = ed.as_mut() {
        e.window_id = Some(window_id);
    }

    Some(window_id)
}

pub fn editor_mut<F, R>(f: F) -> R
where
    F: FnOnce(&mut TextEditor) -> R,
    R: Default,
{
    let mut ed = EDITOR.lock();
    ed.as_mut().map_or(R::default(), f)
}

pub fn editor_get<F, R>(f: F) -> R
where
    F: FnOnce(&TextEditor) -> R,
    R: Default,
{
    let ed = EDITOR.lock();
    ed.as_ref().map_or(R::default(), f)
}

/// Render editor content
pub unsafe fn editor_render(fb: &mut Framebuffer) {
    editor_get(|e| {
        let mut y = 100u32;

        // Show filename and status
        let status = if e.dirty { "[modified]" } else { "" };
        let title = alloc::format!("{} {}", e.filename, status);
        DEFAULT_FONT.draw_text(fb, 160, y, &title, Color::BLACK, Color::rgb(0xf0, 0xf0, 0xf0));
        y += 20;

        // Show line numbers and text
        let lines_per_screen = 15;
        for (idx, line) in e.lines.iter().enumerate().skip(e.scroll_top).take(lines_per_screen) {
            // Line number
            let line_num = alloc::format!("{:3}: ", idx + 1);
            DEFAULT_FONT.draw_text(fb, 160, y, &line_num, Color::rgb(0x80, 0x80, 0x80), Color::rgb(0xf0, 0xf0, 0xf0));

            // Line content
            let line_text = if line.len() > 50 { &line[..50] } else { line.as_str() };
            DEFAULT_FONT.draw_text(fb, 200, y, line_text, Color::BLACK, Color::rgb(0xf0, 0xf0, 0xf0));

            // Show cursor if on this line
            if idx == e.cursor_line {
                let cursor_x = 200 + (e.cursor_col as u32 * 8);
                fb.v_line(cursor_x, y, 8, Color::BLACK);
            }

            y += 12;
        }

        // Show help at bottom
        let help = "^C: quit | arrow keys: move | backspace: delete";
        DEFAULT_FONT.draw_text(fb, 160, fb.height - 20, help, Color::rgb(0x80, 0x80, 0x80), Color::rgb(0xf0, 0xf0, 0xf0));
    });
}

/// Text editor main loop
pub extern "C" fn editor_main() {
    if editor_init().is_none() {
        return;
    }

    loop {
        if let Some(event) = input_poll() {
            match event {
                InputEvent::KeyPress { ch, ctrl, .. } => {
                    if ctrl && ch == b'c' {
                        // Quit editor
                        return;
                    } else if ch == b'\x08' {
                        // Backspace
                        editor_mut(|e| e.backspace());
                    } else if ch == b'\n' || ch == b'\r' {
                        // Enter
                        editor_mut(|e| e.newline());
                    } else if ch >= 32 && ch < 127 {
                        // Printable character
                        editor_mut(|e| e.insert_char(ch));
                    }
                }
                _ => {}
            }
        }

        sleep_ticks(1);
    }
}
