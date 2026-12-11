# RustOS validation matrix (M0–M7) — evidence vs. claims

Reviewed against `docs/milestones.md` (original claims) using `tools/test.sh` (QEMU 9.1.3, 26 scenarios, all passing) plus
manual QEMU-monitor checks. "Proof" names the test scenario in `tools/test.sh`; logs are `/tmp/rustos-test-<name>.log`.
Legend: ✅ validated by a test · 🟡 works but weaker than the original wording · ❌ not implemented / claim was wrong.

## M0 Workspace
| claim | status | proof / note |
|---|---|---|
| Cargo workspace (kernel + xtask) | 🟡 | `cargo build -p kernel` is what `tools/build.sh` runs; `xtask` is not used or tested |
| x86_64-unknown-none target | ✅ | builtin target via pinned nightly (flake); old `.cargo/x86_64-bootloader.json` is unused |
| Build scripts (`run-qemu.sh`) | 🟡 | replaced by `tools/build.sh`, `qemu-run.sh`, `test.sh`, `keytest.sh`, `vgatest.sh` |
| README architecture overview | 🟡 | superseded by `docs/RUSTOS-STATE.md` |

## M1 Boot + Output
| claim | status | proof / note |
|---|---|---|
| "Bootloader crate integration" | ❌ | not used; boot is **GRUB Multiboot1 + own 32→64-bit stub** (`boot`) |
| Serial UART at 0x3F8 (TX) | ✅ | every scenario; `[BOOT]`… banner |
| Serial RX | ✅ | `kernel`, `usersh` (commands typed over serial); IRQ4 driven |
| VGA text 80x25 @ 0xB8000 | ✅ | `vga` (reads guest VGA memory via QEMU monitor), scrolling covered by long sessions |
| `print!`/`println!` macros | ✅ (now) | `kprint!`/`kprintln!` (core::fmt); used by `panic`, `mm`, `blk` scenarios |
| Panic handler with error details | ✅ (now) | `panic`: `PANIC: panicked at kernel/src/os/shell.rs:..` + message |
| banner "Framebuffer 1024x768", boot-info lines | ❌ | fiction in the old doc; real banner is `[BOOT]/RUST OS v0.1.0/HALT/[GDT]/[LONG]/[MM]…` |

## M2 Exceptions
| claim | status | proof / note |
|---|---|---|
| GDT with TSS | ✅ | `boot` ([GDT2+TSS]); monitor showed CS64, TR loaded |
| IDT, breakpoint | ✅ | `kernel` (`int3` → `[BP]`, execution resumes) |
| Divide error | ✅ | manual (`div0`) — halts kernel shell by design (not in suite; `TRIGGER_DE` build path) |
| Invalid opcode | ✅ (now) | `ud2` |
| #GP | ✅ | `isolation` (`cli` in ring 3 → vec 0xd, process killed, OS survives) |
| #PF with error code | ✅ | `isolation` (err=0x5 user→kernel), `userproofs` (stack overflow err=0x6), `kguard`, null-page guard |
| Double fault on IST stack | ✅ | `kernel` (`df`), `kguard` (kernel stack overflow lands on the IST stack and kills only that thread) |
| `extern "x86-interrupt"` handlers | 🟡 | not used: hand-written asm stubs (`isr_common`) → one Rust `exception_handler` |
| Exceptions in a thread don't take the OS down | ✅ | `isolation`, `kguard`, `userproofs` |

## M3 Memory
| claim | status | proof / note |
|---|---|---|
| Parse bootloader memory map | ✅ | `boot` ([MM] usable KiB=261631), `mem` regions |
| Frame allocator | 🟡 | `mm` (500 frames: aligned, distinct, intact, counts restored, reuse). It is **bump + free list**, not buddy; frames only below 1 GiB |
| Page tables / paging | ✅ | per-process address spaces, 4 KiB map/unmap/split (`multi`, `isolation`, `userproofs`); kernel stays on a 1 GiB identity map (no higher-half) |
| Heap allocator | ✅ | `mm` (3000 random alloc/free ops, integrity + full coalescing back to original free size); `vec` |
| "no double-free" guarantee | ❌ | not detected; a double free would corrupt the free list. Only protection is Rust ownership |
| Kernel stack guards | ✅ (now) | `kguard` |
| Memory leak freedom | ✅ | `ctrlc3`, `userproofs`: `frames allocated=1` (boot null-page table) after heavy process churn |

