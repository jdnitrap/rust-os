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

/// Taskbar button definition
#[derive(Clone, Copy)]
pub struct TaskbarButton {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub app_type: u32,  // 0=term, 1=files, 2=settings, 3=help
}

/// Deck shell state
pub struct DeckShell {
    pub windows: Vec<WindowId>,
    pub taskbar_height: u32,
    pub show_taskbar: bool,
    pub wallpaper_color: Color,
    pub clock_seconds: u64,
    pub taskbar_buttons: [TaskbarButton; 4],
    pub fb_width: u32,
    pub fb_height: u32,
}

impl DeckShell {
    pub fn new(fb_width: u32, fb_height: u32) -> Self {
        // Calculate taskbar button positions
        let taskbar_h = 48u32;
        let taskbar_y = fb_height - taskbar_h;
        let button_spacing = 100u32;
        let button_x = 10u32;
        let button_y = taskbar_y + 10u32;
        let button_w = 90u32;
        let button_h = 28u32;

        DeckShell {
            windows: Vec::new(),
            taskbar_height: taskbar_h,
            show_taskbar: true,
            wallpaper_color: DECK_BLUE_DARK,
            clock_seconds: 0,
            taskbar_buttons: [
                TaskbarButton { x: button_x, y: button_y, width: button_w, height: button_h, app_type: 0 },  // Terminal
                TaskbarButton { x: button_x + button_spacing, y: button_y, width: button_w, height: button_h, app_type: 1 },  // Files
                TaskbarButton { x: button_x + button_spacing * 2, y: button_y, width: button_w, height: button_h, app_type: 2 },  // Settings
                TaskbarButton { x: button_x + button_spacing * 3, y: button_y, width: button_w, height: button_h, app_type: 3 },  // Help
            ],
            fb_width,
            fb_height,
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

    /// Handle a mouse click and check if it hit a taskbar button
    pub fn handle_taskbar_click(&mut self, x: i32, y: i32) {
        let x = x as u32;
        let y = y as u32;

        for btn in &self.taskbar_buttons {
            if x >= btn.x && x < btn.x + btn.width && y >= btn.y && y < btn.y + btn.height {
                // Button was clicked!
                self.open_app_for_button(btn.app_type);
                break;
            }
        }
    }

    /// Open an application window based on button type
    fn open_app_for_button(&mut self, app_type: u32) {
        let (title, x_offset) = match app_type {
            0 => ("Terminal", 50),
            1 => ("File Manager", 350),
            2 => ("Settings", 100),
            3 => ("Help", 200),
            _ => ("App", 50),
        };

        if let Some(wid) = self.create_demo_window(title, 100 + x_offset, 100) {
            // Window created and added to Deck
        }
    }
}

/// Global Deck shell instance
static DECK: SpinLock<Option<DeckShell>> = SpinLock::new(None);

/// Initialize Deck shell with framebuffer dimensions
pub fn deck_init(fb_width: u32, fb_height: u32) {
    let mut deck = DECK.lock();
    *deck = Some(DeckShell::new(fb_width, fb_height));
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

/// Render taskbar at bottom with launcher buttons
unsafe fn render_deck_taskbar(fb: &mut Framebuffer) {
    let w = fb.width;
    let h = fb.height;
    let taskbar_h = 48u32;  // Increased for button space
    let taskbar_y = h - taskbar_h;

    // Taskbar background (semi-transparent dark)
    fb.fill_rect(0, taskbar_y, w, taskbar_h, Color::rgb(0x1a, 0x1a, 0x1a));

    // Top border (accent color)
    fb.h_line(0, taskbar_y, w, DECK_ACCENT);

    // Launcher buttons with icons + labels
    let button_spacing = 100u32;
    let button_x = 10u32;
    let button_y = taskbar_y + 10u32;
    let button_w = 90u32;
    let button_h = 28u32;

    // Terminal button
    render_taskbar_button(fb, button_x, button_y, button_w, button_h, "Term", Color::rgb(0x00, 0xaa, 0x00));

    // Files button
    render_taskbar_button(fb, button_x + button_spacing, button_y, button_w, button_h, "Files", Color::rgb(0xaa, 0xaa, 0x00));

    // Settings button
    render_taskbar_button(fb, button_x + button_spacing * 2, button_y, button_w, button_h, "Settings", Color::rgb(0x00, 0x88, 0xcc));

    // Help button
    render_taskbar_button(fb, button_x + button_spacing * 3, button_y, button_w, button_h, "Help", Color::rgb(0xcc, 0x88, 0x00));

    // Info text in top-right of taskbar
    let time_str = "RustOS Deck";
    DEFAULT_FONT.draw_text(fb, w - 120, taskbar_y + 20, time_str, DECK_WHITE, Color::rgb(0x1a, 0x1a, 0x1a));
}

/// Render a single taskbar launcher button
unsafe fn render_taskbar_button(fb: &mut Framebuffer, x: u32, y: u32, w: u32, h: u32, label: &str, color: Color) {
    // Button background
    fb.fill_rect(x, y, w, h, Color::rgb(0x2a, 0x2a, 0x2a));

    // Button border (highlighted)
    fb.rect(x, y, w, h, color);

    // Button text
    DEFAULT_FONT.draw_text(fb, x + 4, y + 8, label, color, Color::rgb(0x2a, 0x2a, 0x2a));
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
    // Get framebuffer dimensions to initialize Deck with correct taskbar positions
    let (fb_w, fb_h, _) = gpu_dimensions();
    deck_init(fb_w, fb_h);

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

    // Create a default Welcome window on first boot
    deck_mut(|d| {
        d.create_demo_window("Welcome", 150, 120);
    });

    // Event loop: process input and update display
    loop {
        // Poll for input events
        if let Some(event) = input_poll() {
            // Check if it's a taskbar click first
            if let InputEvent::MousePress { button: 0, x, y } = event {
                deck_mut(|d| d.handle_taskbar_click(x, y));
            }
            // Always pass events to window manager
            winmgr_handle_event(event);
        }

        // Sleep to avoid busy-waiting (render loop handles display)
        sleep_ticks(1);
    }
}
