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

    // Render application-specific content based on window title
    let title = window.title.as_str();
    if title.contains("Terminal") {
        render_terminal_content(fb, x, content_y, w, content_h);
    } else if title.contains("File") || title.contains("Files") {
        render_files_content(fb, x, content_y, w, content_h);
    } else if title.contains("Settings") {
        render_settings_content(fb, x, content_y, w, content_h);
    } else if title.contains("Help") || title.contains("Welcome") {
        render_help_content(fb, x, content_y, w, content_h);
    } else {
        fb.fill_rect(x, content_y, w, content_h, Color::rgb(0xf0, 0xf0, 0xf0));
    }
}

unsafe fn render_terminal_content(fb: &mut Framebuffer, x: u32, y: u32, w: u32, h: u32) {
    fb.fill_rect(x, y, w, h, Color::BLACK);

    // Show terminal lines
    let lines_to_show = core::cmp::min(h / 12, 20);
    let mut line_y = y + 4;

    DEFAULT_FONT.draw_text(fb, x + 4, line_y, "rustos@deck:~$", Color::rgb(0, 255, 0), Color::BLACK);
    line_y += 12;
    DEFAULT_FONT.draw_text(fb, x + 4, line_y, "Type 'help' for commands", Color::rgb(0, 200, 0), Color::BLACK);
}

unsafe fn render_files_content(fb: &mut Framebuffer, x: u32, y: u32, w: u32, h: u32) {
    fb.fill_rect(x, y, w, h, Color::rgb(0xf5, 0xf5, 0xf5));

    let mut file_y = y + 4;
    DEFAULT_FONT.draw_text(fb, x + 4, file_y, "Name", Color::BLACK, Color::rgb(0xf5, 0xf5, 0xf5));
    file_y += 14;

    DEFAULT_FONT.draw_text(fb, x + 8, file_y, "boot/", Color::rgb(0, 0, 200), Color::rgb(0xf5, 0xf5, 0xf5));
    file_y += 12;
    DEFAULT_FONT.draw_text(fb, x + 8, file_y, "kernel/", Color::rgb(0, 0, 200), Color::rgb(0xf5, 0xf5, 0xf5));
    file_y += 12;
    DEFAULT_FONT.draw_text(fb, x + 8, file_y, "etc/", Color::rgb(0, 0, 200), Color::rgb(0xf5, 0xf5, 0xf5));
    file_y += 12;
    DEFAULT_FONT.draw_text(fb, x + 8, file_y, "readme.txt", Color::BLACK, Color::rgb(0xf5, 0xf5, 0xf5));
}

unsafe fn render_settings_content(fb: &mut Framebuffer, x: u32, y: u32, w: u32, h: u32) {
    fb.fill_rect(x, y, w, h, Color::rgb(0xf0, 0xf0, 0xf0));

    let mut set_y = y + 4;
    DEFAULT_FONT.draw_text(fb, x + 4, set_y, "RustOS System Settings", Color::BLACK, Color::rgb(0xf0, 0xf0, 0xf0));
    set_y += 14;

    DEFAULT_FONT.draw_text(fb, x + 8, set_y, "Display: 1024x768 RGBA", Color::BLACK, Color::rgb(0xf0, 0xf0, 0xf0));
    set_y += 12;
    DEFAULT_FONT.draw_text(fb, x + 8, set_y, "GPU: Bochs/VirtIO", Color::BLACK, Color::rgb(0xf0, 0xf0, 0xf0));
    set_y += 12;
    DEFAULT_FONT.draw_text(fb, x + 8, set_y, "Memory: OK", Color::BLACK, Color::rgb(0xf0, 0xf0, 0xf0));
}

unsafe fn render_help_content(fb: &mut Framebuffer, x: u32, y: u32, w: u32, h: u32) {
    fb.fill_rect(x, y, w, h, Color::rgb(0xf5, 0xf5, 0xff));

    let mut help_y = y + 4;
    DEFAULT_FONT.draw_text(fb, x + 4, help_y, "Welcome to RustOS Deck", Color::rgb(0x20, 0x60, 0xc0), Color::rgb(0xf5, 0xf5, 0xff));
    help_y += 14;

    DEFAULT_FONT.draw_text(fb, x + 8, help_y, "A minimal GUI desktop in Rust", Color::BLACK, Color::rgb(0xf5, 0xf5, 0xff));
    help_y += 12;
    DEFAULT_FONT.draw_text(fb, x + 8, help_y, "Click taskbar buttons to open apps", Color::BLACK, Color::rgb(0xf5, 0xf5, 0xff));
    help_y += 12;
    DEFAULT_FONT.draw_text(fb, x + 8, help_y, "Drag windows to move them", Color::BLACK, Color::rgb(0xf5, 0xf5, 0xff));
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
    let (w, h, s) = gpu_dimensions();
    if w > 0 && h > 0 {
        winmgr_init(w, h);
    }

    // Map Bochs framebuffer device memory (3MB) into kernel space if needed
    let fb_phys = gpu_fb_phys();
    if fb_phys == 0xfd000000 {
        // Map 768 pages (3MB) for the Bochs FB
        // Use map_mmio for each page to ensure proper device memory flags (uncached)
        let mut mapped_count = 0u32;
        for page_offset in (0..768 * 4096).step_by(4096) {
            if map_mmio(fb_phys + page_offset as u64).is_some() {
                mapped_count += 1;
            }
        }
        com1_write_string("[RENDER] Bochs FB: mapped ");
        com1_write_hex(mapped_count as u64);
        com1_write_string(" pages (");
        com1_write_hex((mapped_count * 4096) as u64);
        com1_write_string(" bytes)\n");

        // Diagnostic: test with horizontal stripes and read-back verification
        unsafe {
            let mut fb = Framebuffer::from_phys(fb_phys, w, h, s);

            // Write a test pixel and read it back to verify framebuffer is accessible
            fb.set_pixel(10, 10, Color::WHITE);
            let offset = ((10u32 + 10u32 * (s / 4)) as usize);
            let pixel_ptr = (fb.pixels as *const u32).add(offset);
            let readback = core::ptr::read_volatile(pixel_ptr);
            com1_write_string("[RENDER] Framebuffer accessible: wrote=");
            com1_write_hex(Color::WHITE.to_u32() as u64);
            com1_write_string(" read=");
            com1_write_hex(readback as u64);
            com1_write_string(" ");
            com1_write_string(if readback == Color::WHITE.to_u32() { "OK" } else { "FAIL" });
            com1_write_string("\n");

            // Write horizontal stripes: alternating rows of red/blue to test stride
            for y in 0..h {
                let color = if (y / 32) % 2 == 0 { Color::RED } else { Color::BLUE };
                fb.h_line(0, y, w, color);
            }
            com1_write_string("[RENDER] Horizontal stripes: stride=");
            com1_write_hex(s as u64);
            com1_write_string(" w=");
            com1_write_hex(w as u64);
            com1_write_string(" h=");
            com1_write_hex(h as u64);
            com1_write_string("\n");
        }
    }
}

pub extern "C" fn render_loop() {
    let (w, h, s) = gpu_dimensions();
    if w == 0 || h == 0 {
        loop { sleep_ticks(1); }
    }

    // Slower update to reduce flickering
    loop {
        unsafe {
            let mut fb = Framebuffer::from_phys(gpu_fb_phys(), w, h, s);
            render_desktop(&mut fb);
        }
        sleep_ticks(30);  // 10x slower than before
    }
}
