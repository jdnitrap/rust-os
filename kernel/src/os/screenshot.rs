#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

// Screenshot Tool: capture screen to ~/screenshots/
// - Ctrl+Print or menu button to capture
// - Save with timestamp to ~/screenshots/screenshot_YYYYMMDD_HHMMSS.ppm
// - Show preview of captured image
// - Toast notification: "Screenshot saved"

pub struct ScreenshotTool {
    pub window_id: Option<WindowId>,
    pub last_screenshot_path: alloc::string::String,
    pub preview_visible: bool,
}

impl ScreenshotTool {
    pub fn new() -> Self {
        ScreenshotTool {
            window_id: None,
            last_screenshot_path: alloc::string::String::new(),
            preview_visible: false,
        }
    }

    pub fn capture_screen(&mut self, fb: &Framebuffer) -> Result<(), &'static str> {
        // Generate timestamp-based filename
        let (y, mo, d, h, mi, se) = {
            let ut = unix_time();
            civil_from_unix(ut)
        };

        let filename = alloc::format!(
            "screenshot_{:04}{:02}{:02}_{:02}{:02}{:02}.ppm",
            y, mo, d, h, mi, se
        );

        let filepath = alloc::format!("/home/screenshots/{}", filename);

        // Ensure directory exists
        let _ = vfs_mkdir("/home/screenshots");

        // Create PPM file (simple format: P6 header + raw RGB data)
        let mut ppm_data = alloc::vec::Vec::new();

        // PPM header
        let header = alloc::format!("P6\n{} {}\n255\n", fb.width, fb.height);
        ppm_data.extend_from_slice(header.as_bytes());

        // Raw framebuffer data (convert RGBA to RGB)
        unsafe {
            let fb_ptr = fb.pixels as *const u32;
            for y in 0..fb.height {
                for x in 0..fb.width {
                    let idx = (y * fb.stride / 4 + x) as usize;
                    let pixel = core::ptr::read(fb_ptr.add(idx));

                    // Extract RGBA
                    let r = (pixel >> 0) as u8;
                    let g = (pixel >> 8) as u8;
                    let b = (pixel >> 16) as u8;

                    ppm_data.push(r);
                    ppm_data.push(g);
                    ppm_data.push(b);
                }
            }
        }

        // Write to file using VFS (flag 1 = write/create)
        match vfs_open(&filepath, 1) {
            Some(mut fd) => {
                match fd_write(&mut fd, &ppm_data) {
                    Some(_) => {
                        self.last_screenshot_path = filepath;
                        self.preview_visible = true;
                        Ok(())
                    }
                    None => Err("Failed to write screenshot"),
                }
            }
            None => Err("Failed to create screenshot file"),
        }
    }

    pub fn show_preview(&self) {
        // Display a small preview in a window
        // This would render a scaled-down version of the screenshot
    }

    pub fn hide_preview(&mut self) {
        self.preview_visible = false;
    }

    pub fn get_last_screenshot(&self) -> &str {
        &self.last_screenshot_path
    }
}

// Global screenshot tool instance
static SCREENSHOT_TOOL: SpinLock<Option<ScreenshotTool>> = SpinLock::new(None);

pub fn screenshot_init() {
    let mut tool = SCREENSHOT_TOOL.lock();
    *tool = Some(ScreenshotTool::new());
}

pub fn screenshot_capture(fb: &Framebuffer) -> Result<(), &'static str> {
    let mut tool = SCREENSHOT_TOOL.lock();
    if let Some(ref mut st) = *tool {
        st.capture_screen(fb)
    } else {
        Err("Screenshot tool not initialized")
    }
}

pub fn screenshot_path() -> alloc::string::String {
    let tool = SCREENSHOT_TOOL.lock();
    tool.as_ref()
        .map(|s| s.last_screenshot_path.clone())
        .unwrap_or_default()
}

pub fn screenshot_mut<F, R>(f: F) -> R
where
    F: FnOnce(&mut ScreenshotTool) -> R,
    R: Default,
{
    let mut tool = SCREENSHOT_TOOL.lock();
    tool.as_mut().map_or(R::default(), f)
}

pub fn screenshot_get<F, R>(f: F) -> R
where
    F: FnOnce(&ScreenshotTool) -> R,
    R: Default,
{
    let tool = SCREENSHOT_TOOL.lock();
    tool.as_ref().map_or(R::default(), f)
}

// Toast notification display
pub fn show_toast(message: &str) {
    // This would display a temporary notification
    // For now, just log it
    kprintln!("[TOAST] {}", message);
}

// Hotkey handler: Ctrl+Print to take screenshot
pub fn handle_screenshot_hotkey(fb: &Framebuffer) {
    if let Ok(()) = screenshot_capture(fb) {
        show_toast("Screenshot saved");
    }
}
