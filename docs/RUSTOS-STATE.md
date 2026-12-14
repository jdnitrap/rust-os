# RustOS — state snapshot (early test-mode write-up)

> **Partially stale.** Prefer [`CURRENT.md`](CURRENT.md) + [`VALIDATION.md`](VALIDATION.md) for what is proven now (higher-half, FAT rw, SMP, Deck/GUI weeks). This file is kept for the Multiboot/GDT root-cause narrative and an older module/syscall map.

Boots under **GRUB Multiboot1** on QEMU x86_64, runs a 64-bit kernel with preemptive threads, ring-3 processes loaded
from an ELF ramdisk, a writable tmpfs, file descriptors, pipes and a user-space shell.

## Root cause of the Phase 5/6 GDT failures
GRUB's Multiboot1 hands control to the kernel in **32-bit protected mode, paging off** (`CS32`, `CR0=0x11`, `EFER=0`).
The kernel was an ELF64 whose "64-bit" code was therefore being executed as 32-bit code, so no GDT/segment experiment
could work. Fix: a real 32-bit entry stub (`os/boot.rs`) that builds identity-mapped page tables, enables PAE + EFER.LME,
turns on paging, loads a 64-bit GDT and far-jumps to long mode. Verified with the QEMU monitor (`info registers`:
`CS64`, `EFER=0x500`, `CR0.PG=1`).

## Layout (`kernel/src/os/`)
| file | role |
|---|---|
| `boot.rs` | 32-bit Multiboot entry → long mode, boot stack, boot page tables (1 GiB identity, 2 MiB pages) |
| `gdt.rs` | runtime GDT (kernel code/data, user data 0x1b / code 0x23, TSS 0x28), IST1 stack for #DF |
| `idt.rs`, `irq.rs` | IDT (exceptions 0–31, IRQs 32–47, `int 0x80` DPL3 gate), PIC remap, PIT 100 Hz, i8042; exceptions in a thread kill only that thread |
| `mm.rs` | Multiboot memmap, frame allocator (bump + free list), 4 MiB coalescing heap (`GlobalAlloc`, IRQ-safe) |
| `paging.rs` | 4 KiB mappings, per-process address spaces (private PDPT slots ≥ 1, shared identity map), null page unmapped |
| `sched.rs` | kernel threads, round-robin, timer preemption (50 ms), `sleep_ticks`, `wait_pid`, reaping, CR3 + TSS.rsp0 switch |
| `user.rs` | ELF64 loader, ring-3 entry, syscall dispatcher |
| `fs.rs`, `vfs.rs` | read-only ustar initrd (GRUB module) + writable tmpfs overlay, fd table (`Fd`), pipes |
| `virtio.rs` | PCI config scan + legacy virtio-blk driver (polled); `vfs.rs` adds `disk_sync`/`disk_load` (tmpfs snapshot) |
| `signals.rs`, `usermem.rs`, `time.rs` | signal delivery/sigreturn; the only code touching user memory; RTC time + entropy pool |
| `pci.rs`, `netdev.rs`, `net.rs`, `tcp.rs` | PCI bus-0 enumeration; virtio-net driver; Ethernet/ARP/IPv4/ICMP/UDP/DHCP stack; TCP (fds: `Fd::Tcp`/`Fd::Udp`) |
| `console.rs`, `kbd.rs` | COM1 + VGA text console (scrolling), PS/2 keyboard (set 1, Shift) |
| `shell.rs` | kernel debug shell (`help` lists commands) |

User programs live in `user/*.rs` (Rust, `no_std`, linked at 0x4000_0000 by `user/user.ld`, runtime in `user/ulib.rs`);
`tools/build-user.sh` builds them and packs `initrd/` + binaries into `initrd.tar`.

## Syscalls (`int 0x80`, rax = number, args rdi rsi rdx r8 r9; result in rax, `u64::MAX` = error)
| nr | name | args |
|---|---|---|
| 1 | write_console | ptr, len (raw console, bypasses fds) |
| 2 | exit | status |
| 3 | sleep | ticks (10 ms) |
| 4 | ticks | |
| 5 | yield | |
| 6 | readfile | name ptr/len, buf ptr, buf len → file size |
| 7 | getarg | buf, cap → length |
| 8 | getpid | |
| 9 | sbrk | n → old break (16 MiB cap) |
| 10 | spawn | name ptr/len, args ptr/len → pid (console stdio) |
| 11 | wait | pid → exit status |
| 12 | getchar | blocking console byte |
| 13 | readdir | index, buf, cap → name length |
| 14 | spawn2 | name, args, stdio = stdin\|stdout<<16 (0xffff = inherit) |
| 20 | open | path, len, flags (0 read, 1 write/trunc, 2 append) → fd |
| 21 | close | fd |
| 22/23 | read/write | fd, buf, len (0 = EOF) |
| 24 | pipe | ptr to `[u32;2]` |
| 15 | kill | pid, sig (0 = SIGKILL); signals to self allowed |
| 18 | fork | → child pid (0 in the child) |
| 19 | exec | name, len, args, len (replaces the process image; returns only on failure) |
| 27/28/31 | mkdir / chdir / rmdir | path, len |
| 29 | getcwd | buf, cap |
| 30 | readdir2 | path, len, index, buf, cap → `"d\|f size name"` |
| 32 | signal | sig, handler (0 default, 1 ignore, else user fn), restorer |
| 33 | sigreturn | (called by the restorer; restores the saved trap frame) |
| 16 | taskinfo | index, buf, cap → `"pid name state"` line |
| 17 | sync | flush tmpfs to the virtio disk → file count |
| 40 | getrandom | buf, len |
| 41 | time | → Unix seconds (UTC) |
| 50 | netinfo | buf, cap → `mac=.. ip=.. mask=.. gw=.. dns=.. up\|down` |
| 51 | udp_socket | port (0 = ephemeral) → fd |
| 52 | sendto | fd, ip (be u32), port, buf, len |
| 53 | recvfrom | fd, buf, cap, timeout ticks, src ptr → len |
| 54 | ping | ip, timeout → rtt ticks |
| 55 | tcp_connect | ip, port → fd (read/write/close are the normal fd calls) |
| 56 | tcp_listen | port → fd |
| 57 | tcp_accept | listener fd, timeout, peer ptr → fd |
| 26 | unlink | path, len (tmpfs only) |

