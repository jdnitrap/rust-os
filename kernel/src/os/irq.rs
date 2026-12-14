#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

pub static TICKS: AtomicU64 = AtomicU64::new(0);
pub static RESCHED: AtomicBool = AtomicBool::new(false);
pub static PREEMPT: AtomicBool = AtomicBool::new(false);

pub fn ticks() -> u64 { TICKS.load(Ordering::Relaxed) }

/// Hardware interrupts taken, by source: 0 timer, 1 keyboard, 2 serial, 3 anything else (should stay 0 on QEMU).
pub static IRQ_COUNT: [AtomicU64; 5] = [const { AtomicU64::new(0) }; 5];
pub fn irq_counts() -> [u64; 5] { [IRQ_COUNT[0].load(Ordering::Relaxed), IRQ_COUNT[1].load(Ordering::Relaxed), IRQ_COUNT[2].load(Ordering::Relaxed), IRQ_COUNT[3].load(Ordering::Relaxed), IRQ_COUNT[4].load(Ordering::Relaxed)] }

pub fn irq_handler(vec: u64) {
    IRQ_COUNT[match vec { 32 => 0, 33 => 1, 36 => 2, 44 => 4, _ => 3 }].fetch_add(1, Ordering::Relaxed);
    unsafe {
        if vec == 32 {
            TICKS.fetch_add(1, Ordering::Relaxed);
        } else if vec == 33 {
            kbd_irq();
        } else if vec == 36 {
            serial_irq();
        } else if vec == 44 {
            mouse_irq();
        }
        if vec >= 40 {
            outb(0xA0, 0x20);
        }
        outb(0x20, 0x20);
        let force = RESCHED.swap(false, Ordering::Relaxed);
        if force || (vec == 32 && PREEMPT.load(Ordering::Relaxed) && ticks() % 5 == 0) {
            schedule();
        }
        // The interrupted task was killed (e.g. Ctrl-C) and nothing else was runnable: idle until it is.
        while cur_task().state == T_DEAD {
            schedule();
            core::arch::asm!("sti", "hlt", "cli", options(nostack));
        }
    }
}

pub fn i8042_wait_write() { unsafe { while inb(0x64) & 2 != 0 {} } }
pub fn i8042_wait_read() { unsafe { while inb(0x64) & 1 == 0 {} } }

/// Wait for i8042 to have data with timeout (max 10000 polls = ~1ms on modern CPU)
fn i8042_wait_read_timeout(timeout: u32) -> bool {
    unsafe {
        for _ in 0..timeout {
            if inb(0x64) & 1 != 0 { return true; }
        }
    }
    false
}

pub fn kbd_init() {
    unsafe {
        while inb(0x64) & 1 != 0 { let _ = inb(0x60); } // flush
        i8042_wait_write(); outb(0x64, 0xAE);           // enable port 1 (keyboard)
        i8042_wait_write(); outb(0x64, 0xA8);           // enable port 2 (mouse)
        i8042_wait_write(); outb(0x64, 0x20);           // read config
        i8042_wait_read();
        let cfg = inb(0x60);
        let cfg = (cfg | 0x03) & !0x10;                 // IRQ1 + IRQ12 on, clock on
        i8042_wait_write(); outb(0x64, 0x60);
        i8042_wait_write(); outb(0x60, cfg);

        // Initialize mouse with timeout (never hang boot)
        const MOUSE_TIMEOUT: u32 = 50000;

        i8042_wait_write(); outb(0x64, 0xD4);           // next byte is for mouse
        i8042_wait_write(); outb(0x60, 0xF6);           // reset mouse

        if i8042_wait_read_timeout(MOUSE_TIMEOUT) {
            let _ = inb(0x60);                          // ack
            if i8042_wait_read_timeout(MOUSE_TIMEOUT) {
                let _ = inb(0x60);                      // self-test result

                i8042_wait_write(); outb(0x64, 0xD4);   // next byte is for mouse
                i8042_wait_write(); outb(0x60, 0xF4);   // enable mouse
                if i8042_wait_read_timeout(MOUSE_TIMEOUT) {
                    let _ = inb(0x60);                  // ack — mouse ready
                    com1_write_string("[INPUT] PS/2 mouse ready\n");
                } else {
                    com1_write_string("[INPUT] PS/2 mouse enable timeout\n");
                }
            } else {
                com1_write_string("[INPUT] PS/2 mouse self-test timeout\n");
            }
        } else {
            com1_write_string("[INPUT] PS/2 mouse reset timeout (OK with USB-only)\n");
        }
    }
}

pub fn pic_pit_init() {
    kbd_init();
    unsafe {
        outb(0x20, 0x11); outb(0xA0, 0x11);       // ICW1
        outb(0x21, 32);   outb(0xA1, 40);         // ICW2 vector offsets
        outb(0x21, 4);    outb(0xA1, 2);          // ICW3
        outb(0x21, 1);    outb(0xA1, 1);          // ICW4
        outb(0x21, 0xEC); outb(0xA1, 0xEF);       // unmask IRQ0, IRQ1, IRQ4 (COM1); unmask IRQ12 (mouse)
        let div: u16 = 11932;                     // ~100 Hz
        outb(0x43, 0x36);
        outb(0x40, (div & 0xff) as u8);
        outb(0x40, (div >> 8) as u8);
    }
}

#[no_mangle]
pub extern "C" fn exception_handler(f: &mut TrapFrame) {
    let (vec, err, rip) = (f.vec, f.err, f.rip);
    if vec == 0x80 {
        syscall_dispatch(f);
        return;
    }
    if vec >= 32 {
        irq_handler(vec);
        if f.cs & 3 == 3 { deliver_signals(f); }
        return;
    }
    if vec == 3 {
        com1_write_string("[BP]\n");
        return;
    }
    if vec == 14 {
        com1_write_string("PAGE FAULT addr=");
        com1_write_hex(read_cr2());
    } else {
        com1_write_string("EXCEPTION vec=");
        com1_write_hex(vec);
    }
    com1_write_string(" err=");
    com1_write_hex(err);
    com1_write_string(" rip=");
    com1_write_hex(rip);
    com1_write_string("\n");
    unsafe {
        if current() != 0 {
            // kill only the faulting thread and switch away (never returns here)
            event(EV_FAULT, current() as u64, if vec == 14 { read_cr2() } else { rip });
            mark_dead(current(), Some(139));
            com1_write_string("thread killed\n");
            // switch away for good; if nothing else is runnable yet, idle (IF=1) until something is
            loop {
                schedule();
                core::arch::asm!("sti", "hlt", "cli", options(nostack));
            }
        }
    }
    loop {
        unsafe { core::arch::asm!("hlt", options(nomem, nostack)) }
    }
}


