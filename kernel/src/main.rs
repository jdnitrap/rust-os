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
    fs_attach();
    remove_identity_map(); // from here on the kernel runs purely in the higher half + direct map
    vfs_init(); // default dirs (needs the heap)
    com1_write_string("[MM] usable KiB=");
    com1_write_dec(unsafe { TOTAL_RAM } / 1024);
    com1_write_string(" heap KiB=");
    com1_write_dec((heap_free_bytes() / 1024) as u64);
    com1_write_string("\n");
    kernel_wx_init();
    com1_write_string("[MM] kernel W^X: text r-x, rodata r--, data/heap/stacks rw- (never executable), CR0.WP on\n");
    kprintln!("[MM] direct map: {} GiB of physical address space at {:#x} (RAM above 1 GiB is usable)", DIRECT_MAP_BYTES.load(core::sync::atomic::Ordering::Relaxed) >> 30, DIRECT_MAP_BASE);

    load_gdt();
    com1_write_string("[GDT2+TSS]\n");
    load_idt();
    syscall_init();
    com1_write_string("[PAGING] identity map removed; kernel at 0xffffffff80000000+, RAM at 0xffff800000000000+\n");
    sched_init();
    com1_write_string("[IDT]\n");
    unsafe { core::arch::asm!("int3") };
    com1_write_string("[BP-RETURNED]\n");
    pic_pit_init();
    PREEMPT.store(true, core::sync::atomic::Ordering::Relaxed);
    unsafe { core::arch::asm!("sti") };
    com1_write_string("[IRQ ON]\n");
    time_init();
    caps_init();
    entropy_init();
    boot_menu_init();
    kprintln!("[BOOT] Boot menu initialized with generation list");
    shortcuts_init();
    kprintln!("[INPUT] Keyboard shortcuts initialized");
    performance_init();
    { let (y, mo, d, h, mi, se) = civil_from_unix(unix_time()); kprintln!("[TIME] {:04}-{:02}-{:02} {:02}:{:02}:{:02} UTC (rdrand={})", y, mo, d, h, mi, se, RDRAND_OK.load(core::sync::atomic::Ordering::Relaxed) as u8); }
    {
        let n = smp_init();
        if n > 1 { kprintln!("[SMP] {} CPUs online (APs run only kernel test jobs; scheduling and syscalls are boot-CPU only)", n); } else { kprintln!("[SMP] 1 CPU"); }
    }
    pci_scan();
    if virtio_net_init() {
        let m = nic_mac();
        kprintln!("[NET] virtio-net MAC {:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}", m[0], m[1], m[2], m[3], m[4], m[5]);
    } else {
        kprintln!("[NET] no virtio-net device");
    }
    if nic_present() {
        spawn("net", net_thread);
        ssh_init();
        ssh_start_server();
        kprintln!("[SSH] SSH server initialized on port 22");
    }
    if virtio_gpu_init() {
        let (w, h, s) = gpu_dimensions();
        kprintln!("[GPU] {}: {}x{} stride={} fb={:#x}", gpu_backend(), w, h, s, gpu_fb_phys());
        render_init();
        spawn("render", render_loop);
        spawn("deck", deck_main);
        kprintln!("[RENDER] window manager and renderer started");
        kprintln!("[DECK] Deck shell started");

        clipboard_init();
        kprintln!("[CLIPBOARD] clipboard manager initialized");

        screenshot_init();
        kprintln!("[SCREENSHOT] screenshot tool initialized");
    } else {
        kprintln!("[GPU] no display device found");
    }
    if virtio_blk_init() {
        kprintln!("[BLK] virtio-blk: {} sectors ({} KiB)", blk_sectors(), blk_sectors() / 2);
        for d in 1..MAX_BLK { if blk_present_dev(d) { kprintln!("[BLK] virtio-blk {} (data disk): {} sectors ({} KiB)", d, blk_sectors_dev(d), blk_sectors_dev(d) / 2); } }
        match disk_load() {
            Ok(n) => kprintln!("[FS] loaded {} file(s) from disk", n),
            Err(e) => kprintln!("[FS] disk load failed: {}", e),
        }
        klog_boot_marker();
        spawn("syncd", syncd_thread);
        if blk_present_dev(1) {
            match fat_mount(1, false) {
                Ok(k) => kprintln!("[FS] mounted a {} volume (disk 1) at /{} (read-only)", k, MOUNT_POINT),
                Err(e) => kprintln!("[FS] disk 1 is not a mountable FAT volume: {}", e),
            }
        }
    } else {
        kprintln!("[BLK] no virtio-blk device");
    }
    if option_env!("TRIGGER_DE").is_some() {
        unsafe { core::arch::asm!("xor edx, edx", "xor ecx, ecx", "div ecx", out("eax") _, out("edx") _, out("ecx") _) };
    }

    ready_banner();
    init_loop(); // returns only if the image has no /etc/init (or it is unusable)
    shell()
}


#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    unsafe { core::arch::asm!("cli", options(nomem, nostack)) };
    kprintln!("PANIC: {}", info);
    events_dump(12);
    let (hu, hs, fa) = unsafe { (core::ptr::read(&raw const HEAP_USED), core::ptr::read(&raw const HEAP_SIZE), core::ptr::read(&raw const FRAMES_ALLOCATED)) };
    kprintln!("[mem] heap used {} B of {} B, frames allocated {}, uptime {} s", hu, hs, fa, ticks() / 100);
    loop {
        unsafe { core::arch::asm!("hlt", options(nomem, nostack)) }
    }
}
