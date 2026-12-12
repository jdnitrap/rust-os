#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;
use core::sync::atomic::{AtomicBool, Ordering};

// ---- PS/2 keyboard (scancode set 1, US layout) ----
static SHIFT: AtomicBool = AtomicBool::new(false);
static CTRL: AtomicBool = AtomicBool::new(false);
static E0: AtomicBool = AtomicBool::new(false); // previous scancode was the 0xE0 extended prefix

pub const SC_NORMAL: &[u8; 58] = b"\0\x1b1234567890-=\x08\tqwertyuiop[]\n\0asdfghjkl;'`\0\\zxcvbnm,./\0*\0 ";
pub const SC_SHIFT: &[u8; 58] = b"\0\x1b!@#$%^&*()_+\x08\tQWERTYUIOP{}\n\0ASDFGHJKL:\"~\0|ZXCVBNM<>?\0*\0 ";

pub fn kbd_irq() {
    let sc = unsafe { inb(0x60) };
    if sc == 0xE0 { E0.store(true, Ordering::Relaxed); return; }
    if E0.swap(false, Ordering::Relaxed) {
        // extended keys -> the same ANSI sequences a serial terminal sends, so line editors work on both
        let seq: &[u8] = match sc {
            0x48 => b"\x1b[A", 0x50 => b"\x1b[B", 0x4D => b"\x1b[C", 0x4B => b"\x1b[D",
            0x47 => b"\x1b[H", 0x4F => b"\x1b[F", 0x53 => b"\x1b[3~",
            _ => b"",
        };
        for &b in seq { KBD_IN.push(b); }
        return;
    }
    match sc {
        0x2A | 0x36 => SHIFT.store(true, Ordering::Relaxed),
        0xAA | 0xB6 => SHIFT.store(false, Ordering::Relaxed),
        0x1D => CTRL.store(true, Ordering::Relaxed),
        0x9D => CTRL.store(false, Ordering::Relaxed),
        0x2E if CTRL.load(Ordering::Relaxed) => ctrl_c(),
        x if x < 58 => {
            let c = if SHIFT.load(Ordering::Relaxed) { SC_SHIFT[x as usize] } else { SC_NORMAL[x as usize] };
            if c != 0 { KBD_IN.push(c); }
        }
        _ => {}
    }
}

pub fn kbd_read() -> Option<u8> { KBD_IN.pop() }
