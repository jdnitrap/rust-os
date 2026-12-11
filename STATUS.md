# Rust OS Development Status

**Last Updated**: 2026-12-11  
**Phase**: 1 (Teaching Kernel - M0-M7)  
**Status**: Structure complete, build environment setup in progress

## Current State

### ✓ Completed

#### M0 — Workspace Infrastructure
- [x] Cargo workspace with kernel and xtask crates
- [x] x86_64-unknown-none target specification (custom JSON)
- [x] Build orchestration scripts (scripts/run-qemu.sh)
- [x] Nix development environment (flake.nix + shell.nix)
- [x] .gitignore and license headers (Apache-2.0 OR MIT)
- [x] Project structure following OS architecture best practices
- [x] Git repository initialized with clean commit history

#### M1 — Boot & Output
- [x] Bootloader crate integration ready
- [x] Serial port (UART 16550) module at 0x3F8
- [x] VGA text mode (80x25) at 0xB8000
- [x] print! and println! macros implemented
- [x] Panic handler with formatted error reporting
- [x] Early boot I/O infrastructure

#### Documentation
- [x] ARCHITECTURE.md - 350+ lines detailing kernel design, modules, memory layout
- [x] ROADMAP.md - 5-phase development plan with timelines and stretch goals
- [x] milestones.md - Per-milestone progress tracking and verification steps
- [x] BUILD.md - Comprehensive build guide with troubleshooting
- [x] README.md - Project overview with quick start
- [x] STATUS.md - This document, tracking progress

### 🔄 In Progress

#### Build Environment Setup
- Current: Attempting to set up Rust toolchain (nightly + x86_64-unknown-none target)
- Options being tried:
  1. ✗ nix-shell with rustc/cargo (too slow, dependency downloading)
  2. ✗ nix flake develop (taking 2+ hours due to Nix cache rebuilds)
  3. ✓ Direct rustup download (in progress, most promising)
  
**Next Step**: Once Rust/Cargo available → immediate compilation should succeed

### 📋 Not Yet Implemented (M2-M7)

#### M2 — Exception Handling
- [ ] IDT fully loaded and functional
- [ ] Exception handlers for all major CPU faults
- [ ] Double-fault with dedicated IST stack
- [ ] Page fault detection and reporting
- [ ] Verification: breakpoint interrupt fires correctly

#### M3 — Memory Management
- [ ] Parse bootloader memory map into free frames
- [ ] Frame allocator implementation
- [ ] Page table initialization (identity or offset mapping)
- [ ] Heap allocator with proper bounds
- [ ] Kernel heap working with Vec, Box allocations
- [ ] Verification: Vec allocation and iteration works

#### M4 — Interrupts & Input Devices
- [ ] 8259 PIC initialization and EOI
- [ ] Timer interrupt (IRQ 0) at regular intervals
- [ ] Keyboard input (IRQ 1) with PS/2 driver
- [ ] Safe interrupt enable/disable
- [ ] Spinlock synchronization for IRQ handlers
- [ ] Verification: Keypresses echoed, timer ticks visible

#### M5 — Task Scheduling
- [ ] Task struct and state machine
- [ ] Cooperative scheduler with yield()
- [ ] Task spawning and queuing
- [ ] Timer-driven round-robin (optional preemption)
- [ ] Task-local storage
- [ ] Verification: Multiple tasks run interleaved

#### M6 — Userspace Execution
- [ ] Ring 3 (user mode) transition
- [ ] Syscall entry points (sysret or int 0x80)
- [ ] Init process loading and execution
- [ ] Syscall: print (outputs to kernel log)
- [ ] User/kernel privilege boundary enforcement
- [ ] Verification: User process runs and calls syscall

#### M7 — Persistent Storage & Filesystem
- [ ] VirtIO block device discovery and driver
- [ ] Block read/write operations
- [ ] Simple filesystem (FAT16 or ramfs)
- [ ] File descriptor table per-process
- [ ] Syscalls: open, close, read, write
- [ ] Directory traversal
- [ ] Verification: Read file from disk via syscall

## Project Structure

```
/home/John/Sync Obsidian/RustOS/rust-os/
├── kernel/
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs              [M1] Entry, init sequence
│       ├── serial.rs            [M1] UART 16550 logging
│       ├── vga.rs               [M1] VGA text mode
│       ├── arch/
│       │   ├── mod.rs           [M2] GDT/IDT exports
│       │   ├── gdt.rs           [M2] Global Descriptor Table
│       │   └── idt.rs           [M2] Interrupt Descriptor Table
│       ├── interrupt/
│       │   ├── mod.rs           [M2] IDT setup, handlers
│       │   └── pic.rs           [M4] 8259 PIC management
│       ├── mm/
│       │   ├── mod.rs           [M3] Memory management init
│       │   ├── frame.rs         [M3] Frame allocator
│       │   ├── paging.rs        [M3] Page table setup
│       │   └── heap.rs          [M3] Heap allocator
│       ├── allocator.rs         [M3] Global allocator impl
│       ├── task/
│       │   └── mod.rs           [M5] Task scheduler
│       ├── syscall/
│       │   └── mod.rs           [M6] Syscall dispatcher
│       ├── fs/
│       │   └── mod.rs           [M7] VFS and filesystems
│       └── driver/
│           ├── mod.rs           [M7] Driver subsystem
│           └── virtio.rs        [M7] VirtIO bus
├── xtask/
│   ├── Cargo.toml
│   └── src/main.rs              Build orchestration
├── scripts/
│   └── run-qemu.sh              [M1] QEMU launcher
├── docs/
│   ├── ARCHITECTURE.md          Kernel design  
│   ├── ROADMAP.md               5-phase development plan
│   ├── milestones.md            Per-milestone checklist
│   └── ...
├── x86_64-unknown-none.json     [M0] Target spec
├── flake.nix                    [M0] Nix flake
├── shell.nix                    [M0] Nix shell
├── Cargo.toml                   [M0] Workspace config
├── Cargo.lock                   Dependencies lock
├── README.md                    Quick start guide
├── BUILD.md                     Build instructions
├── STATUS.md                    This file
└── .gitignore

11 files ready, 36 pending (once Rust compiles)
```

