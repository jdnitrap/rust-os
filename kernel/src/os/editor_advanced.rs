#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

// Week 31: Advanced Editor Features
// Code completion, go-to-line, multi-tab, themes

pub struct EditorTab {
    pub filename: alloc::string::String,
    pub dirty: bool,
}

pub struct AdvancedEditor {
    pub tabs: alloc::vec::Vec<EditorTab>,
    pub active_tab: usize,
    pub completion_enabled: bool,
    pub theme: EditorTheme,
}

#[derive(Clone, Copy, Debug)]
pub enum EditorTheme {
    Dark,   // Dark background, light text
    Light,  // Light background, dark text
    Monokai, // Terminal-like colors
}

impl AdvancedEditor {
    pub fn new() -> Self {
        let mut tabs = alloc::vec::Vec::new();
        tabs.push(EditorTab {
            filename: alloc::string::String::from("untitled.rs"),
            dirty: false,
        });

        AdvancedEditor {
            tabs,
            active_tab: 0,
            completion_enabled: true,
            theme: EditorTheme::Dark,
        }
    }

    pub fn add_tab(&mut self, filename: &str) {
        self.tabs.push(EditorTab {
            filename: alloc::string::String::from(filename),
            dirty: false,
        });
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

    pub fn get_active_filename(&self) -> &str {
        if self.active_tab < self.tabs.len() {
            &self.tabs[self.active_tab].filename
        } else {
            ""
        }
    }

    pub fn set_theme(&mut self, theme: EditorTheme) {
        self.theme = theme;
    }

    pub fn toggle_completion(&mut self) {
        self.completion_enabled = !self.completion_enabled;
    }

    pub fn get_theme_colors(&self) -> (Color, Color, Color) {
        // Returns (background, foreground, accent)
        match self.theme {
            EditorTheme::Dark => (
                Color::rgb(0x1a, 0x1a, 0x1a),
                Color::rgb(0xf5, 0xf5, 0xf5),
                Color::rgb(0x7e, 0xba, 0xe4),
            ),
            EditorTheme::Light => (
                Color::rgb(0xf5, 0xf5, 0xf5),
                Color::rgb(0x1a, 0x1a, 0x1a),
                Color::rgb(0x00, 0x00, 0xaa),
            ),
            EditorTheme::Monokai => (
                Color::rgb(0x27, 0x28, 0x22),
                Color::rgb(0xf8, 0xf8, 0xf2),
                Color::rgb(0x66, 0xd9, 0xef),
            ),
        }
    }
}

// Code completion suggestions
pub struct CompletionSuggestion {
    pub text: &'static str,
    pub kind: CompletionKind,
}

#[derive(Clone, Copy, Debug)]
pub enum CompletionKind {
    Keyword,
    Function,
    Type,
    Variable,
}

pub fn get_rust_keywords() -> [&'static str; 20] {
    [
        "fn", "let", "mut", "const", "static", "pub", "impl", "trait", "struct",
        "enum", "if", "else", "match", "for", "while", "loop", "break", "continue",
        "return", "self",
    ]
}

pub fn get_completions_for_prefix(prefix: &str) -> alloc::vec::Vec<CompletionSuggestion> {
    let mut suggestions = alloc::vec::Vec::new();
    let keywords = get_rust_keywords();

    for kw in &keywords {
        if kw.starts_with(prefix) {
            suggestions.push(CompletionSuggestion {
                text: kw,
                kind: CompletionKind::Keyword,
            });
        }
    }

    suggestions
}

pub fn format_completion_suggestion(sugg: &CompletionSuggestion) -> alloc::string::String {
    let kind_str = match sugg.kind {
        CompletionKind::Keyword => "kw",
        CompletionKind::Function => "fn",
        CompletionKind::Type => "ty",
        CompletionKind::Variable => "var",
    };
    alloc::format!("{}: {}", sugg.text, kind_str)
}

// Go-to-line functionality
pub struct GoToLineDialog {
    pub line_number: u32,
    pub input_buffer: alloc::string::String,
    pub visible: bool,
}

impl GoToLineDialog {
    pub fn new() -> Self {
        GoToLineDialog {
            line_number: 1,
            input_buffer: alloc::string::String::new(),
            visible: false,
        }
    }

    pub fn show(&mut self) {
        self.visible = true;
        self.input_buffer.clear();
    }

    pub fn hide(&mut self) {
        self.visible = false;
    }

    pub fn add_digit(&mut self, digit: char) {
        if self.input_buffer.len() < 10 {
            self.input_buffer.push(digit);
            if let Ok(num) = self.input_buffer.parse::<u32>() {
                self.line_number = num;
            }
        }
    }

    pub fn backspace(&mut self) {
        self.input_buffer.pop();
        if let Ok(num) = self.input_buffer.parse::<u32>() {
            self.line_number = num;
        }
    }

    pub fn confirm(&self) -> u32 {
        self.line_number
    }

    pub fn render(&self, fb: &mut Framebuffer) {
        if self.visible {
            unsafe {
                // Dialog box
                fb.fill_rect(300, 300, 400, 100, Color::rgb(0x2a, 0x2a, 0x2a));
                fb.rect(300, 300, 400, 100, Color::rgb(0x7e, 0xba, 0xe4));

                // Label
                DEFAULT_FONT.draw_text(
                    fb,
                    310,
                    310,
                    "Go to line:",
                    Color::WHITE,
                    Color::rgb(0x2a, 0x2a, 0x2a),
                );

                // Input field
                DEFAULT_FONT.draw_text(
                    fb,
                    310,
                    330,
                    &self.input_buffer,
                    Color::rgb(0x7e, 0xba, 0xe4),
                    Color::rgb(0x1a, 0x1a, 0x1a),
                );
            }
        }
    }
}

// Editor themes available
pub static AVAILABLE_THEMES: [&str; 3] = ["Dark", "Light", "Monokai"];

pub fn theme_from_name(name: &str) -> EditorTheme {
    match name {
        "Light" => EditorTheme::Light,
        "Monokai" => EditorTheme::Monokai,
        _ => EditorTheme::Dark,
    }
}

pub fn theme_to_name(theme: EditorTheme) -> &'static str {
    match theme {
        EditorTheme::Dark => "Dark",
        EditorTheme::Light => "Light",
        EditorTheme::Monokai => "Monokai",
    }
}
