#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

// ---------------- runtime GDT + TSS (IST1 for double fault) ----------------
#[repr(C, packed)]
pub struct Tss {
    _r0: u32,
    pub rsp: [u64; 3],
    _r1: u64,
    pub ist: [u64; 7],
    _r2: u64,
    _r3: u16,
    iopb: u16,
}

pub static mut TSS: Tss = Tss { _r0: 0, rsp: [0; 3], _r1: 0, ist: [0; 7], _r2: 0, _r3: 0, iopb: 104 };
pub static mut DF_STACK: [u8; 16384] = [0; 16384];
pub static mut GDT: [u64; 7] = [0; 7];

pub fn load_gdt() {
    unsafe {
        let top = core::ptr::addr_of!(DF_STACK) as u64 + 16384;
        TSS.ist[0] = top;
        let base = core::ptr::addr_of!(TSS) as u64;
        let limit = (core::mem::size_of::<Tss>() - 1) as u64;
        GDT[0] = 0;
        GDT[1] = 0x00209A0000000000; // 0x08 code64
        GDT[2] = 0x0000920000000000; // 0x10 data
        GDT[3] = 0x0000F20000000000; // 0x18 user data (sel 0x1b)
        GDT[4] = 0x0020FA0000000000; // 0x20 user code64 (sel 0x23)
        GDT[5] = (limit & 0xffff) | ((base & 0xffffff) << 16) | (0x89u64 << 40)
            | (((limit >> 16) & 0xf) << 48) | (((base >> 24) & 0xff) << 56);
        GDT[6] = base >> 32;
        let gdtr = Idtr { limit: (7 * 8 - 1) as u16, base: core::ptr::addr_of!(GDT) as u64 };
        core::arch::asm!(
            "lgdt [{g}]",
            "push 0x08",
            "lea {t}, [rip + 2f]",
            "push {t}",
            "retfq",
            "2:",
            "mov {t:x}, 0x10",
            "mov ss, {t:x}",
            "mov ds, {t:x}",
            "mov es, {t:x}",
            "mov {t:x}, 0x28",
            "ltr {t:x}",
            g = in(reg) &gdtr,
            t = out(reg) _,
        );
    }
}


