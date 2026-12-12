#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

// ---- interrupt-safe critical sections ----
pub fn irq_save() -> u64 {
    let f: u64;
    unsafe { core::arch::asm!("pushfq", "pop {}", "cli", out(reg) f) };
    f
}
/// Are hardware interrupts currently enabled? (Sleeping is only legal when they are.)
pub fn irqs_enabled() -> bool {
    let f: u64;
    unsafe { core::arch::asm!("pushfq", "pop {}", out(reg) f) };
    f & 0x200 != 0
}
pub fn irq_restore(f: u64) {
    if f & 0x200 != 0 { unsafe { core::arch::asm!("sti") } }
}

pub unsafe fn outb(port: u16, val: u8) {
    core::arch::asm!("out dx, al", in("dx") port, in("al") val, options(nomem, nostack, preserves_flags));
}

pub unsafe fn inb(port: u16) -> u8 {
    let val: u8;
    core::arch::asm!("in al, dx", in("dx") port, out("al") val, options(nomem, nostack, preserves_flags));
    val
}


pub unsafe fn outw(port: u16, val: u16) {
    core::arch::asm!("out dx, ax", in("dx") port, in("ax") val, options(nomem, nostack, preserves_flags));
}
pub unsafe fn inw(port: u16) -> u16 {
    let val: u16;
    core::arch::asm!("in ax, dx", in("dx") port, out("ax") val, options(nomem, nostack, preserves_flags));
    val
}
pub unsafe fn outl(port: u16, val: u32) {
    core::arch::asm!("out dx, eax", in("dx") port, in("eax") val, options(nomem, nostack, preserves_flags));
}
pub unsafe fn inl(port: u16) -> u32 {
    let val: u32;
    core::arch::asm!("in eax, dx", in("dx") port, out("eax") val, options(nomem, nostack, preserves_flags));
    val
}

use core::sync::atomic::{AtomicU8, AtomicUsize, Ordering};

/// Lock-free single-producer/single-consumer byte queue (IRQ handler pushes, a thread pops). No unsafe, no static mut.
pub struct ByteRing<const N: usize> {
    buf: [AtomicU8; N],
    head: AtomicUsize,
    tail: AtomicUsize,
}

impl<const N: usize> ByteRing<N> {
    pub const fn new() -> Self {
        ByteRing { buf: [const { AtomicU8::new(0) }; N], head: AtomicUsize::new(0), tail: AtomicUsize::new(0) }
    }
    /// Returns false (dropping the byte) if the queue is full.
    pub fn push(&self, b: u8) -> bool {
        let h = self.head.load(Ordering::Relaxed);
        let next = (h + 1) % N;
        if next == self.tail.load(Ordering::Acquire) { return false; }
        self.buf[h].store(b, Ordering::Relaxed);
        self.head.store(next, Ordering::Release);
        true
    }
    pub fn pop(&self) -> Option<u8> {
        let t = self.tail.load(Ordering::Relaxed);
        if t == self.head.load(Ordering::Acquire) { return None; }
        let b = self.buf[t].load(Ordering::Relaxed);
        self.tail.store((t + 1) % N, Ordering::Release);
        Some(b)
    }
}

pub static SERIAL_IN: ByteRing<256> = ByteRing::new();
pub static KBD_IN: ByteRing<64> = ByteRing::new();

/// Circular kernel log (everything printed to the console is mirrored here). Safe: atomics only.
pub struct LogBuf<const N: usize> {
    buf: [AtomicU8; N],
    pos: AtomicUsize, // total bytes ever written
}

impl<const N: usize> LogBuf<N> {
    pub const fn new() -> Self { LogBuf { buf: [const { AtomicU8::new(0) }; N], pos: AtomicUsize::new(0) } }
    pub fn push(&self, b: u8) {
        let p = self.pos.fetch_add(1, Ordering::Relaxed);
        self.buf[p % N].store(b, Ordering::Relaxed);
    }
    /// Total bytes ever written.
    pub fn pos(&self) -> usize { self.pos.load(Ordering::Relaxed) }
    /// Bytes written since position `from` (oldest first); if more than N were written the oldest are gone.
    pub fn since(&self, from: usize) -> alloc::vec::Vec<u8> {
        let p = self.pos.load(Ordering::Relaxed);
        let start = from.max(p.saturating_sub(N));
        (start..p).map(|i| self.buf[i % N].load(Ordering::Relaxed)).collect()
    }
    /// The retained log, oldest byte first (at most N bytes).
    pub fn snapshot(&self) -> alloc::vec::Vec<u8> {
        let p = self.pos.load(Ordering::Relaxed);
        let (start, len) = if p > N { (p - N, N) } else { (0, p) };
        (start..start + len).map(|i| self.buf[i % N].load(Ordering::Relaxed)).collect()
    }
}

pub static KLOG: LogBuf<16384> = LogBuf::new();
