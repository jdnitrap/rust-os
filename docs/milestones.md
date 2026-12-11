# OS Development Milestones

> **Rewritten after the M2–M7 review (test mode).** The previous version claimed every milestone "✅ Complete" from unbuilt code.
> Status below reflects what is actually booted and tested in QEMU. Full evidence: [`VALIDATION.md`](VALIDATION.md).
> Current architecture: [`RUSTOS-STATE.md`](RUSTOS-STATE.md). Run everything: `tools/test.sh` (26 scenarios).
> Original text is preserved in git history (`git show 04e25c1:docs/milestones.md`).

## Status Summary

| Milestone | Name | Status | Evidence | Known gaps |
|-----------|------|--------|----------|------------|
| M0 | Workspace | ✅ Validated (build path) | `tools/build.sh` builds kernel + user programs + initrd + ISO | `xtask` unused/untested |
| M1 | Boot + Output | ✅ Validated | `boot`, `vga`, `panic`; GRUB Multiboot1 → long mode; COM1 TX/RX, VGA with scroll, `kprintln!`, panic message | no framebuffer; bootloader crate not used (GRUB) |
| M2 | Exceptions | ✅ Validated | #BP #UD #GP #PF #DF(IST) all exercised; faults in a thread kill only that thread | handlers are asm stubs, not `extern "x86-interrupt"` |
| M3 | Memory | ✅ Validated (with limits) | memmap, frame allocator, 4 KiB paging, per-process address spaces, heap, stack guards; heap/frame stress tests | bump+free-list (not buddy); 1 GiB identity map; no double-free detection |
| M4 | Interrupts | ✅ Validated (with limits) | PIC/PIT 100 Hz (301 ticks / 3 s), PS/2 keyboard (monitor `sendkey`), serial RX IRQ | IRQ-disable instead of spinlocks; PIC only (no APIC/SMP) |
| M5 | Tasks | ✅ Validated | preemptive round-robin, sleep/wait/kill/Ctrl-C, no leaks after churn | not cooperative-only; no spinlocks |
| M6 | Userspace | ✅ Validated | ring 3 (CPL 3), ELF loader, ~20 syscalls, isolation + argument validation (24/24 error paths) | `int 0x80` not `sysret`; no init process / fork |
| M7 | Storage | ✅ Validated (with limits) | virtio-blk driver, initrd + tmpfs, fds/pipes, persistence across boots, corruption handling | no FAT16; no directories, seek or permissions |

**Build**: `tools/build.sh` (nix flake, pinned rust-overlay nightly; QEMU from the flake). **Test**: `tools/test.sh`.

## M0: Workspace
**Goal**: build infrastructure and project structure.
- [x] Cargo workspace (kernel, xtask); builtin `x86_64-unknown-none` target; flake with pinned nightly
- [x] Build + QEMU scripts (`tools/`)
- [ ] `xtask` (present, not used)

## M1: Boot + Output
**Goal**: boot and demonstrate output via serial/VGA.
- [x] GRUB Multiboot1 entry, 32-bit stub → long mode (see RUSTOS-STATE: why the earlier GDT attempts failed)
- [x] Serial UART 16550 at 0x3F8 (TX polled, RX interrupt driven)
- [x] VGA text 80x25 with scrolling
- [x] `kprint!`/`kprintln!`, panic handler with location + message

Expected boot log (serial):
```
[BOOT]
RUST OS v0.1.0
HALT
[GDT]
[LONG]
[MM] usable KiB=261631 heap KiB=4096
[GDT2+TSS]
[PAGING] null page unmapped
[IDT]
[BP]
[BP-RETURNED]
[IRQ ON]
[BLK] virtio-blk: ...   (only with a disk attached)
> 
```

## M2: Exceptions
**Goal**: GDT/TSS/IDT and CPU exception handling.
- [x] GDT (kernel, user, TSS), IDT 0–31, breakpoint, #UD, #GP, #PF with CR2/error code, #DF on its own IST stack
- [x] A faulting thread/process is killed without taking the system down

## M3: Memory
**Goal**: paging and heap allocation.
- [x] Multiboot memory map, frame allocator (bump + free list), coalescing heap (`Vec`/`Box` work)
- [x] Page tables: 4 KiB map/unmap, 2 MiB split, per-process address spaces, null page unmapped, stack guard pages
- [ ] Higher-half kernel / >1 GiB RAM; buddy allocator; double-free detection

## M4: Interrupts & Devices
**Goal**: timer and keyboard.
- [x] PIC remap, PIT 100 Hz tick counter, PS/2 keyboard (set 1, Shift, Ctrl-C), COM1 RX IRQ
- [ ] Locking primitives for SMP (single CPU only; IRQ-disable critical sections)

## M5: Tasks
**Goal**: task scheduling.
- [x] Task state machine, round-robin, timer preemption, `yield`, `sleep`, `wait`, `kill`, Ctrl-C
- [x] Per-task kernel stacks with guard pages; stacks/frames/fds reclaimed at reap

## M6: Userspace
**Goal**: execute code in ring 3.
- [x] ELF64 loader, per-process address space, `iretq` into ring 3, `int 0x80` syscalls
- [x] Privileged instructions fault; kernel memory protected; all user pointers validated
- [x] User-space shell (`sh`) with pipes and redirection
- [ ] `syscall`/`sysret`, init process, `fork`

## M7: Storage
**Goal**: filesystem and VirtIO block device.
- [x] virtio-blk (legacy PCI transport, polled) — raw sector read/write verified
- [x] Read-only tar initrd (GRUB module) + writable tmpfs; snapshot persisted on the virtio disk (`sync`, auto-load at boot)
- [x] Per-process fd table, `open/read/write/close/pipe/unlink`
- [ ] FAT16/ext2, directories, seek, permissions

## M8
Not started; out of scope until M0–M7 are reviewed.

## Verification Checklist
1. **Compilation**: `tools/build.sh` (no warnings in kernel or user programs)
2. **QEMU**: `tools/test.sh` — 26 scenarios, `ALL PASS`
3. **Serial output**: logs in `/tmp/rustos-test-*.log`
4. **Git history**: not committed yet (test mode; commit only with John's authorization)
5. **Documentation**: this file, `VALIDATION.md`, `RUSTOS-STATE.md`
