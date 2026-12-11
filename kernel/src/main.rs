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
    com1_write_string("HALT\n");

    vga_write_str(0, 0, "RUST OS v0.1.0");

    load_gdt();
    com1_write_string("[GDT]\n");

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

fn vga_write_str(row: usize, col: usize, s: &str) {
    let vga_buffer = 0xb8000 as *mut u8;
    let offset = (row * 80 + col) * 2;
    for (i, &byte) in s.as_bytes().iter().enumerate() {
        unsafe {
            *vga_buffer.add(offset + i * 2) = byte;        // character
            *vga_buffer.add(offset + i * 2 + 1) = 0x0F;    // attribute (white on black)
        }
    }
}

#[repr(C, packed)]
struct Gdtr {
    limit: u16,
    base: u64,
}

#[repr(C, align(8))]
struct Gdt {
    null: u64,
    code: u64,
    data: u64,
}

static GDT: Gdt = Gdt {
    null: 0x0000000000000000,
    code: 0x00209a0000000000,  // 64-bit code
    data: 0x0000920000000000,  // data
};

fn load_gdt() {
    // Calculate physical address (subtract higher-half offset)
    let virt_addr = &GDT as *const Gdt as usize;
    let phys_addr = virt_addr - 0xffffffff80000000;

    let gdtr = Gdtr {
        limit: 23,  // 3 entries * 8 bytes - 1
        base: phys_addr as u64,
    };

    unsafe {
        // Load GDT using memory operand with physical address
        core::arch::asm!(
            "lgdt [rax]",
            in("rax") &gdtr,
            options(nostack)
        );
        // Reload data segments
        core::arch::asm!(
            "mov ss, ax
             mov ds, ax
             mov es, ax",
            in("ax") 0x10u16,
            options(nostack)
        );
        // Reload CS with far return to selector 0x08
        core::arch::asm!(
            "lea rax, [rip + 2f]
             push 0x08
             push rax
             retfq
            2:",
            options(nostack)
        );
    }
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    com1_write_string("PANIC\n");
    loop {
        unsafe { core::arch::asm!("hlt", options(nomem, nostack, preserves_flags)) }
    }
}