User pointers are validated page-by-page (`is_user`) before the kernel touches them.

## Process model (fork, exec, signals)
- Every entry from ring 3 saves a full `TrapFrame` (idt.rs `isr_common`, one path for exceptions, IRQs and `int 0x80`).
- `fork` copies all user pages; the child resumes from a copy of the parent's trap frame with `rax = 0`. `exec` swaps in a new address space.
- Signals: per-process pending mask + handler table; delivery happens just before returning to ring 3 (syscall exit, timer IRQ);
  a handler runs on the user stack above a saved `TrapFrame`, and its restorer calls `sigreturn`. Blocking syscalls return early when an unignored signal arrives.
- Ctrl-C now sends SIGINT (default action: terminate, status 130) to every process except shells named `sh`.

## Kernel quality
Budgets and invariants: `docs/KERNEL-QUALITY.md` (`tools/audit.sh`, `docs/UNSAFE-BUDGET.txt`); NX enforced for user pages.

## Filesystem layout
See `docs/LAYOUT.md` (not an FHS clone): `/bin` `/etc` read-only; `/home` `/state` persisted; `/tmp` scratch.

## Process control (kill / Ctrl-C), original design notes
- Serial RX is interrupt driven (IRQ4 → ring buffer); Ctrl-C (0x03 on serial, or Ctrl+C on the PS/2 keyboard) is intercepted in the
  IRQ handler and never queued.
- Ctrl-C kills every live user process except shells named `sh`; the kernel prints `^C`.
- A process that is *inside a syscall* (blocked on a pipe, console, sleep, wait) is only flagged `killed` and exits at the next safe
  point (blocking loops check the flag; the syscall wrapper calls `task_exit`). This guarantees fds are dropped and pipe ends closed
  (readers see EOF) and no kernel state is left half-updated. A process running user code is terminated immediately.
- `kill <pid>`, `ps` are ordinary user programs on syscalls 15/16.

## Build and test
```
tools/build.sh     # build in /home/John/github-projects/rustos/rust-os-build, cargo build, user programs, initrd, kernel.iso
tools/test.sh      # build + 48 QEMU scenarios with assertions (ALL PASS expected); SKIP_BUILD=1 to reuse the ISO
tools/qemu-run.sh "cmd1;;cmd2" [extra_s] [gap_s]   # drive the kernel shell over serial (RUSTOS_DISK=img attaches a virtio disk; a virtio-net NIC with QEMU user networking is on by default, RUSTOS_NET_ARGS overrides)
tools/keytest.sh u p t ...   # PS/2 key injection via the QEMU monitor;  tools/vgatest.sh  # dump VGA text memory
```
Logs: `/tmp/rustos-build.log`, `/tmp/rustos-user-build.log`, `/tmp/rustos-test-<scenario>.log`.
Host QEMU is used (`/run/current-system/sw/bin`), since the nix-shell QEMU hits a glibc mismatch.
Try it by hand: boot, then at `>` type `fg sh`, then e.g. `seq 5 | wc`, `echo hi > f`, `cat f | upper`, `memtest`, `exit`.

## Lessons / bugs found on the way
- `hlt` in a polling loop must not be `nomem`: the compiler hoisted IRQ-updated statics out of the loop.
- Blocking in a syscall runs with IF=0: idle paths must `sti; hlt; cli`, or a lone exiting/sleeping thread deadlocks.
- `schedule()` must run the sleeper wake pass even with one task.
- Hard-killing a task blocked in a syscall would leak the `Fd` it holds on its kernel stack: kills are deferred to a safe point instead.
- Spawned program stdio is a *copy* of selected fds; pipe ends are reference counted and closed on exit so readers see EOF.

## Known limits / next
Validation status per milestone: `docs/VALIDATION.md`.
No fork/exec-replace, no real signals (only kill/Ctrl-C), no real disk or writable persistence, identity map capped at 1 GiB (no higher-half),
no SMP, no ACPI/APIC (legacy PIC/PIT), single address space for kernel threads. Candidates: higher-half kernel, ATA/virtio-blk,
FAT/ext2-lite, `fork`, signals/Ctrl-C, SYSCALL/SYSRET, proper user-pointer copy helpers with fault recovery.