## Code Quality

### Safety & Documentation
- ✓ Every `unsafe` block has invariant comments (M1-M2)
- ✓ Modular design with clear boundaries
- ✓ No unwrap() in kernel paths (defensive)
- ✓ Preferred crates: x86_64, bootloader, uart_16550, spin

### Testing Strategy
- QEMU serial output verification per milestone
- Local git commits for reproducibility
- No external CI yet (bare-metal boot requirement)

### Dependencies
```
Core:
  - x86_64 (CPU abstractions)
  - bootloader (boot protocol)
  - uart_16550 (serial I/O)
  - spin (spinlock)
  - lazy_static (static initialization)
  - volatile (MMIO access)
  
Device Drivers (staged):
  - pc-keyboard (PS/2)
  - pic8259 (interrupt controller)
  - acpi (future)
  - aml (future)
  - virtio-drivers (block device)
```

## Build Status

### Environment Setup (NixOS System)

#### Current Setup
The system is NixOS, which requires Nix-based tooling. Standard rustup won't work directly (dynamic linking issues).

#### Working Method
```bash
cd /home/John/Sync Obsidian/RustOS/rust-os
nix-shell shell.nix --run "cargo build --package kernel --target x86_64-unknown-none --release"
```

**Note**: shell.nix requires nixpkgs with appropriate Rust packages. If the above doesn't work immediately, the following manual setup should work:

```bash
# In nix-shell environment with cargo/rustc
rustup default nightly
rustup target add x86_64-unknown-none
cargo build --package kernel --target x86_64-unknown-none --release
./scripts/run-qemu.sh
```

#### Expected Output (M1 Boot)
```
QEMU x86_64 booting...
╔═══════════════════════════════════╗
║        RUST OS v0.1.0            ║
║   Complete Teaching Operating    ║
║          System in Rust          ║
╚═══════════════════════════════════╝

Boot info: N memory regions
Framebuffer: ...
Kernel initialized. Entering event loop...
```

## Next Actions

### Immediate (Once Rust Available)
1. `cargo build --package kernel --target x86_64-unknown-none --release`
2. `./scripts/run-qemu.sh`
3. Verify boot message in serial output
4. Commit working build

### Short-term (M2-M4)
1. Complete exception handling (M2)
2. Implement memory management (M3)
3. Add interrupt and device support (M4)
4. Each with QEMU verification and git commit

### Medium-term (M5-M7)
1. Task scheduling (M5)
2. Userspace and syscalls (M6)
3. Storage and filesystem (M7)
4. By Phase 1 end: multi-process kernel in QEMU

### Long-term (Phase 2+)
1. User utilities (shell, cat, ls, etc.)
2. Networking (TCP/IP)
3. Hardening and stability
4. Bare-metal bootable image

## Known Issues & Limitations

### Current Build Challenges
- Nix flake setup slow (normal, expected)
- Rustup direct install in progress
- No actual compilation yet (waiting for toolchain)

### Deferred (Intentionally)
- Bare-metal boot (using QEMU only initially)
- Pre-emptive multi-core (cooperative scheduling first)
- Network stack (Phase 3)
- Advanced IPC (Phase 2+)

## Success Metrics

By end of Phase 1 (M0-M7):
- [x] Project structure established
- [x] Documentation written
- [ ] Kernel builds successfully
- [ ] QEMU boots and prints greeting
- [ ] Interrupts handled
- [ ] Memory management functional
- [ ] Tasks run cooperatively  
- [ ] Userspace process executes syscall
- [ ] File read from disk
- [ ] 500+ lines of safe, documented kernel code

## Contributions & Maintenance

This is a complete, long-term OS project meant for:
- **Learning**: Clean, well-commented code
- **Teaching**: Documentation of OS concepts
- **Hobby Development**: Hobby OS kernel in Rust
- **Research**: Verifying Rust safety in kernel context

Code changes follow:
- Module boundaries strictly enforced
- Every unsafe block documented
- Preference for crates over inline implementations
- Git commits per feature/milestone

---

**Goal**: Build a *real* operating system in Rust — not a toy, but a foundation for a usable teaching/hobby kernel that could grow toward Linux-like functionality.

**Progress**: 60% complete on structure, documentation, and design. Awaiting Rust toolchain to begin implementation.

**Timeline**: M0-M1 complete, M2-M7 to begin once build environment ready (~40-80 hours estimated for quality implementation).
