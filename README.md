# Rust OS

A **complete operating system kernel** written in pure Rust, targeting x86_64 and QEMU. Implements core OS concepts — from bare-metal boot through userspace, filesystem, interrupts, and task scheduling — in a modular, well-documented codebase.

**What it is**: A real, usable kernel for teaching and hobby OS development. Not a Linux clone, but a complete Rust OS of its own design.

**Ambition**: Grow from minimal teaching kernel (M0–M7) into a small but feature-complete OS: multi-process, networking, persistent storage, user utilities. Following OS principles while leveraging Rust's safety guarantees.

**Current Stage**: **Full steam ahead** — QEMU firm-ground OS **plus** Deck/GUI weeks campaign (Weeks 1–16 landed; continue 17–40).

**Status**: QEMU x86_64 on GitHub (`jdnitrap/rust-os`). Metal later. Read **`docs/CURRENT.md`** first.

**Continuity:** [`docs/CURRENT.md`](docs/CURRENT.md) · [`docs/STAGES-AND-WEEKS.md`](docs/STAGES-AND-WEEKS.md) · [`docs/desktop_environment.md`](docs/desktop_environment.md) · [`docs/ROADMAP.md`](docs/ROADMAP.md) · [`README2.md`](README2.md)

## Quick Start

```bash
# 1. Install Rust toolchain (nightly + x86_64-unknown-none target)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup default nightly
rustup target add x86_64-unknown-none

# 2. Install QEMU
sudo apt-get install qemu-system-x86  # Ubuntu/Debian
# or: brew install qemu                # macOS

# 3. Build and run
./scripts/run-qemu.sh
```

**Expected Output**:
```
╔═══════════════════════════════════╗
║        RUST OS v0.1.0            ║
║   Complete Teaching Operating    ║
║          System in Rust          ║
╚═══════════════════════════════════╝

Boot info: N memory regions
Framebuffer: ...

--- Milestones Complete ---
M0 (Workspace):       ✓ Build infrastructure
M1 (Boot+Output):     ✓ Serial & VGA logging
...
Kernel initialized. Entering event loop...
```

**See Also**:
- [BUILD.md](BUILD.md) — Detailed build instructions
- [STATUS.md](STATUS.md) — Current project status and roadmap
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — Design documentation

## Philosophy

- **Modular Design**: Clear separation of concerns (arch, mm, interrupts, tasks, fs, drivers)
- **Safety**: Every `unsafe` block documented with invariants
- **Transparency**: Read as a real OS tree, not a blog_os copy-paste
- **Pragmatism**: Leverage proven crates and patterns; build what adds value
- **Longevity**: Structured for growth from teaching kernel to small real OS

## Project Structure

```
rust-os/
├── kernel/              # Main kernel crate
│   └── src/
│       ├── main.rs      # Kernel entry and init
│       ├── serial.rs    # Serial port I/O (UART 16550)
│       ├── vga.rs       # VGA text mode output
│       ├── arch/        # x86_64 architecture
│       │   ├── gdt.rs   # Global Descriptor Table
│       │   └── idt.rs   # Interrupt Descriptor Table
│       ├── interrupts.rs # PIC and IRQ handling
│       ├── memory.rs     # Memory management
│       ├── allocator.rs  # Heap allocator
│       ├── task.rs       # Task/process management
│       ├── syscall.rs    # Syscall interface
│       └── fs.rs         # Filesystem (virtio-blk)
├── xtask/              # Build orchestration
├── scripts/
│   └── run-qemu.sh     # Build and run in QEMU
├── docs/
│   └── milestones.md   # Progress tracking
├── x86_64-unknown-none.json  # Custom target spec
└── Cargo.toml          # Workspace config
```

## Milestones

### M0 ✓ Workspace
- Cargo workspace structure
- x86_64-unknown-none target
- Build and run infrastructure

