#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

pub struct Browser {
    pub window_id: Option<WindowId>,
    pub url: alloc::string::String,
    pub content: alloc::vec::Vec<alloc::string::String>,
}

impl Browser {
    pub fn new() -> Self {
        Browser {
            window_id: None,
            url: alloc::string::String::from("about:home"),
            content: alloc::vec::Vec::new(),
        }
    }

    pub fn load_page(&mut self, url: &str) {
        self.url = alloc::string::String::from(url);
        self.content.clear();

        if url.contains("about:home") || url == "about:home" {
            self.content.push("=== RustOS Home ===".into());
            self.content.push("".into());
            self.content.push("Welcome to RustOS v1.0".into());
            self.content.push("A 40-week aggressive build project".into());
            self.content.push("".into());
            self.content.push("Week 14: Browser Stub Implementation".into());
        } else if url.contains("example") {
            self.content.push("=== Example Page ===".into());
            self.content.push("This is a stub browser.".into());
            self.content.push("Full web support coming soon.".into());
        } else {
            self.content.push("=== 404 Not Found ===".into());
            self.content.push(&alloc::format!("Page '{}' not available", url));
        }
    }

    pub fn handle_input(&mut self, ch: u8) {
        match ch {
            b'\n' => {
                let url_clone = self.url.clone();
                self.load_page(&url_clone);
            }
            b'\x08' => {
                if !self.url.is_empty() {
                    self.url.pop();
                }
            }
            ch if ch >= 32 && ch < 127 => {
                if self.url.len() < 100 {
                    self.url.push(ch as char);
                }
            }
            _ => {}
        }
    }
}

static BROWSER: SpinLock<Option<Browser>> = SpinLock::new(None);

pub fn browser_init() -> Option<WindowId> {
    let window_id = winmgr_create_window(
        alloc::string::String::from("Browser"),
        50,
        50,
        800,
        600,
    )?;

    let mut b = BROWSER.lock();
    *b = Some(Browser::new());

    if let Some(browser) = b.as_mut() {
        browser.window_id = Some(window_id);
        browser.load_page("about:home");
    }

    Some(window_id)
}

pub fn browser_mut<F, R>(f: F) -> R
where
    F: FnOnce(&mut Browser) -> R,
    R: Default,
{
    let mut b = BROWSER.lock();
    b.as_mut().map_or(R::default(), f)
}

pub fn browser_get<F, R>(f: F) -> R
where
    F: FnOnce(&Browser) -> R,
    R: Default,
{
    let b = BROWSER.lock();
    b.as_ref().map_or(R::default(), f)
}

pub unsafe fn browser_render(fb: &mut Framebuffer) {
    browser_get(|brw| {
        let mut y = 70u32;

        // Address bar
        let addr_text = alloc::format!("Address: {}", brw.url);
        DEFAULT_FONT.draw_text(fb, 60, y, &addr_text, Color::BLACK, Color::rgb(0xe0, 0xe0, 0xe0));
        y += 20;

        // Separator
        fb.h_line(60, y, 740, Color::rgb(0xc0, 0xc0, 0xc0));
        y += 10;

        // Content
        for line in brw.content.iter().take(28) {
            let display = if line.len() > 90 { &line[..90] } else { line.as_str() };
            DEFAULT_FONT.draw_text(fb, 60, y, display, Color::BLACK, Color::rgb(0xf0, 0xf0, 0xf0));
            y += 12;
        }
    });
}

pub extern "C" fn browser_main() {
    if browser_init().is_none() {
        return;
    }

    loop {
        if let Some(event) = input_poll() {
            match event {
                InputEvent::KeyPress { ch, .. } => {
                    browser_mut(|b| b.handle_input(ch));
                }
                _ => {}
            }
        }
        sleep_ticks(1);
    }
}
