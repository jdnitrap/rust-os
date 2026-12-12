#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;
use core::sync::atomic::{AtomicUsize, Ordering};

/// Next byte received on COM1 (filled by the IRQ4 handler).
pub fn com1_read_byte() -> Option<u8> { SERIAL_IN.pop() }

/// IRQ4: drain the UART; Ctrl-C (0x03) is not queued but interrupts foreground processes.
pub fn serial_irq() {
    while unsafe { inb(0x3F8 + 5) } & 1 != 0 {
        let c = unsafe { inb(0x3F8) };
        if c == 3 { ctrl_c(); continue; }
        SERIAL_IN.push(c);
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
    KLOG.push(byte);
    vga_putc(byte);
}

// ---- VGA text console (80x25) ----
static CUR_ROW: AtomicUsize = AtomicUsize::new(0);
static CUR_COL: AtomicUsize = AtomicUsize::new(0);

pub fn vga_clear() {
    let vga = pptr::<u16>(0xb8000);
    for i in 0..80 * 25 {
        unsafe { vga.add(i).write_volatile(0x0F20) };
    }
    CUR_ROW.store(0, Ordering::Relaxed);
    CUR_COL.store(0, Ordering::Relaxed);
}

pub fn vga_scroll() {
    let vga = pptr::<u16>(0xb8000);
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
    let vga = pptr::<u16>(0xb8000);
    let mut row = CUR_ROW.load(Ordering::Relaxed);
    let mut col = CUR_COL.load(Ordering::Relaxed);
    match c {
        b'\n' => { col = 0; row += 1; }
        b'\r' => { col = 0; }
        8 => { if col > 0 { col -= 1; } }
        c => {
            if row < 25 { unsafe { vga.add(row * 80 + col).write_volatile(0x0F00 | c as u16) }; }
            col += 1;
            if col >= 80 { col = 0; row += 1; }
        }
    }
    if row >= 25 {
        vga_scroll();
        row = 24;
    }
    CUR_ROW.store(row, Ordering::Relaxed);
    CUR_COL.store(col, Ordering::Relaxed);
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

