#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

pub static mut SER_BUF: [u8; 256] = [0; 256];
pub static mut SER_HEAD: usize = 0;
pub static mut SER_TAIL: usize = 0;

/// Next byte received on COM1 (filled by the IRQ4 handler).
pub fn com1_read_byte() -> Option<u8> {
    unsafe {
        let tail = core::ptr::read_volatile(&raw const SER_TAIL);
        if tail == core::ptr::read_volatile(&raw const SER_HEAD) { return None; }
        let c = SER_BUF[tail];
        core::ptr::write_volatile(&raw mut SER_TAIL, (tail + 1) % 256);
        Some(c)
    }
}

/// IRQ4: drain the UART; Ctrl-C (0x03) is not queued but interrupts foreground processes.
pub fn serial_irq() {
    unsafe {
        while inb(0x3F8 + 5) & 1 != 0 {
            let c = inb(0x3F8);
            if c == 3 { ctrl_c(); continue; }
            let h = SER_HEAD;
            let next = (h + 1) % 256;
            if next != SER_TAIL { SER_BUF[h] = c; core::ptr::write_volatile(&raw mut SER_HEAD, next); }
        }
    }
}

pub fn com1_init() {
    const COM1_PORT: u16 = 0x3F8;
    unsafe {
        outb(COM1_PORT + 1, 0x00); // disable interrupts
        outb(COM1_PORT + 3, 0x80); // DLAB on
        outb(COM1_PORT + 0, 0x03); // divisor lo (38400 baud)
        outb(COM1_PORT + 1, 0x00); // divisor hi
        outb(COM1_PORT + 3, 0x03); // 8N1
        outb(COM1_PORT + 2, 0xC7); // FIFO
        outb(COM1_PORT + 4, 0x0B); // OUT2|DTR|RTS
        outb(COM1_PORT + 1, 0x01); // enable RX interrupt (IRQ4)
    }
}

pub fn com1_write_byte(byte: u8) {
    const COM1_PORT: u16 = 0x3F8;
    unsafe {
        while inb(COM1_PORT + 5) & 0x20 == 0 {}
        outb(COM1_PORT, byte);
    }
    vga_putc(byte);
}

// ---- VGA text console (80x25) ----
pub static mut CUR_ROW: usize = 0;
pub static mut CUR_COL: usize = 0;

pub fn vga_clear() {
    let vga = 0xb8000 as *mut u16;
    for i in 0..80 * 25 {
        unsafe { vga.add(i).write_volatile(0x0F20) };
    }
    unsafe { CUR_ROW = 0; CUR_COL = 0; }
}

pub fn vga_scroll() {
    let vga = 0xb8000 as *mut u16;
    unsafe {
        for i in 0..80 * 24 {
            vga.add(i).write_volatile(vga.add(i + 80).read_volatile());
        }
        for i in 80 * 24..80 * 25 {
            vga.add(i).write_volatile(0x0F20);
        }
    }
}

pub fn vga_putc(c: u8) {
    let vga = 0xb8000 as *mut u16;
    unsafe {
        match c {
            b'\n' => { CUR_COL = 0; CUR_ROW += 1; }
            b'\r' => { CUR_COL = 0; }
            8 => { if CUR_COL > 0 { CUR_COL -= 1; } }
            c => {
                vga.add(CUR_ROW * 80 + CUR_COL).write_volatile(0x0F00 | c as u16);
                CUR_COL += 1;
                if CUR_COL >= 80 { CUR_COL = 0; CUR_ROW += 1; }
            }
        }
        if CUR_ROW >= 25 {
            vga_scroll();
            CUR_ROW = 24;
        }
    }
}

pub fn com1_write_string(s: &str) {
    let f = irq_save();
    for &byte in s.as_bytes() {
        com1_write_byte(byte);
    }
    irq_restore(f);
}

pub fn com1_write_hex(mut v: u64) {
    com1_write_string("0x");
    for i in (0..16).rev() {
        let d = ((v >> (i * 4)) & 0xf) as u8;
        com1_write_byte(if d < 10 { b'0' + d } else { b'a' + d - 10 });
    }
    v = 0;
    let _ = v;
}

pub fn com1_write_dec(mut v: u64) {
    let mut b = [0u8; 20];
    let mut i = 20;
    if v == 0 { com1_write_byte(b'0'); return; }
    while v > 0 { i -= 1; b[i] = b'0' + (v % 10) as u8; v /= 10; }
    for &c in &b[i..] { com1_write_byte(c); }
}


/// Next input byte from serial or the PS/2 keyboard.
pub fn console_getc() -> Option<u8> {
    com1_read_byte().or_else(kbd_read)
}

/// `core::fmt` sink for the console (serial + VGA).
pub struct Console;
impl core::fmt::Write for Console {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        com1_write_string(s);
        Ok(())
    }
}

