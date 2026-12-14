# OS Development Milestones

> **Evidence:** [`VALIDATION.md`](VALIDATION.md). **Now:** [`CURRENT.md`](CURRENT.md). **Weeks/GUI:** [`STAGES-AND-WEEKS.md`](STAGES-AND-WEEKS.md).
> Architecture snapshot (may lag): [`RUSTOS-STATE.md`](RUSTOS-STATE.md). Suite: `tools/test.sh` (100+ scenarios — count drifts; trust the gate log).
> Philosophy: [`IMPROVEMENTS-OVER-LINUX.md`](IMPROVEMENTS-OVER-LINUX.md). Gaps: [`GAPS-AND-OPEN-QUESTIONS.md`](GAPS-AND-OPEN-QUESTIONS.md).
> **Strategy (John, 2026-12-13):** QEMU first; **full steam** on Deck/GUI weeks **and** firm-ground leftovers. Defer metal/USB-probe impl until opened. Keep M0–M19 ladder.
> Summary table below can lag deepen/GUI — prefer VALIDATION + CURRENT for truth.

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

## Open work still inside M0–M7 (not a new milestone)

Free rein may finish these anytime (and may revisit). Keep [`VALIDATION.md`](VALIDATION.md) honest.

- [x] Directories / real path walk (`mkdir`, `chdir`, …) — M7 *(Claude: suite green; confirm in VALIDATION)*
- [x] Usable RAM beyond 1 GiB (high-half direct map, top-down frame pool) + kernel W^X — M3 *(done in QEMU, including the true higher-half kernel link and removal of the identity map)*
- [x] Heap double-free detection — M3 *(detects freeing already-free/out-of-heap memory; see VALIDATION)*
- [ ] SMP-oriented locking (or keep single-CPU explicitly forever) — M4/M5
- [x] `fork` + `exec` + exit status + real signals — M6 *(Claude: validated, see VALIDATION)*
- [ ] `syscall`/`sysret`, real init process — M6
- [ ] Verify or remove `xtask` — M0
- [ ] Keep `VALIDATION.md` in sync with every claim

### Kernel deepen backlog (priority bias toward daily-driver)

Things that make it *feel* like a real kernel. Prefer this order under free rein; not all must finish before M8 USB experiments, but do not ignore them.

| Pri | Item | Why | Home |
|-----|------|-----|------|
| 1 | **`fork` + richer process API + signals** (beyond Ctrl-C) | Unix completeness | M6 |
| 2 | **Higher-half / real per-process address spaces** | Leave 1 GiB identity-map ceiling | M3 |
| 3 | **Tiny device/driver model** | VirtIO (and later HW) plug in cleanly — not one-off hacks | M7→M9 |
| 4 | **Entropy (`getrandom`) + better time** (RTC / CLOCK_*) | Crypto, ASLR, real timestamps | M3/M4 + later net |
| 5 | **Mounts / multi-FS VFS** | Deepen VFS beyond single tmpfs+initrd story | M7 |
| 6 | **IPC beyond pipes** (e.g. Unix sockets / shm) | When apps need it | M6/M7 |
| 7 | **Framebuffer / KMS or VirtIO-GPU stub** | Path to GUI before M17/M18 | M17 prep |
| 8 | **SMP / locking story** | Before multi-core hardware push | M4/M5 |
| 9 | **Loopback / minimal net** | Already **M10**; Ethernet before Wi-Fi | M10 |

Also see [`GAPS-AND-OPEN-QUESTIONS.md`](GAPS-AND-OPEN-QUESTIONS.md) and [`IMPROVEMENTS-OVER-LINUX.md`](IMPROVEMENTS-OVER-LINUX.md).

Product philosophy: [`IMPROVEMENTS-OVER-LINUX.md`](IMPROVEMENTS-OVER-LINUX.md) (**why/how**). This file is **what/when**. John authorized free rein across M0–M19 + improvements toward daily-driver; still prove every claim; no commit/push without John.

---

## Proposed milestones after M0–M7 (M8–M19)

> Long-term product goal: bootable **RustOS daily-driver** (spare machine first, then primary). John allowed free rein to work these; still require build + test/proof + honest docs per chunk. Prefer finishing high-pri kernel deepen items when they unblock quality.

| Milestone | Name | Goal | “Done” looks like |
|-----------|------|------|-------------------|
| **M8** | Boot media / hardware | Spare PC boots RustOS from USB/disk; serial console | Smoke path on metal; QEMU still green |
| **M9** | Storage on real hardware | Persistent FS on real disk/USB partition (not only VirtIO) | Survive reboot on spare; `sync` + remount proof |
| **M10** | Minimal networking | Ethernet + enough stack to talk on the LAN | Static IP or DHCP; one useful channel (e.g. debug/net) |
| **M11** | System generations | `configuration.*`-style declare → build generation → boot → rollback | Guest Nix-free; Nix on host optional; atomic generations |
| **M12** | Secure OOTB + compat | `strict` vs `compat` security profiles | Default deny/capabilities in strict; compat for apps |
| **M13** | Spare daily driver | Usable day-to-day on a **spare** machine | Shell, files, net, updates/rollback; not primary laptop yet |
| **M14** | Primary daily driver | Contender to replace NixOS on a main machine | Apps/workflow bar set by John; longest pole |
| **M15** | Starter package set | Just enough packages to start out | Small curated set (shell tools, editor, build helpers, maybe browser later) — **not** nixpkgs-scale |
| **M16** | Wi-Fi | Wireless networking on supported hardware | Associate + IP on at least one known adapter; documented limits |
| **M17** | GPU / graphics output | Beyond VGA text — usable graphical framebuffer or GPU path | Modeset/framebuffer (or VirtIO-GPU in QEMU first); foundation for GUI |
| **M18** | GUI / desktop | Graphical session users can live in | Minimal desktop/compositor + input; not full GNOME/KDE clone |
| **M19** | Wide hardware support | More than one golden spare machine | Matrix of tested boards/laptops; clear unsupported list |

