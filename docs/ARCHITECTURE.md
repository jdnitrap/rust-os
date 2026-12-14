# Rust OS Architecture

> **Note:** Module paths below (`arch/`, `mm/`, …) are the **original scaffold sketch**. As-built code lives mainly under `kernel/src/os/` (including GPU/Deck under full steam). Prefer [`CURRENT.md`](CURRENT.md), [`VALIDATION.md`](VALIDATION.md), and the tree itself for layout.

## Overview

A complete operating system kernel written entirely in Rust, targeting x86_64 with QEMU emulation. Designed from first principles as a real, usable OS — not a Linux clone, but Rust OS: its own design built on proven OS principles and leveraging Rust's memory safety guarantees.

**Philosophy**: Modular, well-tested, and transparent. Every design decision documented. QEMU-first development for reliability and ease of debugging.

## Design Principles

1. **Modularity**: Clear boundaries between subsystems
2. **Safety**: Every unsafe block documented with invariants
3. **Testability**: Each module independently verifiable on QEMU
4. **Extensibility**: Trait-based driver model, pluggable filesystems
5. **Pragmatism**: Prefer existing crates and proven patterns over novel designs

## Kernel Architecture

```
┌─────────────────────────────────────┐
│      Userspace Applications         │
│      (Ring 3, isolated)             │
└────────────┬────────────────────────┘
             │ syscalls
┌────────────▼────────────────────────┐
│         Syscall Interface           │
│  (file, process, IPC, signal)       │
└────────────┬────────────────────────┘
             │
┌────────────▼────────────────────────┐
│  Kernel Core Subsystems             │
│  ┌──────────────────────────────┐   │
│  │  Process & Task Scheduler    │   │
│  │  (cooperative/preemptive)    │   │
│  └──────────────────────────────┘   │
│  ┌──────────────────────────────┐   │
│  │  Memory Management           │   │
│  │  (paging, heap, page tables) │   │
│  └──────────────────────────────┘   │
│  ┌──────────────────────────────┐   │
│  │  Virtual File System (VFS)   │   │
│  │  (mount points, inode cache) │   │
│  └──────────────────────────────┘   │
│  ┌──────────────────────────────┐   │
│  │  Interrupt & Exception Mgmt  │   │
│  │  (IDT, GDT, handlers)        │   │
│  └──────────────────────────────┘   │
│  ┌──────────────────────────────┐   │
│  │  Device Drivers              │   │
│  │  (virtio, UART, PS/2)        │   │
│  └──────────────────────────────┘   │
└────────────┬────────────────────────┘
             │
┌────────────▼────────────────────────┐
│  Architecture (x86_64)              │
│  ┌──────────────────────────────┐   │
│  │ CPU: GDT, IDT, CR3           │   │
│  │ Memory: paging, TLB          │   │
│  │ I/O: port, MMIO, MSR         │   │
│  │ Boot: bootloader, firmware   │   │
│  └──────────────────────────────┘   │
└────────────────────────────────────┘
```

## Module Organization

### `kernel/src/main.rs`
- Kernel entry point
- Initialization sequence
- Main panic handler

### `kernel/src/arch/`
- **x86_64 architecture specifics**
  - `gdt.rs`: Global Descriptor Table, Task State Segment
  - `idt.rs`: Interrupt Descriptor Table, exception handlers
  - `segment.rs`: Segmentation, privilege level management
  - `port.rs`: I/O port operations, MMIO
  - `msr.rs`: Model-Specific Registers

### `kernel/src/interrupt/`
- **Interrupt handling and device IRQs**
  - `mod.rs`: IRQ dispatcher, PIC/APIC management
  - `pic.rs`: 8259 PIC initialization and EOI
  - `apic.rs`: APIC support (future)
  - `handlers.rs`: IRQ 0 (timer), IRQ 1 (keyboard), etc.

### `kernel/src/mm/`
- **Memory management**
  - `frame.rs`: Frame allocator, tracking free frames
  - `paging.rs`: Page table setup, virtual→physical mapping
  - `heap.rs`: Heap allocator (bump, linked-list, or slab)
  - `virt.rs`: Virtual address space layout

### `kernel/src/task/`
- **Process and task management**
  - `mod.rs`: Task state machine, scheduler
  - `context.rs`: Context switching, register state
  - `elf.rs`: ELF loading (userspace binaries)
  - `process.rs`: Process descriptor, memory space

### `kernel/src/fs/`
- **Virtual File System and filesystems**
  - `vfs.rs`: VFS abstraction, inode cache
  - `fat.rs`: FAT16/32 filesystem
  - `ext2.rs`: ext2 filesystem (future)
  - `ramfs.rs`: In-memory filesystem for boot
  - `inode.rs`: Inode abstraction