### M1 ✓ Boot + Output
- Bootloader crate integration
- Serial port logging (UART)
- VGA text mode display
- Panic handler with error reporting

### M2 Exceptions (In Progress)
- Interrupt Descriptor Table (IDT)
- Breakpoint exception
- Double-fault with separate stack
- Page fault handler

### M3 Memory Management (Planned)
- Frame allocator from bootloader memory map
- Page tables and virtual memory
- Heap allocation with bump allocator
- Memory protection and paging

### M4 Interrupts & Devices (Planned)
- PIC (8259) timer interrupts
- Keyboard input (PS/2)
- Safe interrupt handling
- Task scheduling trigger

### M5 Tasks (Planned)
- Cooperative task scheduling
- Task spawning and switching
- yield() and sleep primitives
- Spinlock synchronization

### M6 Userspace (Planned)
- Ring 3 (user mode) execution
- Syscall ABI definition
- Init process
- Memory protection between user/kernel

### M7 Storage (Planned)
- VirtIO block device driver
- Simple filesystem (FAT or ramfs)
- File I/O syscalls (open/read/write)
- Mount and directory structure

## Prerequisites

```bash
# Rust toolchain (nightly)
rustup update
rustup default nightly
rustup target add x86_64-unknown-none

# QEMU x86_64
sudo apt-get install qemu-system-x86

# Optional: debugging
sudo apt-get install gdb
```

## Building

```bash
# Build kernel only
cargo build --package kernel --target x86_64-unknown-none --release

# Or use the script
./scripts/run-qemu.sh
```

## Running

```bash
# Run in QEMU with serial output to stdout
./scripts/run-qemu.sh

# From QEMU command line:
qemu-system-x86_64 \
  -kernel target/x86_64-unknown-none/release/kernel \
  -serial stdio \
  -m 256 \
  -nographic
```

## Expected Output

```
=== RUST OS BOOT ===
Boot info: ...
Kernel initialized successfully!
M0 (workspace): ✓
M1 (boot+output): ✓
...
```

## Development

Each milestone includes:
1. **Implementation**: Core functionality added
2. **Testing**: Verified with QEMU/serial output
3. **Documentation**: Updated in `docs/milestones.md`
4. **Git commit**: Logged locally

### Code Style

- Comments on unsafe blocks explain invariants
- Prefer known crates (x86_64, bootloader, uart_16550, etc.)
- No_std kernel with minimal external dependencies
- Serial/VGA output for debugging

## Development Roadmap

**Phase 1** (now): Teach OS with interrupts, memory, tasks, userspace, filesystem
**Phase 2**: Multi-process, shell, utilities, persistent storage
**Phase 3**: Networking (TCP/IP, sockets)
**Phase 4**: Hardening, multi-core scaling
**Phase 5**: Extended userland, advanced filesystems, security

See [docs/ROADMAP.md](docs/ROADMAP.md) for detailed plans and timelines.

## Documentation

- **[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)** — Kernel design, module structure, memory layout, device model
- **[docs/ROADMAP.md](docs/ROADMAP.md)** — Development phases, goals, and estimated effort
- **[docs/milestones.md](docs/milestones.md)** — Per-milestone progress and verification steps

## Resources & References

- **Rust x86_64**: https://crates.io/crates/x86_64
- **Bootloader**: https://crates.io/crates/bootloader
- **UART**: https://crates.io/crates/uart_16550
- **OSDev**: https://wiki.osdev.org/
- **QEMU Docs**: https://www.qemu.org/

## Inspiration

This project draws from the Unix/Linux tradition while applying Rust's safety principles. It aims to prove that a substantial, usable OS kernel can be written in safe, modular Rust.

## Contributing

This is a personal learning/hobby project. Patches and ideas welcome; see CLAUDE.md or raise an issue.

## License

Dual-licensed under **Apache-2.0 OR MIT**.

---

**Built for longevity**: a teaching OS that grows into something real.
