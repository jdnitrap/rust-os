#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;
use alloc::collections::VecDeque;

// GUI input event system (Phase 1: Display Foundation + Input)
// Abstracts keyboard/mouse events for window manager and applications

#[derive(Clone, Copy, Debug)]
pub enum InputEvent {
    // Keyboard events
    KeyPress { code: u32, ch: u8, shift: bool, ctrl: bool },
    KeyRelease { code: u32 },

    // Mouse events
    MouseMove { x: i32, y: i32 },
    MousePress { button: u8, x: i32, y: i32 },
    MouseRelease { button: u8, x: i32, y: i32 },
}

/// Input event queue (thread-safe, polled by window manager)
static INPUT_QUEUE: SpinLock<VecDeque<InputEvent>> = SpinLock::new(VecDeque::new());

/// Current mouse state (for move tracking)
static mut MOUSE_X: i32 = 512;
static mut MOUSE_Y: i32 = 384;
static mut MOUSE_BTN: u8 = 0;

/// Maximum events in queue before dropping oldest
const INPUT_QUEUE_MAX: usize = 1024;

/// Push a keyboard event to the input queue
pub fn input_key(code: u32, ch: u8, shift: bool, ctrl: bool) {
    let mut queue = INPUT_QUEUE.lock();
    if queue.len() >= INPUT_QUEUE_MAX { queue.pop_front(); }
    queue.push_back(InputEvent::KeyPress { code, ch, shift, ctrl });
}

/// Push a mouse move event to the input queue
pub fn input_mouse_move(x: i32, y: i32) {
    unsafe {
        MOUSE_X = x;
        MOUSE_Y = y;
    }
    let mut queue = INPUT_QUEUE.lock();
    if queue.len() >= INPUT_QUEUE_MAX { queue.pop_front(); }
    queue.push_back(InputEvent::MouseMove { x, y });
}

/// Push a mouse button press to the input queue
pub fn input_mouse_press(button: u8, x: i32, y: i32) {
    unsafe { MOUSE_BTN |= 1 << button; }
    let mut queue = INPUT_QUEUE.lock();
    if queue.len() >= INPUT_QUEUE_MAX { queue.pop_front(); }
    queue.push_back(InputEvent::MousePress { button, x, y });
}

/// Push a mouse button release to the input queue
pub fn input_mouse_release(button: u8, x: i32, y: i32) {
    unsafe { MOUSE_BTN &= !(1 << button); }
    let mut queue = INPUT_QUEUE.lock();
    if queue.len() >= INPUT_QUEUE_MAX { queue.pop_front(); }
    queue.push_back(InputEvent::MouseRelease { button, x, y });
}

/// Get current mouse position
pub fn input_mouse_pos() -> (i32, i32) {
    unsafe { (MOUSE_X, MOUSE_Y) }
}

/// Get current mouse button state
pub fn input_mouse_buttons() -> u8 {
    unsafe { MOUSE_BTN }
}

/// Poll next input event (non-blocking)
pub fn input_poll() -> Option<InputEvent> {
    INPUT_QUEUE.lock().pop_front()
}

/// Clear all pending input events
pub fn input_flush() {
    INPUT_QUEUE.lock().clear();
}

/// Get number of pending events
pub fn input_pending() -> usize {
    INPUT_QUEUE.lock().len()
}
