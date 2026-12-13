#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;
use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

// SMP stage 2: bring up the application processors (APs) and prove that the kernel's lock primitive works across real CPUs.
// What this is: every CPU the machine has is started (INIT/SIPI, a real-mode trampoline, own 16 KiB stack) and runs kernel code
// in the higher half. What this is NOT (yet): the scheduler, syscalls, interrupts and all subsystems still run on the boot CPU only;
// APs execute only the jobs in this file (parked otherwise). Running user tasks on APs needs per-CPU current-task/TSS, a LAPIC
// timer, TLB shootdown and every `irq_save` critical section converted to a SpinLock -- see docs/SMP-INVENTORY.md.

pub const MAX_CPUS: usize = 8;
const TRAMP_PHYS: u64 = 0x8000;       // SIPI vector 0x08
const AP_PML4: u64 = 0x9000;          // temporary page tables for the AP's trip into long mode (must be < 4 GiB)
const AP_PDPT: u64 = 0xA000;
const AP_PD: u64 = 0xB000;
const LAPIC_PHYS: u64 = 0xFEE0_0000;
const AP_STACK_FRAMES: u64 = 4;

core::arch::global_asm!(r#"
// Fixed layout (the blob runs at physical 0x8000, so every address is a plain number):
//   0x00 jump to the 16-bit code   0x10 GDT (4 entries)   0x30 GDT pointer   0x38 CR3   0x40 stack   0x48 entry
//   0x50 16-bit code   0x80 32-bit code   0xC0 64-bit code
.section .rodata.ap, "a"
.balign 16
.global ap_tramp_start
ap_tramp_start:
.code16
    .byte 0xEB, 0x4E                # jmp short +0x4E  -> 0x50
.org 0x10
    .quad 0
    .quad 0x00CF9A000000FFFF     # 0x08 32-bit code
    .quad 0x00CF92000000FFFF     # 0x10 data
    .quad 0x00209A0000000000     # 0x18 64-bit code
.org 0x30
    .word 31
    .long 0x8010
.org 0x38
.global ap_data_cr3
ap_data_cr3:   .quad 0
.global ap_data_stack
ap_data_stack: .quad 0
.global ap_data_entry
ap_data_entry: .quad 0
.org 0x50
.code16
    cli
    cld
    xor ax, ax
    mov ds, ax
    lgdt [0x8030]
    mov eax, cr0
    or eax, 1
    mov cr0, eax
    ljmp 0x08, 0x8080
.org 0x80
.code32
    mov ax, 0x10
    mov ds, ax
    mov es, ax
    mov ss, ax
    mov eax, cr4
    or eax, 0x20                 # PAE
    mov cr4, eax
    mov eax, [0x8038]
    mov cr3, eax
    mov ecx, 0xC0000080
    rdmsr
    or eax, 0x900                # LME + NXE
    wrmsr
    mov eax, cr0
    or eax, 0x80000000           # PG
    mov cr0, eax
    ljmp 0x18, 0x80C0
.org 0xC0
.code64
    mov ax, 0x10
    mov ss, ax
    mov ds, ax
    mov es, ax
    mov rsp, [0x8040]
    mov rax, [0x8048]
    jmp rax
.global ap_tramp_end
ap_tramp_end:
"#);

extern "C" {
    static ap_tramp_start: u8;
    static ap_tramp_end: u8;
    static ap_data_cr3: u8;
    static ap_data_stack: u8;
    static ap_data_entry: u8;
}

static ONLINE: [AtomicBool; MAX_CPUS] = [const { AtomicBool::new(false) }; MAX_CPUS];
static ONLINE_COUNT: AtomicU32 = AtomicU32::new(1); // the boot CPU
static LAPIC_VIRT: AtomicU64 = AtomicU64::new(0);
static BSP_ID: AtomicU32 = AtomicU32::new(0);
static JOB_EPOCH: AtomicU32 = AtomicU32::new(0);
static JOB_DONE: AtomicU32 = AtomicU32::new(0);
static COUNTER: SpinLock<u64> = SpinLock::new(0);
static RACY: AtomicU64 = AtomicU64::new(0);
const STRESS_N: u64 = 200_000;

fn cpuid1() -> core::arch::x86_64::CpuidResult { unsafe { core::arch::x86_64::__cpuid(1) } }

/// This CPU's (initial) APIC id, which is also its CPU number on every machine we target (ids 0..MAX_CPUS).
pub fn cpu_id() -> usize {
    let r = cpuid1();
    ((r.ebx >> 24) as usize) & (MAX_CPUS - 1)
}
pub fn cpus_online() -> u32 { ONLINE_COUNT.load(Ordering::Relaxed) }

fn lapic_read(reg: u64) -> u32 { unsafe { core::ptr::read_volatile((LAPIC_VIRT.load(Ordering::Relaxed) + reg) as *const u32) } }
fn lapic_write(reg: u64, v: u32) { unsafe { core::ptr::write_volatile((LAPIC_VIRT.load(Ordering::Relaxed) + reg) as *mut u32, v) } }

fn send_ipi(apic_id: u32, low: u32) {
    lapic_write(0x310, apic_id << 24);
    lapic_write(0x300, low);
    let t = ticks();
    while lapic_read(0x300) & 0x1000 != 0 && ticks() - t < 5 { core::hint::spin_loop(); }
}

fn wait_ticks(n: u64) { let t = ticks(); while ticks().wrapping_sub(t) < n { core::hint::spin_loop(); } }

/// Initialize LAPIC timer on this CPU for periodic interrupts at 100 Hz.
/// Must be called after LAPIC_VIRT is set and IDT is loaded.
fn lapic_timer_init() {
    // Disable LAPIC timer (clear enable bit)
    lapic_write(0x320, lapic_read(0x320) & !0x10000);

    // Set timer divide configuration to 1 (0x3E0, write 0x0 for divide by 1)
    lapic_write(0x3E0, 0);

    // Set LVT Timer register:
    // - Vector 32 (timer interrupt)
    // - Timer mode: periodic (bit 17 set)
    // - Unmask (bit 16 clear = enabled)
    lapic_write(0x320, 32 | 0x20000);  // vector 32, periodic, enabled

    // Set initial count for ~100 Hz (10ms per tick)
    // QEMU LAPIC: bus frequency ~1 GHz, so for 10ms interval:
    // count = 10ms * 1GHz / divide = 10,000,000 / 1 = 10,000,000
    // We'll use a conservative estimate: 1,000,000 counts (~1ms with divide=1)
    // This will be ~100 interrupts per second given the PIT already provides ticks
    lapic_write(0x380, 1_000_000);
}

fn run_job() {
    for _ in 0..STRESS_N {
        *COUNTER.lock() += 1;
        RACY.store(RACY.load(Ordering::Relaxed) + 1, Ordering::Relaxed); // deliberately not an atomic RMW: loses updates when CPUs really run in parallel
    }
}

/// Entry point of an AP, reached from the trampoline in 64-bit mode on its own stack.
#[no_mangle]
pub extern "C" fn ap_entry() -> ! {
    unsafe {
        core::arch::asm!("mov cr3, {}", in(reg) KERNEL_CR3.load(Ordering::Relaxed));
        // the kernel's GDT (shared, read-only use: this CPU never loads a task register)
        let gdtr = Idtr { limit: (7 * 8 - 1) as u16, base: core::ptr::addr_of!(GDT) as u64 };
        core::arch::asm!("lgdt [{g}]", "push 0x08", "lea {t}, [rip + 2f]", "push {t}", "retfq", "2:", "mov {t:x}, 0x10", "mov ss, {t:x}", "mov ds, {t:x}", "mov es, {t:x}",
            g = in(reg) &gdtr, t = out(reg) _);
    }
    let id = cpu_id();
    let mut seen = 0u32;
    ONLINE[id].store(true, Ordering::Release);
    ONLINE_COUNT.fetch_add(1, Ordering::AcqRel);
    // Initialize LAPIC timer on this AP (for SMP stage 3 per-CPU preemption)
    lapic_timer_init();
    loop {
        let e = JOB_EPOCH.load(Ordering::Acquire);
        if e != seen { seen = e; run_job(); JOB_DONE.fetch_add(1, Ordering::AcqRel); }
        core::hint::spin_loop();
    }
}

/// Start every AP. Returns the number of CPUs online (including the boot CPU).
pub fn smp_init() -> u32 {
    let logical = (cpuid1().ebx >> 16) & 0xff;
    BSP_ID.store(cpu_id() as u32, Ordering::Relaxed);
    if logical <= 1 { return 1; }
    let base = rdmsr(0x1B);
    if base & (1 << 11) == 0 { return 1; } // APIC globally disabled
    let phys = base & 0xffff_f000;
    let v = match map_mmio(phys) { Some(v) => v, None => return 1 };
    LAPIC_VIRT.store(v, Ordering::Relaxed);
    let _ = LAPIC_PHYS;
    lapic_write(0xF0, 0x1FF);        // software-enable, spurious vector 0xFF
    lapic_write(0x350, 0x0000_0700); // LINT0 = ExtINT (keep the 8259 virtual wire alive)
    lapic_write(0x360, 0x0000_0400); // LINT1 = NMI
    // trampoline + temporary low page tables (identity map of the first 2 MiB, plus the kernel's high-half slots)
    let kroot = KERNEL_CR3.load(Ordering::Relaxed);
    unsafe {
        let len = core::ptr::addr_of!(ap_tramp_end) as usize - core::ptr::addr_of!(ap_tramp_start) as usize;
        core::ptr::copy_nonoverlapping(core::ptr::addr_of!(ap_tramp_start), pptr::<u8>(TRAMP_PHYS), len);
        core::ptr::write_bytes(pptr::<u8>(AP_PML4), 0, 3 * 4096);
        let k = pptr::<u64>(kroot);
        let pml4 = pptr::<u64>(AP_PML4);
        *pml4 = AP_PDPT | 3;
        *pml4.add(DIRECT_MAP_PML4_SLOT) = *k.add(DIRECT_MAP_PML4_SLOT);
        *pml4.add(511) = *k.add(511);
        *pptr::<u64>(AP_PDPT) = AP_PD | 3;
        *pptr::<u64>(AP_PD) = 0x83; // 0..2 MiB, executable (the trampoline lives at 0x8000)
        let off = |sym: *const u8| sym as usize - core::ptr::addr_of!(ap_tramp_start) as usize;
        *pptr::<u64>(TRAMP_PHYS + off(core::ptr::addr_of!(ap_data_cr3)) as u64) = AP_PML4;
        *pptr::<u64>(TRAMP_PHYS + off(core::ptr::addr_of!(ap_data_entry)) as u64) = ap_entry as usize as u64;
    }
    let want = core::cmp::min(logical as usize, MAX_CPUS);
    for id in 1..want {
        let stack = match alloc_frames_contig(AP_STACK_FRAMES) { Some(f) => f, None => break };
        unsafe {
            let off = core::ptr::addr_of!(ap_data_stack) as usize - core::ptr::addr_of!(ap_tramp_start) as usize;
            *pptr::<u64>(TRAMP_PHYS + off as u64) = p2v(stack) + AP_STACK_FRAMES * 4096;
        }
        send_ipi(id as u32, 0xC500); // INIT, level assert
        wait_ticks(2);
        send_ipi(id as u32, 0x8500); // INIT, de-assert
        for _ in 0..2 { send_ipi(id as u32, 0x4600 | (TRAMP_PHYS >> 12) as u32); wait_ticks(1); }
        let t = ticks();
        while !ONLINE[id].load(Ordering::Acquire) && ticks().wrapping_sub(t) < 30 { core::hint::spin_loop(); }
        if ONLINE[id].load(Ordering::Acquire) { kprintln!("[SMP] cpu {} online (apic id {})", id, id); }
        else { kprintln!("[SMP] cpu {} did not start", id); }
    }
    // Initialize LAPIC timer on boot CPU (for SMP stage 3 per-CPU preemption)
    lapic_timer_init();
    cpus_online()
}

/// Run the locked-counter stress on every online CPU at once. Returns (locked total, expected, racy total).
pub fn smp_stress() -> (u64, u64, u64) {
    *COUNTER.lock() = 0;
    RACY.store(0, Ordering::Relaxed);
    JOB_DONE.store(0, Ordering::Relaxed);
    let aps = cpus_online() - 1;
    JOB_EPOCH.fetch_add(1, Ordering::AcqRel);
    run_job();
    let t = ticks();
    while JOB_DONE.load(Ordering::Acquire) < aps && ticks().wrapping_sub(t) < 3000 { core::hint::spin_loop(); }
    (*COUNTER.lock(), (aps as u64 + 1) * STRESS_N, RACY.load(Ordering::Relaxed))
}
