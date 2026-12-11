#![no_std]
#![no_main]

extern crate alloc;

#[link_section = ".multiboot"]
#[used]
static MULTIBOOT_HEADER: [u32; 3] = [
    0x1badb002,                    // magic
    3,                             // flags: page-align modules + memory map
    0x1badb002u32.wrapping_neg().wrapping_sub(3),  // checksum
];


// 32-bit Multiboot1 entry -> long mode. GRUB enters in 32-bit protected mode,
// paging off, so the 64-bit kernel needs this trampoline.

// kprint!/kprintln!: formatted console output (serial + VGA)
macro_rules! kprint {
    ($($arg:tt)*) => {{
        let f = $crate::os::irq_save();
        let _ = core::fmt::Write::write_fmt(&mut $crate::os::Console, format_args!($($arg)*));
        $crate::os::irq_restore(f);
    }};
}

macro_rules! kprintln {
    () => { kprint!("\n") };
    ($($arg:tt)*) => {{ kprint!($($arg)*); kprint!("\n"); }};
}

mod os;
use os::*;

#[no_mangle]
pub extern "C" fn kernel_main(mbi: u64) -> ! {
    com1_init();
    vga_clear();
    com1_write_string("[BOOT]\n");
    com1_write_string("RUST OS v0.1.0\n");
    com1_write_string("HALT\n");


    com1_write_string("[GDT]\n"); // GDT now loaded by the boot stub (64-bit long mode)
    com1_write_string("[LONG]\n");

    parse_memory_map(mbi);
    fs_init(mbi);
    mm_init();
    com1_write_string("[MM] usable KiB=");
    com1_write_dec(unsafe { TOTAL_RAM } / 1024);
    com1_write_string(" heap KiB=");
    com1_write_dec((heap_free_bytes() / 1024) as u64);
    com1_write_string("\n");

    load_gdt();
    com1_write_string("[GDT2+TSS]\n");
    load_idt();
    set_present(0, false); // null page unmapped: null derefs fault
    com1_write_string("[PAGING] null page unmapped\n");
    sched_init();
    com1_write_string("[IDT]\n");
    unsafe { core::arch::asm!("int3") };
    com1_write_string("[BP-RETURNED]\n");
    pic_pit_init();
    unsafe { PREEMPT = true; core::arch::asm!("sti") };
    com1_write_string("[IRQ ON]\n");
    if virtio_blk_init() {
        kprintln!("[BLK] virtio-blk: {} sectors ({} KiB)", blk_sectors(), blk_sectors() / 2);
        match disk_load() {
            Ok(n) => kprintln!("[FS] loaded {} file(s) from disk", n),
            Err(e) => kprintln!("[FS] disk load failed: {}", e),
        }
    } else {
        kprintln!("[BLK] no virtio-blk device");
    }
    if option_env!("TRIGGER_DE").is_some() {
        unsafe { core::arch::asm!("xor edx, edx", "xor ecx, ecx", "div ecx", out("eax") _, out("edx") _, out("ecx") _) };
    }

    shell()
}


#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    unsafe { core::arch::asm!("cli", options(nomem, nostack)) };
    kprintln!("PANIC: {}", info);
    loop {
        unsafe { core::arch::asm!("hlt", options(nomem, nostack)) }
    }
}
