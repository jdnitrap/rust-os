#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;
use alloc::vec::Vec;

// Deck Shell - Main desktop environment application (Phase 3)
// Branded GUI desktop with transparency-first design philosophy
// Colors: Nix snowflake blues from Cellwork design system

const DECK_BLUE_DARK: Color = Color { r: 0x0a, g: 0x3f, b: 0x7f, a: 255 };     // Dark blue
const DECK_BLUE_MID: Color = Color { r: 0x1f, g: 0x6f, b: 0xc0, a: 255 };       // Mid blue
const DECK_BLUE_LIGHT: Color = Color { r: 0x5f, g: 0xaf, b: 0xff, a: 255 };     // Light blue
const DECK_WHITE: Color = Color { r: 0xf5, g: 0xf5, b: 0xf5, a: 255 };          // Off-white
const DECK_GRAY: Color = Color { r: 0x2a, g: 0x2a, b: 0x2a, a: 255 };          // Dark gray
const DECK_ACCENT: Color = Color { r: 0xff, g: 0x9f, b: 0x1f, a: 255 };        // Orange accent

/// Deck shell state
pub struct DeckShell {
    pub windows: Vec<WindowId>,
    pub taskbar_height: u32,
    pub show_taskbar: bool,
    pub wallpaper_color: Color,
    pub clock_seconds: u64,
}

impl DeckShell {
    pub fn new() -> Self {
        DeckShell {
            windows: Vec::new(),
            taskbar_height: 32,
            show_taskbar: true,
            wallpaper_color: DECK_BLUE_DARK,
            clock_seconds: 0,
        }
    }

    /// Add a window to the shell
    pub fn add_window(&mut self, id: WindowId) {
        if !self.windows.contains(&id) {
            self.windows.push(id);
        }
    }

    /// Remove a window from the shell
    pub fn remove_window(&mut self, id: WindowId) {
        self.windows.retain(|&w| w != id);
    }

    /// Create a demo window (for testing)
    pub fn create_demo_window(&mut self, title: &'static str, x: i32, y: i32) -> Option<WindowId> {
        let window_id = winmgr_create_window(
            alloc::string::String::from(title),
            x,
            y,
            300,
            200,
        )?;
        self.add_window(window_id);
        Some(window_id)
    }
}

/// Global Deck shell instance
static DECK: SpinLock<Option<DeckShell>> = SpinLock::new(None);

/// Initialize Deck shell
pub fn deck_init() {
    let mut deck = DECK.lock();
    *deck = Some(DeckShell::new());
}

/// Get Deck shell (read-only)
pub fn deck_get<F, R>(f: F) -> R
where
    F: FnOnce(&DeckShell) -> R,
    R: Default,
{
    let deck = DECK.lock();
    deck.as_ref().map_or(R::default(), f)
}

/// Mutate Deck shell
pub fn deck_mut<F, R>(f: F) -> R
where
    F: FnOnce(&mut DeckShell) -> R,
    R: Default,
{
    let mut deck = DECK.lock();
    deck.as_mut().map_or(R::default(), f)
}

/// Create a demo window in Deck shell
pub fn deck_create_demo(title: &'static str, x: i32, y: i32) -> Option<WindowId> {
    deck_mut(|d| d.create_demo_window(title, x, y))
}

/// Render Deck shell desktop
pub unsafe fn deck_render(fb: &mut Framebuffer) {
    // Render gradient background (Nix snowflake blues)
    render_deck_background(fb);

    // Render taskbar
    render_deck_taskbar(fb);

    // Render watermark/branding
    render_deck_branding(fb);
}

