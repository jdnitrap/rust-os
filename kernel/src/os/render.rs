#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

unsafe fn render_desktop(fb: &mut Framebuffer) {
    // Use Deck shell rendering if available, otherwise generic desktop
    deck_render(fb);

    // Render windows on top of Deck background
    let windows = winmgr_visible_windows();
    for window in windows {
        render_window(fb, &window);
    }
    render_cursor(fb);
}

unsafe fn render_window(fb: &mut Framebuffer, window: &Window) {
    let x = window.x as u32;
    let y = window.y as u32;
    let w = window.width;
    let h = window.height;

    fb.fill_rect(x, y, w, h, Color::WHITE);

    let title_color = if window.focused { Color::rgb(0x20, 0x60, 0xc0) } else { Color::rgb(0x80, 0x80, 0x80) };
    let title_height = 24;
    fb.fill_rect(x, y, w, title_height, title_color);
    fb.rect(x, y, w, h, Color::rgb(0x40, 0x40, 0x40));

    if !window.title.is_empty() {
        let title_str = window.title.as_str();
        let max_len = core::cmp::min(title_str.len(), 50);
        let title_clipped = &title_str[..max_len];
        DEFAULT_FONT.draw_text(fb, x + 4, y + 8, title_clipped, Color::WHITE, title_color);
    }

    let content_y = y + title_height;
    let content_h = if h > title_height { h - title_height } else { 0 };
    fb.fill_rect(x, content_y, w, content_h, Color::rgb(0xf0, 0xf0, 0xf0));
}

unsafe fn render_cursor(fb: &mut Framebuffer) {
    let (mx, my) = input_mouse_pos();
    let x = mx as u32;
    let y = my as u32;

    if x < fb.width && y < fb.height {
        fb.h_line(x, y + 3, 8, Color::WHITE);
        fb.h_line(x, y + 4, 8, Color::BLACK);
        fb.v_line(x + 3, y, 8, Color::WHITE);
        fb.v_line(x + 4, y, 8, Color::BLACK);
    }
}

pub fn render_init() {
    let (w, h, _s) = gpu_dimensions();
    if w > 0 && h > 0 {
        winmgr_init(w, h);
    }
}

pub extern "C" fn render_loop() {
    let (w, h, s) = gpu_dimensions();
    if w == 0 || h == 0 {
        loop { sleep_ticks(1); }
    }

    // Demo: move cursor in bouncing pattern for visual testing
    let mut cursor_x: i32 = 512;
    let mut cursor_y: i32 = 384;
    let mut dx: i32 = 2;
    let mut dy: i32 = 1;

    loop {
        unsafe {
            let mut fb = Framebuffer::from_phys(gpu_fb_phys(), w, h, s);

            // Demo: update cursor position (bouncing within center area)
            cursor_x += dx;
            cursor_y += dy;
            if cursor_x <= 50 || cursor_x >= (w as i32 - 50) {
                dx = -dx;
            }
            if cursor_y <= 100 || cursor_y >= (h as i32 - 100) {
                dy = -dy;
            }
            input_mouse_move(cursor_x, cursor_y);

            render_desktop(&mut fb);
        }
        sleep_ticks(3);
    }
}
