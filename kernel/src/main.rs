#![no_std]
#![no_main]

#[link_section = ".multiboot"]
#[used]
static MULTIBOOT_HEADER: [u32; 3] = [
    0x1badb002,                    // magic
    0,                             // flags
    0x1badb002u32.wrapping_neg(),  // checksum
];

#[no_mangle]
pub extern "C" fn _start() -> ! {
    com1_init();
    com1_write_string("[BOOT]\n");
    com1_write_string("RUST OS v0.1.0\n");
    com1_write_string("PANIC\n");

    loop {
        unsafe {
            core::arch::asm!("hlt", options(nomem, nostack, preserves_flags));
        }
    }
}

fn com1_init() {
    const COM1_PORT: u16 = 0x3F8;
    unsafe {
        outb(COM1_PORT + 1, 0x00); // disable interrupts
        outb(COM1_PORT + 3, 0x80); // DLAB on
        outb(COM1_PORT + 0, 0x03); // divisor lo (38400 baud)
        outb(COM1_PORT + 1, 0x00); // divisor hi
        outb(COM1_PORT + 3, 0x03); // 8N1
        outb(COM1_PORT + 2, 0xC7); // FIFO
        outb(COM1_PORT + 4, 0x0B); // OUT2|DTR|RTS
    }
}

fn com1_write_byte(byte: u8) {
    const COM1_PORT: u16 = 0x3F8;
    unsafe {
        while inb(COM1_PORT + 5) & 0x20 == 0 {}
        outb(COM1_PORT, byte);
    }
}

fn com1_write_string(s: &str) {
    for &byte in s.as_bytes() {
        com1_write_byte(byte);
    }
}

unsafe fn outb(port: u16, val: u8) {
    core::arch::asm!("out dx, al", in("dx") port, in("al") val, options(nomem, nostack, preserves_flags));
}

unsafe fn inb(port: u16) -> u8 {
    let val: u8;
    core::arch::asm!("in al, dx", in("dx") port, out("al") val, options(nomem, nostack, preserves_flags));
    val
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    com1_write_string("PANIC\n");
    loop {
        unsafe { core::arch::asm!("hlt", options(nomem, nostack, preserves_flags)) }
    }
}
