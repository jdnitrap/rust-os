#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

// ---- PS/2 keyboard (scancode set 1, US layout) ----
pub static mut KBD_BUF: [u8; 64] = [0; 64];
pub static mut KBD_HEAD: usize = 0;
pub static mut KBD_TAIL: usize = 0;
pub static mut SHIFT: bool = false;
pub static mut CTRL: bool = false;

pub const SC_NORMAL: &[u8; 58] = b"\0\x1b1234567890-=\x08\tqwertyuiop[]\n\0asdfghjkl;'`\0\\zxcvbnm,./\0*\0 ";
pub const SC_SHIFT: &[u8; 58] = b"\0\x1b!@#$%^&*()_+\x08\tQWERTYUIOP{}\n\0ASDFGHJKL:\"~\0|ZXCVBNM<>?\0*\0 ";

pub fn kbd_irq() {
    unsafe {
        let sc = inb(0x60);
        match sc {
            0x2A | 0x36 => SHIFT = true,
            0xAA | 0xB6 => SHIFT = false,
            0x1D => CTRL = true,
            0x9D => CTRL = false,
            0x2E if CTRL => ctrl_c(),
            x if x < 58 => {
                let c = if SHIFT { SC_SHIFT[x as usize] } else { SC_NORMAL[x as usize] };
                if c != 0 {
                    let next = (KBD_HEAD + 1) % 64;
                    if next != KBD_TAIL {
                        KBD_BUF[KBD_HEAD] = c;
                        KBD_HEAD = next;
                    }
                }
            }
            _ => {}
        }
    }
}

pub fn kbd_read() -> Option<u8> {
    unsafe {
        if KBD_TAIL == KBD_HEAD { return None; }
        let c = KBD_BUF[KBD_TAIL];
        KBD_TAIL = (KBD_TAIL + 1) % 64;
        Some(c)
    }
}

