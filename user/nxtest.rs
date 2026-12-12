#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn run_ret(code: *mut u8) {
    // x86 "ret" -- executing it from a data page must fault when NX is enforced
    unsafe { core::ptr::write_volatile(code, 0xC3); }
    let f: extern "C" fn() = unsafe { core::mem::transmute(code) };
    f();
}
fn main() {
    let mut a = [0u8; 8];
    let n = getarg(&mut a);
    let what = core::str::from_utf8(&a[..n]).unwrap_or("");
    match what {
        "stack" => { let mut buf = [0u8; 16]; write("  [nxtest] executing from the stack...\n"); run_ret(buf.as_mut_ptr()); }
        "heap" => {
            let p = sbrk(4096).expect("sbrk");
            write("  [nxtest] executing from the heap...\n");
            run_ret(p);
        }
        "data" => {
            static mut BUF: [u8; 16] = [0; 16];
            write("  [nxtest] executing from .data...\n");
            run_ret(core::ptr::addr_of_mut!(BUF) as *mut u8);
        }
        _ => {
            // control: calling a normal function still works
            let f: extern "C" fn() = ok_fn;
            f();
            write("  [nxtest] normal code executes fine\n");
            return;
        }
    }
    write("  [nxtest] NOT PROTECTED: execution succeeded\n");
}
extern "C" fn ok_fn() {}
