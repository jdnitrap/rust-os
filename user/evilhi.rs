#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    // usage: evilhi low|kernel|direct   -- user code must not be able to touch ANY kernel memory
    let mut a = [0u8; 16]; let n = getarg(&mut a);
    let which = core::str::from_utf8(&a[..n]).unwrap_or("").trim();
    let addr: u64 = match which { "low" => 0x10_0000, "kernel" => 0xffff_ffff_8010_0000, "direct" => 0xffff_8000_0010_0000, _ => { write("usage: evilhi low|kernel|direct\n"); return; } };
    write("  [evilhi] reading "); write(which); write(" memory...\n");
    let v = unsafe { core::ptr::read_volatile(addr as *const u8) };
    write("  [evilhi] HOLE: read "); write_dec(v as u64); write("\n");
}
