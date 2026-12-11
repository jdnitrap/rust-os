# Rust OS Development Roadmap

## Vision

Build a **complete, real operating system** in Rust — not a toy tutorial OS, but a foundation for a usable teaching/hobby OS that could grow into a small Linux-like system. QEMU-first development with potential for bare-metal deployment later.

## Phase 1: Teaching Kernel (M0–M7) — Current

**Timeline**: 1–2 weeks
**Goal**: Demonstrate all major OS subsystems in a small, understandable codebase

| Milestone | Focus | Status |
|-----------|-------|--------|
| M0 | Workspace, build, x86_64 target | ✓ |
| M1 | Boot, serial/VGA, panic | ✓ |
| M2 | GDT, IDT, exceptions | 🔄 |
| M3 | Memory management, paging, heap | — |
| M4 | Interrupts, PIC, keyboard, timer | — |
| M5 | Cooperative task scheduler | — |
| M6 | Userspace (ring 3), syscalls | — |
| M7 | VirtIO block, filesystem, file syscalls | — |

**Deliverables**:
- Bootable kernel in QEMU x86_64
- Serial console logging
- Interrupt handling and device input
- Simple task scheduling
- Userspace execution with syscall interface
- Block device and filesystem support
- **docs/ARCHITECTURE.md** (high-level design)
- **docs/milestones.md** (detailed per-module status)
- **README** with honest scope and build instructions

## Phase 2: Minimal Userland (Weeks 3–4)

**Goal**: User code actually runs; init and minimal utilities

### 2a: Process Model & ELF Loading
- [ ] `task/elf.rs`: ELF binary parser
- [ ] Fork/exec syscalls (or spawn equivalent)
- [ ] Multi-process context switching
- [ ] Per-process memory isolation
- [ ] Exit code and wait(2) semantics

### 2b: User Utilities
- [ ] Simple shell (sh-like) in Rust
- [ ] cat, ls, mkdir, rm (minimal)
- [ ] Manual page loading or ramdisk init

### 2c: VFS & Persistent Storage
- [ ] VFS abstraction across filesystems
- [ ] Mount table and root filesystem
- [ ] FAT16/32 on virtio-blk
- [ ] Directory traversal and permissions

**Deliverables**:
- Multi-process kernel
- Init process spawning shell
- File manipulation tools
- Persistent userland on disk image

## Phase 3: Networking (Weeks 5–6)

**Goal**: Basic TCP/IP and network tests

### 3a: VirtIO Network Device
- [ ] `driver/virtio/net.rs`: virtio-net driver
- [ ] TX/RX ring management
- [ ] Packet parsing and queueing

### 3b: Simple TCP/IP Stack
- [ ] smoltcp integration or thin custom stack
- [ ] ARP, ICMP, UDP, TCP
- [ ] Socket syscalls (socket, bind, connect, send, recv)

### 3c: Network Tests
- [ ] ping (ICMP echo)
- [ ] UDP echo service
- [ ] Simple HTTP server or telnet service

**Deliverables**:
- Network stack in kernel
- Socket syscalls
- Networked user processes

## Phase 4: Hardening & Scaling (Weeks 7–8)

**Goal**: Make it robust for longer runs; add scalability

### 4a: Stability
- [ ] Memory limits and OOM handling
- [ ] Process limits (open files, memory per-process)
- [ ] Signal handling (SIGTERM, SIGKILL)
- [ ] Graceful shutdown

### 4b: Scalability
- [ ] SMP/multi-core scheduling (if feasible)
- [ ] Per-CPU structures and locks
- [ ] Load balancing across CPUs

### 4c: Debugging & Profiling
- [ ] Kernel profiler (syscall count, CPU time)
- [ ] syslog-like kernel logging
- [ ] Strace-like syscall tracer

**Deliverables**:
- Multi-hour stable runs
- Multi-core boot (if attempted)
- Performance data

## Phase 5: Extended Userland (Weeks 9+)

**Stretch goals — implement as time and interest allow**

### 5a: Richer Utilities
- [ ] awk, sed (or simpler equivalents)
- [ ] Python interpreter (micropython) or wasm VM
- [ ] Compiler toolchain (rustc/cargo on bare metal?)

### 5b: Advanced Filesystems
- [ ] ext2/3 (journaling)
- [ ] Copy-on-write features
- [ ] Compression

### 5c: Security
- [ ] User/group IDs and permissions
- [ ] SELinux-style MAC (optional)
- [ ] Encrypted storage

### 5d: Containerization
- [ ] namespace-like isolation (optional)
- [ ] cgroup-like limits

**Deliverables**:
- Rich userland ecosystem
- Production-like security

## Success Criteria

### End of Phase 1 (M0–M7)
- ✓ Kernel boots in QEMU and prints greeting
- ✓ Interrupts fire and are handled
- ✓ Userspace process runs and calls syscalls
- ✓ File can be read from disk
- ✓ Code is modular, well-commented, safe
- ✓ README + docs describe the design

### End of Phase 2
- ✓ Multiple user processes coexist
- ✓ Init spawns shell
- ✓ Users can run tools (ls, cat, mkdir)
- ✓ Persist files across reboots

### End of Phase 3
- ✓ Ping works (ICMP)
- ✓ UDP/TCP services run
- ✓ User can telnet in (or similar)

### End of Phase 4
- ✓ Runs stably for 1+ hour
- ✓ Multi-core if attempted

## Platform Evolution

### Stage 1: QEMU Validation (Now)
- Develop and test entirely in QEMU
- Reliable serial console for debugging
- Automated test scripts

### Stage 2: Bare-Metal Image (Post-Phase 2)
- Build bootable ISO or UEFI image
- Test on QEMU with real boot sequence
- Not on physical hardware yet (risk of instability)

### Stage 3: Physical Hardware (Post-Phase 3, if stable)
- Burn to USB or boot on old laptop
- Minimal requirements: x86_64, BIOS/UEFI, 256MB RAM+
- Fallback: halt and reboot from USB if needed

## Code Organization & Practices

- **Unsafe blocks**: Every one documented with invariants
- **Testing**: QEMU run scripts verify each milestone
- **Git**: Local commits per feature, clean history
- **Documentation**: Inline comments for why (not what); external docs for overview
- **Crates**: Prefer established (x86_64, bootloader, smoltcp) over novel

## Known Limitations & Deferred

**Will NOT do (out of scope)**:
- Pre-emptive multi-core scheduling (initially)
- Full POSIX compatibility
- Hardware virtualization (KVM, Xen) emulation
- Real-time guarantees
- SELinux/AppArmor unless time permits

**Deferring to later phases**:
- Advanced IPC (message passing, shared memory)
- Dynamic module loading
- Device hotplug
- Power management (suspend, hibernate)

## Estimated Effort

- **Phase 1 (M0–M7)**: 40–60 hours (teaching-quality code)
- **Phase 2 (Userland)**: 30–40 hours
- **Phase 3 (Networking)**: 20–30 hours (if using smoltcp)
- **Phase 4 (Hardening)**: 15–20 hours
- **Phase 5 (Extended)**: 20+ hours (open-ended)

**Total**: ~150–200 hours for a solid, documented OS suitable for teaching and hobby use.

---

## Get Started

```bash
cd /home/John/github-projects/rust-os
./scripts/run-qemu.sh
```

Expected: Kernel boots, serial prints greeting, tasks run.

---

This roadmap is a living document. Priorities may shift based on discovered challenges, user feedback, or new ideas.