### M8–M19 detail (when opened)

#### M8: Boot media / hardware
**Goal**: leave “QEMU-only” without abandoning the test suite mindset.  
- [ ] USB (or disk) image boots on a **spare** PC  
- [ ] Serial console (USB–UART) preferred for logs  
- [ ] Document BIOS/UEFI/boot steps; no silent disk wipe  

#### M9: Storage on real hardware
**Goal**: persistence without VirtIO.  
- [ ] Driver path for real block device (e.g. AHCI or USB mass storage — choose one first)  
- [ ] Persist + remount proof across power cycle on spare hardware  

#### M10: Minimal networking
**Goal**: talk to the LAN (**Ethernet first**; Wi-Fi is **M16**).  
- [x] NIC bring-up + IP (virtio-net + DHCP) — *QEMU only; see VALIDATION.md M10 section*  
- [x] ping, UDP, DNS, TCP client + server (HTTP) — *QEMU user-net; not yet on real hardware*  

#### M11: System generations
**Goal**: NixOS-*feeling* updates without requiring Nix in the guest.  
- [x] Classical `configuration.*`-style machine config (`configuration.rustos`) — *docs/GENERATIONS.md*  
- [x] Build immutable generations; boot menu; rollback — *QEMU/ISO only; not yet on a real disk*  
- [x] Host Nix optional; custom `rustos-build` allowed (Python host tool today)  

#### M12: Secure OOTB + compat
**Goal**: secure defaults without blocking eventual daily use.  
- [x] `security.default = "strict"` (deny-by-default / capabilities) — *docs/SECURITY-PROFILES.md*  
- [x] `security.default = "compat"` for app-friendlier daily driver  

#### M13: Spare daily driver
**Goal**: RustOS as the everyday OS on a **spare** machine.  
- [ ] Stable enough for John’s defined daily tasks on that box  
- [ ] Generations + rollback relied on in practice  

#### M14: Primary daily driver
**Goal**: contender to replace NixOS on a primary machine.  
- [ ] Bar defined by John (apps, net, workflow)  
- [ ] Not claimed until M13 is real and soaked  

#### M15: Starter package set
**Goal**: just enough packages to start out — not a nixpkgs mirror.  
- [ ] Curated minimal set declared via `configuration.*` / generations (e.g. coreutils-like tools, editor, fetch, maybe git)  
- [ ] Install/update story tied to generations + rollback  
- [ ] Explicit non-goal: shipping thousands of packages  

#### M16: Wi-Fi
**Goal**: wireless on a small set of supported chips/adapters.  
- [ ] One golden Wi-Fi path documented (USB dongle and/or one onboard chip)  
- [ ] Scan / associate / IP; failure modes documented  
- [ ] Ethernet (M10) remains the reliable fallback  

#### M17: GPU / graphics output
**Goal**: leave pure VGA text for real display output.  
- [x] Framebuffer / VirtIO-GPU path in QEMU (Weeks 3–4; full steam) — see `STAGES-AND-WEEKS.md`  
- [ ] Evidence: dedicated graphical smoke in `tools/test.sh` + keep serial for debug  
- [x] Foundation for desktop (**M18** opened under full steam)

#### M18: GUI / desktop
**Goal**: a usable graphical environment for daily work.  
- [x] Windowing + input + Deck shell (Weeks 5–8)  
- [x] Starter apps (Weeks 9–14: filemgr, editor, terminal, sysmon, settings, browser stub)  
- [ ] Align chrome with `desktop_environment.md` (gen/profile/caps); move more UI to userspace over time  
- [ ] Not a full GNOME/KDE port unless John expands scope later  

#### M19: Wide hardware support
**Goal**: more than one golden machine.  
- [ ] Hardware compatibility matrix (works / partial / unsupported)  
- [ ] At least N machines or device classes John cares about (define N when opened)  
- [ ] CI or manual soak checklist per supported target  

## Verification Checklist
1. **Compilation**: `tools/build.sh` (no warnings in kernel or user programs)
2. **QEMU**: `tools/test.sh` — 111 checks, `ALL PASS` (audit gate runs recorded in VALIDATION.md)
3. **Serial output**: logs in `/tmp/rustos-test-*.log`
4. **Git**: checkpoint commits when John authorizes; Grok pushes when asked (e.g. `8574022` on `origin/main`)
5. **Documentation**: this file, `VALIDATION.md`, `RUSTOS-STATE.md`, `IMPROVEMENTS-OVER-LINUX.md`
6. **Post–M7**: M8–M19 allowed under John's free rein; still prove claims; prefer kernel deepen backlog priorities; no commit/push without John
