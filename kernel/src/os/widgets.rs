#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

// GUI widgets (Phase 2: Display Foundation + GUI Toolkit)
// Basic UI controls: buttons, text, containers

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
}

impl Rect {
    pub fn new(x: i32, y: i32, w: u32, h: u32) -> Self {
        Rect { x, y, w, h }
    }

    pub fn contains(&self, px: i32, py: i32) -> bool {
        px >= self.x && px < self.x + self.w as i32 &&
        py >= self.y && py < self.y + self.h as i32
    }
}

/// Widget ID for event handling
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WidgetId(u32);

#[derive(Clone, Copy, Debug)]
pub enum WidgetEvent {
    Click,
    DoubleClick,
    MouseEnter,
    MouseLeave,
    FocusGained,
    FocusLost,
    KeyPress { ch: u8 },
}

/// Button widget
#[derive(Clone, Debug)]
pub struct Button {
    pub id: WidgetId,
    pub rect: Rect,
    pub label: alloc::string::String,
    pub pressed: bool,
    pub hovered: bool,
    pub enabled: bool,
}

impl Button {
    pub fn new(id: WidgetId, x: i32, y: i32, w: u32, h: u32, label: alloc::string::String) -> Self {
        Button {
            id,
            rect: Rect::new(x, y, w, h),
            label,
            pressed: false,
            hovered: false,
            enabled: true,
        }
    }

    pub fn render(&self, fb: &mut Framebuffer) {
        unsafe {
            // Button background color based on state
            let bg = if !self.enabled {
                Color::rgb(0xc0, 0xc0, 0xc0)  // Gray (disabled)
            } else if self.pressed {
                Color::rgb(0x00, 0x40, 0xc0)  // Dark blue (pressed)
            } else if self.hovered {
                Color::rgb(0x40, 0x80, 0xf0)  // Light blue (hovered)
            } else {
                Color::rgb(0x20, 0x60, 0xc0)  // Normal blue
            };

            fb.fill_rect(self.rect.x as u32, self.rect.y as u32, self.rect.w, self.rect.h, bg);
            fb.rect(self.rect.x as u32, self.rect.y as u32, self.rect.w, self.rect.h, Color::rgb(0, 0, 0));

            // Button label
            let label_x = self.rect.x as u32 + 4;
            let label_y = self.rect.y as u32 + (self.rect.h - 8) / 2;
            DEFAULT_FONT.draw_text(fb, label_x, label_y, &self.label, Color::WHITE, bg);
        }
    }
}

/// Text input widget
#[derive(Clone, Debug)]
pub struct TextInput {
    pub id: WidgetId,
    pub rect: Rect,
    pub text: alloc::string::String,
    pub cursor: usize,
    pub focused: bool,
    pub max_len: usize,
}

impl TextInput {
    pub fn new(id: WidgetId, x: i32, y: i32, w: u32, h: u32, max_len: usize) -> Self {
        TextInput {
            id,
            rect: Rect::new(x, y, w, h),
            text: alloc::string::String::new(),
            cursor: 0,
            focused: false,
            max_len,
        }
    }

    pub fn handle_key(&mut self, ch: u8) {
        if !self.focused || ch == 0 { return; }

        match ch {
            b'\x08' => {  // backspace
                if self.cursor > 0 {
                    self.text.pop();
                    self.cursor -= 1;
                }
            }
            b'\n' | b'\r' => {
                // Enter key - typically handled by parent
            }
            ch if ch >= 32 && ch < 127 => {
                if self.text.len() < self.max_len {
                    self.text.push(ch as char);
                    self.cursor += 1;
                }
            }
            _ => {}
        }
    }

    pub fn render(&self, fb: &mut Framebuffer) {
        unsafe {
            // Background
            fb.fill_rect(self.rect.x as u32, self.rect.y as u32, self.rect.w, self.rect.h, Color::WHITE);

            // Border
            let border_color = if self.focused {
                Color::rgb(0x20, 0x60, 0xc0)
            } else {
                Color::rgb(0x80, 0x80, 0x80)
            };
            fb.rect(self.rect.x as u32, self.rect.y as u32, self.rect.w, self.rect.h, border_color);

            // Text
            let text_x = self.rect.x as u32 + 2;
            let text_y = self.rect.y as u32 + (self.rect.h - 8) / 2;
            DEFAULT_FONT.draw_text(fb, text_x, text_y, &self.text, Color::BLACK, Color::WHITE);

            // Cursor if focused
            if self.focused {
                let cursor_x = text_x + (self.cursor as u32 * 8);
                fb.v_line(cursor_x, text_y, 8, Color::BLACK);
            }
        }
    }
}

/// Label widget (read-only text)
#[derive(Clone, Debug)]
pub struct Label {
    pub id: WidgetId,
    pub rect: Rect,
    pub text: alloc::string::String,
    pub color: Color,
}

impl Label {
    pub fn new(id: WidgetId, x: i32, y: i32, text: alloc::string::String, color: Color) -> Self {
        Label {
            id,
            rect: Rect::new(x, y, text.len() as u32 * 8, 8),
            text,
            color,
        }
    }

    pub fn render(&self, fb: &mut Framebuffer) {
        unsafe {
            DEFAULT_FONT.draw_text(fb, self.rect.x as u32, self.rect.y as u32, &self.text, self.color, Color::WHITE);
        }
    }
}

/// Container widget (holds multiple widgets)
#[derive(Clone, Debug)]
pub struct Container {
    pub id: WidgetId,
    pub rect: Rect,
    pub bg_color: Color,
}

impl Container {
    pub fn new(id: WidgetId, x: i32, y: i32, w: u32, h: u32, bg: Color) -> Self {
        Container {
            id,
            rect: Rect::new(x, y, w, h),
            bg_color: bg,
        }
    }

    pub fn render(&self, fb: &mut Framebuffer) {
        unsafe {
            fb.fill_rect(self.rect.x as u32, self.rect.y as u32, self.rect.w, self.rect.h, self.bg_color);
        }
    }
}

/// Generic widget trait for composability
pub trait Widget {
    fn id(&self) -> WidgetId;
    fn rect(&self) -> Rect;
    fn render(&self, fb: &mut Framebuffer);
    fn handle_event(&mut self, event: WidgetEvent) -> bool { false }
}