## M4 Interrupts
| claim | status | proof / note |
|---|---|---|
| PIC init/remap | ✅ | IRQ0/1/4 delivered; EOI correct (long sessions) |
| PIT timer | ✅ | `timer`: 301 ticks in 3 s wall clock (100 Hz) |
| "ticks print every ~10 ms" | 🟡 | ticks are counted (`uptime`), not printed |
| Keyboard IRQ1 | ✅ | `keyboard` (real PS/2 scancodes via QEMU `sendkey`, incl. Enter) |
| Enable/disable interrupts, safe sync | 🟡 | IRQ-disable critical sections (uniprocessor); **no Mutex/spinlock**; no APIC/SMP |

## M5 Tasks
| claim | status | proof / note |
|---|---|---|
| Task struct + state machine | ✅ | ready/sleep/dead/reaped visible in `ps` |
| Scheduler, timer-driven context switch | ✅ | `sched` (A/B/C interleave while shell stays live), `multi`, busy-loop preemption in `kill` |
| `yield()` | ✅ | syscall 5 / shell `yield` (smoke); exercised implicitly by exit/wait paths |
| "cooperative" scheduling | 🟡 | it is **preemptive** round-robin (superset) |
| Spinlock synchronization | ❌ | none; single CPU, IRQ-disable instead |
| Task stacks with guards | ✅ (now) | `kguard`; user stacks have an unmapped page below (`userproofs`) |
| Extras validated | ✅ | sleep (blocking), wait, kill, Ctrl-C (`kill`, `ctrlc2`, `ctrlc3`) |

## M6 Userspace
| claim | status | proof / note |
|---|---|---|
| Userspace memory mapping | ✅ | ELF segments + stack + heap per process (`fs`, `usersh`) |
| Syscall entry | 🟡 | `int 0x80` (DPL3 gate), **not** `sysret`/`syscall` |
| Init process | 🟡 | no init: the kernel shell/`fg` start programs; user `sh` is the interactive shell |
| print syscall | ✅ | write (fd) / write_console |
| CPL == 3 in userspace | ✅ (now) | `userproofs` (`cpl 3`) |
| Privileged instruction faults | ✅ | `isolation` (`cli` → #GP) |
| Ring 3 cannot touch kernel memory | ✅ | `isolation` (`evil`), `syserr` (kernel pointers rejected in 9 syscalls) |
| Syscall argument validation / error paths | ✅ (now) | `userproofs` (`syserr`: 24/24) |
| ~20 syscalls | ✅ | table in `docs/RUSTOS-STATE.md` |

## M7 Storage
| claim | status | proof / note |
|---|---|---|
| VirtIO block driver | ✅ (now; was ❌) | `blk` (PCI scan, legacy virtio-blk, polled; raw RW at sectors 1000/1001/last; out-of-range rejected) |
| Simple filesystem | 🟡 | read-only tar **initrd** + writable **tmpfs** (ramfs); persisted as a snapshot on the virtio disk; **not FAT16** |
| Persistence across reboot | ✅ (now) | `persist1`/`persist2` (two boots, same disk image), `corrupt` (checksum mismatch handled), `nodisk` |
| File descriptor table | ✅ | per-process fds, inherited stdio, pipes (`redirect`, `pipes`) |
| open/read/write/close | ✅ | `redirect`, `userproofs` (`fstest`: 10 KB write/append/read-back/truncate/unlink/COW shadow) |
| Directory navigation | ❌ | flat namespace; names may contain `/` but there are no directories, `mkdir`, or `chdir` |
| Bounds checking / handle validation | ✅ | `userproofs` (`syserr`) |
| Seek, permissions, hard limits on file size | ❌ | not implemented |

## Open items inside M0–M7 (not claimed done)
1. No double-free detection in the heap (M3).
2. No locks beyond IRQ-disable; correct only on one CPU (M4/M5).
3. Directories / FAT16 (M7); the filesystem is a flat tmpfs snapshot.
4. Kernel runs on a 1 GiB identity map (no higher-half, RAM > 1 GiB unused) (M3).
5. `sysret` fast path and a real init process (M6).
6. `xtask` unverified (M0).

## Bugs found by this review (all fixed)
- Lone sleeping thread never woke (wake pass skipped when only one task).
- Exit from a syscall with nothing else runnable spun with IF=0 (deadlock) — also in the exception-kill path (flaky hang, found by `userproofs`).
- `hlt` marked `nomem` let the compiler hoist IRQ-updated statics (keyboard hang).
