#![allow(unused_imports, dead_code)]
use super::*;
use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicU32, Ordering};

// Ticket spin lock with interrupts disabled while held. The *only* mutual-exclusion primitive that is correct on more than one CPU
// (`irq_save` alone protects against the timer interrupt on THIS cpu, nothing else). Fair (FIFO), detects self-deadlock.

pub struct SpinLock<T> {
    next: AtomicU32,
    serving: AtomicU32,
    owner: AtomicU32, // cpu id + 1 of the holder, 0 = free
    data: UnsafeCell<T>,
}

unsafe impl<T: Send> Sync for SpinLock<T> {}
unsafe impl<T: Send> Send for SpinLock<T> {}

pub struct SpinGuard<'a, T> { lock: &'a SpinLock<T>, flags: u64 }

impl<T> SpinLock<T> {
    pub const fn new(v: T) -> Self {
        SpinLock { next: AtomicU32::new(0), serving: AtomicU32::new(0), owner: AtomicU32::new(0), data: UnsafeCell::new(v) }
    }

    pub fn lock(&self) -> SpinGuard<'_, T> {
        let flags = irq_save();
        let me = cpu_id() as u32 + 1;
        if self.owner.load(Ordering::Relaxed) == me { panic!("SpinLock: recursive lock on cpu {}", me - 1); }
        let ticket = self.next.fetch_add(1, Ordering::Relaxed);
        while self.serving.load(Ordering::Acquire) != ticket { core::hint::spin_loop(); }
        self.owner.store(me, Ordering::Relaxed);
        SpinGuard { lock: self, flags }
    }
}

impl<T> core::ops::Deref for SpinGuard<'_, T> {
    type Target = T;
    fn deref(&self) -> &T { unsafe { &*self.lock.data.get() } }
}
impl<T> core::ops::DerefMut for SpinGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T { unsafe { &mut *self.lock.data.get() } }
}
impl<T> Drop for SpinGuard<'_, T> {
    fn drop(&mut self) {
        self.lock.owner.store(0, Ordering::Relaxed);
        self.lock.serving.fetch_add(1, Ordering::Release);
        irq_restore(self.flags);
    }
}
