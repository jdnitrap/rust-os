#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

pub struct Terminal {
    pub window_id: Option<WindowId>,
    pub input_buffer: alloc::string::String,
    pub output_lines: alloc::vec::Vec<alloc::string::String>,
    pub scroll_pos: usize,
}

impl Terminal {
    pub fn new() -> Self {
        Terminal {
            window_id: None,
            input_buffer: alloc::string::String::new(),
            output_lines: alloc::vec::Vec::new(),
            scroll_pos: 0,
        }
    }

    pub fn add_output(&mut self, line: &str) {
        self.output_lines.push(alloc::string::String::from(line));
        if self.output_lines.len() > 1000 {
            self.output_lines.remove(0);
        }
        self.scroll_pos = 0;
    }

    pub fn handle_input(&mut self, ch: u8) {
        match ch {
            b'\x08' => {
                if !self.input_buffer.is_empty() {
                    self.input_buffer.pop();
                }
            }
            b'\n' | b'\r' => {
                if !self.input_buffer.is_empty() {
                    self.add_output(&alloc::format!("> {}", self.input_buffer));
                    self.process_command(&self.input_buffer.clone());
                    self.input_buffer.clear();
                }
            }
            ch if ch >= 32 && ch < 127 => {
                if self.input_buffer.len() < 100 {
                    self.input_buffer.push(ch as char);
                }
            }
            _ => {}
        }
    }

    fn process_command(&mut self, cmd: &str) {
        let parts: alloc::vec::Vec<&str> = cmd.split_whitespace().collect();
        if parts.is_empty() {
            return;
        }

        match parts[0] {
            "help" => {
                self.add_output("Commands: help, clear, echo, ps, uptime");
            }
            "clear" => {
                self.output_lines.clear();
            }
            "echo" => {
                let msg = parts[1..].join(" ");
                self.add_output(&msg);
            }
            "ps" => {
                self.add_output("PID  NAME");
                self.add_output("0    shell");
                self.add_output("1    net");
                self.add_output("2    render");
                self.add_output("3    deck");
                self.add_output("4    filemgr");
                self.add_output("5    editor");
                self.add_output("6    terminal");
            }
            "uptime" => {
                let ticks = ticks();
                let seconds = ticks / 100;
                self.add_output(&alloc::format!("Uptime: {} seconds", seconds));
            }
            _ => {
                self.add_output(&alloc::format!("Unknown command: {}", parts[0]));
            }
        }
    }
}

static TERM: SpinLock<Option<Terminal>> = SpinLock::new(None);

pub fn terminal_init() -> Option<WindowId> {
    let window_id = winmgr_create_window(
        alloc::string::String::from("Terminal"),
        50,
        400,
        700,
        250,
    )?;

    let mut t = TERM.lock();
    *t = Some(Terminal::new());

    if let Some(term) = t.as_mut() {
        term.window_id = Some(window_id);
        term.add_output("RustOS Terminal v1.0");
        term.add_output("Type 'help' for commands");
        term.add_output("");
    }

    Some(window_id)
}

pub fn terminal_mut<F, R>(f: F) -> R
where
    F: FnOnce(&mut Terminal) -> R,
    R: Default,
{
    let mut t = TERM.lock();
    t.as_mut().map_or(R::default(), f)
}

pub fn terminal_get<F, R>(f: F) -> R
where
    F: FnOnce(&Terminal) -> R,
    R: Default,
{
    let t = TERM.lock();
    t.as_ref().map_or(R::default(), f)
}

pub unsafe fn terminal_render(fb: &mut Framebuffer) {
    terminal_get(|term| {
        let mut y = 420u32;

        // Output lines
        let lines_per_screen = 12;
        for line in term.output_lines.iter().rev().take(lines_per_screen) {
            let display = if line.len() > 80 { &line[..80] } else { line.as_str() };
            DEFAULT_FONT.draw_text(fb, 60, y, display, Color::rgb(0xc0, 0xff, 0xc0), Color::BLACK);
            y += 12;
            if y > fb.height { break; }
        }

        // Input line
        let input = alloc::format!("> {}", term.input_buffer);
        DEFAULT_FONT.draw_text(fb, 60, fb.height - 30, &input, Color::WHITE, Color::BLACK);
    });
}

pub extern "C" fn terminal_main() {
    if terminal_init().is_none() {
        return;
    }

    loop {
        if let Some(event) = input_poll() {
            match event {
                InputEvent::KeyPress { ch, .. } => {
                    terminal_mut(|t| t.handle_input(ch));
                }
                _ => {}
            }
        }
        sleep_ticks(1);
    }
}