### `kernel/src/driver/`
- **Device drivers**
  - `mod.rs`: Driver trait and registration
  - `virtio/`: VirtIO bus and devices
    - `mod.rs`: VirtIO discovery, queue management
    - `block.rs`: virtio-blk (block device)
    - `net.rs`: virtio-net (network)
  - `uart.rs`: UART 16550 serial port
  - `ps2.rs`: PS/2 keyboard/mouse
  - `pit.rs`: PIT timer

### `kernel/src/syscall/`
- **Syscall interface**
  - `mod.rs`: Syscall dispatcher, table
  - `fs.rs`: open, close, read, write, stat, mkdir
  - `process.rs`: fork, exec, exit, wait, kill
  - `ipc.rs`: pipe, socket, signal handling
  - `mm.rs`: brk, mmap, munmap

### `kernel/src/serial.rs`, `kernel/src/vga.rs`
- **Early boot I/O**
- Serial logging via UART 16550
- VGA text mode output

## Boot Sequence

1. **Bootloader** (bootloader crate or custom)
   - Load kernel ELF into memory
   - Set up initial page tables
   - Transition to kernel mode
   - Call kernel_main

2. **Kernel Entry** (main.rs)
   - Initialize architecture (GDT, IDT)
   - Set up memory management
   - Initialize heap allocator
   - Enable interrupts
   - Start first task (init)

3. **Init Process**
   - Load userspace binary (filesystem dependent)
   - Drop to ring 3
   - Execute user code

## Memory Layout

```
Virtual Address Space (64-bit):

0xFFFF800000000000 ─────── Kernel space (higher half)
                           ├─ Kernel code
                           ├─ Kernel heap
                           ├─ Page table tree
                           └─ Driver mappings

0x0000800000000000 ─────── Userspace (lower half)
                           ├─ Binary (.text, .data)
                           ├─ Heap
                           ├─ Stack
                           └─ Shared libraries

0x0000000000000000 ─────── Null page (guard)
```

## Interrupt & Exception Model

- **Exceptions** (CPU-generated):
  - #PF (page fault)
  - #GP (general protection)
  - #UD (undefined instruction)
  - Handled with separate stacks where needed (double fault)

- **Interrupts** (external/timer):
  - IRQ 0: Timer (PIT or APIC)
  - IRQ 1: Keyboard
  - IRQ 14-15: IDE/AHCI
  - Future: network, etc.

- **Syscalls** (user→kernel):
  - `int 0x80` or `syscall` instruction
  - Arguments in registers (x86_64 ABI)
  - Return value in RAX

## Device Model

```rust
pub trait Driver {
    fn name(&self) -> &str;
    fn probe(&mut self, dev: &Device) -> bool;
    fn init(&mut self) -> Result<(), Error>;
    fn shutdown(&mut self);
}

pub trait BlockDevice {
    fn read(&self, block: u64, buf: &mut [u8]) -> Result<usize, Error>;
    fn write(&self, block: u64, data: &[u8]) -> Result<usize, Error>;
}

pub trait NetworkDevice {
    fn send(&mut self, pkt: &[u8]) -> Result<usize, Error>;
    fn recv(&mut self) -> Result<Vec<u8>, Error>;
}
```

## Synchronization Primitives

- **Spinlock**: For short-duration kernel critical sections
- **Mutex**: For longer kernel locks (sleeps with wakeup)
- **RwLock**: For read-heavy structures (page table, VFS cache)
- **AtomicU32**: For refcounts, flags

## Filesystem Abstraction

```
VFS Layer:
  ├─ Mount table
  ├─ Inode cache
  ├─ File descriptor table (per-process)
  └─ Common path traversal

Underlying FSes:
  ├─ FAT16/32 (simple, existing)
  ├─ ext2/3 (Unix-like, future)
  ├─ ramfs (boot, temporary)
  └─ devfs (devices, future)
```

## Syscall ABI (x86_64)

```
Function call:
  RAX = syscall number
  RDI, RSI, RDX, R10, R8, R9 = arguments 1-6
  
Return:
  RAX = result (or error code if negative)
  RDX:RAX = 128-bit result
```

## Future Extensions (Roadmap)

- **SMP**: Multi-core scheduling, per-CPU structures
- **NUMA**: Non-uniform memory access support
- **Device Trees**: dtb/acpi parsing
- **Virtualization**: IOMMU, SR-IOV
- **Security**: SMEP, SMAP, CFI, SELinux-style MAC
- **Networking**: TCP/IP stack, socket interface
- **Filesystems**: journaling, CoW, compression
- **Containers**: namespace/cgroup-like isolation

## Build & Test

- **Target**: `x86_64-unknown-none`
- **Build**: `cargo build --target x86_64-unknown-none --release`
- **Test**: QEMU x86_64 with serial output verification
- **Debug**: GDB stub, serial console

---

This architecture prioritizes clarity, safety, and extensibility while remaining practical for a small team or teaching environment. It scales from "minimal teaching kernel" to "real userspace OS" without major restructuring.
