#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;
use alloc::vec::Vec;

// Window manager (Phase 2: Display Foundation + Window Management)
// Manages windows, event dispatch, rendering, and Z-order

#[derive(Clone, Copy, Debug)]
pub enum WindowEvent {
    Create,
    Close,
    Paint,
    KeyDown { ch: u8, shift: bool, ctrl: bool },
    KeyUp { code: u32 },
    MouseMove { x: i32, y: i32 },
    MouseDown { button: u8, x: i32, y: i32 },
    MouseUp { button: u8, x: i32, y: i32 },
}

/// Window handle (opaque ID)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowId(u32);

/// Window state
#[derive(Clone, Debug)]
pub struct Window {
    pub id: WindowId,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub title: alloc::string::String,
    pub visible: bool,
    pub focused: bool,
    pub flags: u32,  // various window flags
}

impl Window {
    pub fn new(id: WindowId, title: alloc::string::String, x: i32, y: i32, width: u32, height: u32) -> Self {
        Window {
            id,
            x,
            y,
            width,
            height,
            title,
            visible: true,
            focused: false,
            flags: 0,
        }
    }

    /// Check if point (px, py) is inside this window
    pub fn contains_point(&self, px: i32, py: i32) -> bool {
        px >= self.x && px < self.x + self.width as i32 &&
        py >= self.y && py < self.y + self.height as i32
    }
}

/// Window manager state
pub struct WindowManager {
    windows: Vec<Window>,
    next_id: u32,
    focused_window: Option<WindowId>,
    framebuffer_width: u32,
    framebuffer_height: u32,
}

impl WindowManager {
    pub fn new(fb_width: u32, fb_height: u32) -> Self {
        WindowManager {
            windows: Vec::new(),
            next_id: 1,
            focused_window: None,
            framebuffer_width: fb_width,
            framebuffer_height: fb_height,
        }
    }

    /// Create a new window
    pub fn create_window(&mut self, title: alloc::string::String, x: i32, y: i32, width: u32, height: u32) -> WindowId {
        let id = WindowId(self.next_id);
        self.next_id += 1;
        let mut window = Window::new(id, title, x, y, width, height);
        window.focused = self.focused_window.is_none();
        self.windows.push(window);
        if self.focused_window.is_none() {
            self.focused_window = Some(id);
        }
        id
    }

    /// Close a window by ID
    pub fn close_window(&mut self, id: WindowId) {
        self.windows.retain(|w| w.id != id);
        if self.focused_window == Some(id) {
            self.focused_window = self.windows.last().map(|w| w.id);
        }
    }

    /// Get window by ID (mutable)
    pub fn get_window_mut(&mut self, id: WindowId) -> Option<&mut Window> {
        self.windows.iter_mut().find(|w| w.id == id)
    }

    /// Get window by ID (immutable)
    pub fn get_window(&self, id: WindowId) -> Option<&Window> {
        self.windows.iter().find(|w| w.id == id)
    }

    /// Set focus to a window
    pub fn set_focus(&mut self, id: WindowId) {
        if self.windows.iter().any(|w| w.id == id) {
            // Unfocus current
            if let Some(old_id) = self.focused_window {
                if let Some(w) = self.windows.iter_mut().find(|w| w.id == old_id) {
                    w.focused = false;
                }
            }
            // Focus new
            if let Some(w) = self.windows.iter_mut().find(|w| w.id == id) {
                w.focused = true;
            }
            self.focused_window = Some(id);
        }
    }

    /// Find window at point (for mouse clicks)
    pub fn window_at(&self, x: i32, y: i32) -> Option<WindowId> {
        // Return topmost (last in list) window at this point
        self.windows.iter().rev().find(|w| w.visible && w.contains_point(x, y)).map(|w| w.id)
    }

    /// Handle input event and dispatch to appropriate window
    pub fn handle_event(&mut self, event: InputEvent) -> Option<WindowId> {
        match event {
            InputEvent::KeyPress { code: _, ch, shift, ctrl } => {
                if let Some(id) = self.focused_window {
                    return Some(id);
                }
            }
            InputEvent::MousePress { button: _, x, y } => {
                if let Some(id) = self.window_at(x, y) {
                    self.set_focus(id);
                    return Some(id);
                }
            }
            InputEvent::MouseMove { x, y } => {
                if let Some(id) = self.window_at(x, y) {
                    return Some(id);
                }
            }
            _ => {}
        }
        None
    }

    /// Get all visible windows in render order (bottom to top)
    pub fn visible_windows(&self) -> Vec<&Window> {
        self.windows.iter().filter(|w| w.visible).collect()
    }

    /// Mark a window for redraw
    pub fn invalidate_window(&mut self, id: WindowId) {
        if let Some(w) = self.get_window_mut(id) {
            // In a full implementation, this would queue a paint event
            // For now, we just track that redraw is needed
        }
    }
}

/// Global window manager instance
static WINMGR: SpinLock<Option<WindowManager>> = SpinLock::new(None);

/// Initialize window manager (call once at startup)
pub fn winmgr_init(fb_width: u32, fb_height: u32) {
    let mut mgr = WINMGR.lock();
    *mgr = Some(WindowManager::new(fb_width, fb_height));
}

/// Create a new window
pub fn winmgr_create_window(title: alloc::string::String, x: i32, y: i32, width: u32, height: u32) -> Option<WindowId> {
    let mut mgr = WINMGR.lock();
    mgr.as_mut().map(|m| m.create_window(title, x, y, width, height))
}

/// Close a window
pub fn winmgr_close_window(id: WindowId) {
    let mut mgr = WINMGR.lock();
    if let Some(m) = mgr.as_mut() {
        m.close_window(id);
    }
}

/// Set focus to a window
pub fn winmgr_set_focus(id: WindowId) {
    let mut mgr = WINMGR.lock();
    if let Some(m) = mgr.as_mut() {
        m.set_focus(id);
    }
}

/// Handle input event (dispatch to appropriate window)
pub fn winmgr_handle_event(event: InputEvent) -> Option<WindowId> {
    let mut mgr = WINMGR.lock();
    mgr.as_mut().and_then(|m| m.handle_event(event))
}

/// Get visible windows in render order
pub fn winmgr_visible_windows() -> Vec<Window> {
    let mgr = WINMGR.lock();
    mgr.as_ref()
        .map(|m| m.visible_windows().iter().map(|w| (*w).clone()).collect())
        .unwrap_or_default()
}

/// Mark window for redraw
pub fn winmgr_invalidate(id: WindowId) {
    let mut mgr = WINMGR.lock();
    if let Some(m) = mgr.as_mut() {
        m.invalidate_window(id);
    }
}

/// Main window manager event loop (call from main task)
pub fn winmgr_event_loop() {
    // Poll for input events and dispatch to windows
    loop {
        // Check for input
        if let Some(event) = input_poll() {
            winmgr_handle_event(event);
            // In full implementation: queue paint event for affected window
        }

        // Render all visible windows (double-buffering would go here)
        // For now, windows are rendered on-demand

        // Sleep a bit to avoid busy-waiting
        sleep_ticks(1);
    }
}