/// Render Deck background with gradient
unsafe fn render_deck_background(fb: &mut Framebuffer) {
    let w = fb.width;
    let h = fb.height;

    // Simple two-color gradient: dark blue at top, slightly lighter at bottom
    for y in 0..h {
        // Interpolate between dark and mid blue
        let ratio = y as f32 / h as f32;
        let r = (DECK_BLUE_DARK.r as f32 * (1.0 - ratio) + DECK_BLUE_MID.r as f32 * ratio) as u8;
        let g = (DECK_BLUE_DARK.g as f32 * (1.0 - ratio) + DECK_BLUE_MID.g as f32 * ratio) as u8;
        let b = (DECK_BLUE_DARK.b as f32 * (1.0 - ratio) + DECK_BLUE_MID.b as f32 * ratio) as u8;
        let color = Color::rgb(r, g, b);

        fb.h_line(0, y, w, color);
    }
}

/// Render taskbar at bottom
unsafe fn render_deck_taskbar(fb: &mut Framebuffer) {
    let w = fb.width;
    let h = fb.height;
    let taskbar_h = 32u32;
    let taskbar_y = h - taskbar_h;

    // Taskbar background (semi-transparent dark)
    fb.fill_rect(0, taskbar_y, w, taskbar_h, Color::rgb(0x1a, 0x1a, 0x1a));

    // Top border (accent color)
    fb.h_line(0, taskbar_y, w, DECK_ACCENT);

    // Clock in top-right of taskbar
    let time_str = "RustOS Deck";
    DEFAULT_FONT.draw_text(fb, w - 100, taskbar_y + 12, time_str, DECK_WHITE, Color::rgb(0x1a, 0x1a, 0x1a));
}

/// Render Deck chrome (generation, profile, capabilities)
unsafe fn render_deck_branding(fb: &mut Framebuffer) {
    // Top-left: Snowflake logo + Deck branding
    let x = 20u32;
    let y = 20u32;

    // Draw + shape (snowflake center)
    fb.h_line(x, y + 4, 8, DECK_ACCENT);
    fb.v_line(x + 4, y, 8, DECK_ACCENT);

    // Draw X shape (snowflake arms)
    for i in 0..6 {
        fb.set_pixel(x + i, y + i, DECK_ACCENT);
        fb.set_pixel(x + 7 - i, y + i, DECK_ACCENT);
    }

    // Brand text
    DEFAULT_FONT.draw_text(fb, x + 12, y + 1, "Deck", DECK_WHITE, Color::rgb(0x2a, 0x2a, 0x2a));

    // Top bar chrome: generation, profile, caps
    let gen_str = alloc::format!("GEN {}", generation());
    DEFAULT_FONT.draw_text(fb, 200, 25, &gen_str, Color::rgb(0x7e, 0xba, 0xe4), Color::rgb(0x2a, 0x2a, 0x2a));

    let profile = if is_strict() { "STRICT" } else { "COMPAT" };
    let profile_color = if is_strict() {
        Color::rgb(0xff, 0x74, 0x68) // Red for strict
    } else {
        Color::rgb(0xf0, 0xb9, 0x50) // Yellow for compat
    };
    DEFAULT_FONT.draw_text(fb, 350, 25, profile, profile_color, Color::rgb(0x2a, 0x2a, 0x2a));

    // Capability indicator
    DEFAULT_FONT.draw_text(fb, 500, 25, "CAPS: session", Color::rgb(0x8d, 0xd2, 0x8a), Color::rgb(0x2a, 0x2a, 0x2a));
}

/// Main Deck shell event loop
pub extern "C" fn deck_main() {
    deck_init();

    // Spawn system applications as separate tasks
    spawn("filemgr", filemgr_main);
    spawn("editor", editor_main);
    spawn("terminal", terminal_main);
    spawn("sysmon", sysmon_main);
    spawn("settings", settings_main);
    spawn("browser", browser_main);
    spawn("netmon", netmon_main);
    spawn("logsviewer", logsviewer_main);
    spawn("pkgmgr", pkgmgr_main);

    // Create demo windows
    deck_create_demo("Welcome", 100, 100);

    // Event loop: process input and update display
    loop {
        // Poll for input events
        if let Some(event) = input_poll() {
            winmgr_handle_event(event);
        }

        // Sleep to avoid busy-waiting (render loop handles display)
        sleep_ticks(1);
    }
}
