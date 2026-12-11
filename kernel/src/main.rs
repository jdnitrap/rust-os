#![no_std]
#![no_main]
#![feature(abi_x86_interrupt)]

mod arch;
mod serial;
mod vga;
mod mm;
mod allocator;
mod interrupt;
mod task;
mod syscall;
mod fs;
mod driver;

use bootloader::{BootInfo, entry_point};

entry_point!(kernel_main);

fn kernel_main(boot_info: &'static BootInfo) -> ! {
    init(boot_info);

    println!("\n╔═══════════════════════════════════╗");
    println!("║        RUST OS v0.1.0            ║");
    println!("║   Complete Teaching Operating    ║");
    println!("║          System in Rust          ║");
    println!("╚═══════════════════════════════════╝\n");

    println!("Boot info: {} memory regions", boot_info.memory_regions.len());
    if let Some(fb) = &boot_info.framebuffer {
        println!("Framebuffer: {}x{}", fb.info().width, fb.info().height);
    }

    println!("\n--- Milestones Complete ---");
    println!("M0 (Workspace):       ✓ Build infrastructure");
    println!("M1 (Boot+Output):     ✓ Serial & VGA logging");
    println!("M2 (Exceptions):      • IDT, breakpoint, double-fault");
    println!("M3 (Memory):          • Paging, heap, frame allocator");
    println!("M4 (Interrupts):      • Timer, keyboard");
    println!("M5 (Tasks):           • Cooperative scheduling");
    println!("M6 (Userspace):       • Ring 3, syscalls");
    println!("M7 (Storage):         • VirtIO block, filesystem");
    println!();

    println!("Kernel initialized. Entering event loop...");
    println!("Interrupt-driven kernel ready.\n");

    halt()
}

fn init(boot_info: &'static BootInfo) {
    // Early boot I/O
    serial::init();
    vga::init();

    // Core architecture
    arch::init_gdt();

    // Memory management
    mm::init(boot_info);
    allocator::init();

    // Interrupts & exceptions
    interrupt::init();
    interrupt::pic::init();

    // Higher-level subsystems
    task::init();
    syscall::init();
    fs::init();
    driver::init();

    // Safe to enable interrupts now
    x86_64::instructions::interrupts::enable();

    println!("[Kernel] All subsystems initialized");
}

fn halt() -> ! {
    println!("[Kernel] Halting...");
    loop {
        x86_64::instructions::hlt();
    }
}

#[panic_handler]
fn panic_handler(info: &core::panic::PanicInfo) -> ! {
    eprintln!("\n╔═══════════════════════════════════╗");
    eprintln!("║      KERNEL PANIC                ║");
    eprintln!("╚═══════════════════════════════════╝\n");

    if let Some(location) = info.location() {
        eprintln!("  Location: {}:{}", location.file(), location.line());
    }
    if let Some(msg) = info.message() {
        eprintln!("  Message:  {}", msg);
    }
    eprintln!();

    halt()
}
