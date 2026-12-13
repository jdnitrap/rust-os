#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

// Window rendering system (Phase 2: Render windows to framebuffer)
// Simple 2D rendering: title bars, backgrounds, borders

/// Render all visible windows to framebuffer
pub fn render_desktop(fb: &mut Framebuffer) {
    // Get list of visible windows (back-to-front order)
    let windows = winmgr_visible_windows();

    // Clear framebuffer with desktop background color
    fb.clear(Color::rgb(0x2a, 0x2a, 0x2a));  // Dark gray background

    // Render each window back-to-front
    for window in windows {
        render_window(fb, &window);
    }

    // Render mouse cursor (simple + shape)
    render_cursor(fb);
}

/// Render a single window
fn render_window(fb: &mut Framebuffer, window: &Window) {
    let x = window.x as u32;
    let y = window.y as u32;
    let w = window.width;
    let h = window.height;

    // Window background (white)
    fb.fill_rect(x, y, w, h, Color::WHITE);

    // Title bar background (blue if focused, gray if not)
    let title_color = if window.focused {
        Color::rgb(0x20, 0x60, 0xc0)  // Bright blue
    } else {
        Color::rgb(0x80, 0x80, 0x80)  // Gray
    };
    let title_height = 24;
    fb.fill_rect(x, y, w, title_height, title_color);

    // Window border (outline)
    fb.rect(x, y, w, h, Color::rgb(0x40, 0x40, 0x40));

    // Title text
    if !window.title.is_empty() {
        let title_str = window.title.as_str();
        // Clip title to fit in title bar (roughly 50 chars in 8px font)
        let max_len = core::cmp::min(title_str.len(), 50);
        let title_clipped = &title_str[..max_len];

        unsafe {
            DEFAULT_FONT.draw_text(
                fb,
                x + 4,
                y + 8,
                title_clipped,
                Color::WHITE,
                title_color,
            );
        }
    }

    // Content area background (light gray)
    let content_y = y + title_height;
    let content_h = if h > title_height { h - title_height } else { 0 };
    fb.fill_rect(x, content_y, w, content_h, Color::rgb(0xf0, 0xf0, 0xf0));
}

/// Render mouse cursor (simple + shape)
fn render_cursor(fb: &mut Framebuffer) {
    let (mx, my) = input_mouse_pos();

    // Draw simple + cursor (8x8)
    let x = mx as u32;
    let y = my as u32;

    if x < fb.width && y < fb.height {
        // Horizontal bar
        unsafe {
            fb.h_line(x, y + 3, 8, Color::WHITE);
            fb.h_line(x, y + 4, 8, Color::BLACK);
        }

        // Vertical bar
        unsafe {
            fb.v_line(x + 3, y, 8, Color::WHITE);
            fb.v_line(x + 4, y, 8, Color::BLACK);
        }
    }
}

/// Initialize display and render system
pub fn render_init() {
    let (w, h, _s) = gpu_dimensions();
    if w > 0 && h > 0 {
        winmgr_init(w, h);
    }
}

/// Main render loop (renders all windows to framebuffer)
pub fn render_loop() {
    let (w, h, s) = gpu_dimensions();
    if w == 0 || h == 0 {
        return;  // No GPU
    }

    loop {
        unsafe {
            let mut fb = Framebuffer::from_phys(gpu_fb_phys(), w, h, s);
            render_desktop(&mut fb);
        }

        // Sleep to avoid 100% CPU usage
        // Roughly 30 FPS (33ms per frame)
        sleep_ticks(3);
    }
}
