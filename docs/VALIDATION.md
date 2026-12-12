# RustOS validation matrix (M0–M7) — evidence vs. claims

Reviewed against `docs/milestones.md` (original claims) using `tools/test.sh` (QEMU 9.1.3, 152 checks in `tools/test.sh`, all passing — see gate result #8 below) plus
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
| Frame allocator | 🟡 | `mm` (500 frames: aligned, distinct, intact, counts restored, reuse). **Top-down pool over every usable RAM range + free list** (not buddy). Since firm-ground C1 it is *not* limited to 1 GiB: `bigmem2048`/`bigmem5120` allocate and verify frames at 0x7ff… and 0x17ff… |
| Page tables / paging | ✅ | per-process address spaces, 4 KiB map/unmap/split (`multi`, `isolation`, `userproofs`); **true higher-half kernel**: image linked at `0xFFFFFFFF80000000`+phys, heap and every frame reached through a no-execute direct map of all RAM at `0xFFFF800000000000`+phys, boot identity map removed, user address spaces contain no low kernel memory (`highhalf`, `bigmem*`, `wx`) |
| Heap allocator | ✅ | `mm` (3000 random alloc/free ops, integrity + full coalescing back to original free size); `vec` |
| double-free detection | 🟡 (now) | `dfheap`/`dfframe`: freeing a block that is already free (or outside the heap) panics with a clear message; frame allocator rejects double/never-allocated frames. Cannot detect freeing a block that has since been *re-allocated* (would need an allocation map) |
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
| `fork` / `exec` | ✅ (now) | `fork`: child gets a private copy of every user page (`forktest`: parent/child memory isolation), inherits fds/cwd/handlers; pipes work across fork; `exec` replaces the image; 8-child stress + no frame leak (`forkleak`) |
| Exit status, `wait` | ✅ (now) | `fork`: `exit_code(7)` comes back through `wait`; killed = 128+sig, fault = 139; SIGCHLD raised in the parent |
| Signals | ✅ (now) | `signals` (8 checks): handlers run on the user stack with sigreturn, default/ignore dispositions, SIGKILL uncatchable, delivery into a spinning process (from the timer IRQ), interrupted sleep, self-signal |
| Unified trap frame | ✅ (now) | all entries from ring 3 (exceptions, IRQs, `int 0x80`) save/restore the full register set (`TrapFrame`); prerequisite for fork/signals |
| print syscall | ✅ | write (fd) / write_console |
| CPL == 3 in userspace | ✅ (now) | `userproofs` (`cpl 3`) |
| Privileged instruction faults | ✅ | `isolation` (`cli` → #GP) |
| Ring 3 cannot touch kernel memory | ✅ | `isolation` (`evil`), `syserr` (kernel pointers rejected in 9 syscalls); all user-memory access goes through `usermem.rs` (range-checked copies, bounce buffers) |
| No-execute user pages | ✅ (now) | `nx_stack`/`nx_heap`/`nx_data`: jumping into stack/heap/.data → #PF `err=0x15` (instruction fetch); `nx_ok`: normal code still runs |
| Wall clock / entropy | ✅ (now) | `time+entropy`: guest `date` within the host's clock window (CMOS RTC + ticks); `rand`: distinct outputs, ~50% bit balance. RDRAND used if the CPU has it; otherwise TSC-jitter pool — **not cryptographic-grade without hardware entropy** |
| Kernel size/unsafe budget | ✅ (now) | `audit`: `tools/audit.sh --check` (3002 loc, 169 unsafe, 42 static mut vs ratcheted budgets in `docs/UNSAFE-BUDGET.txt`) |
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
| Directory navigation | ✅ (now) | `dirs`: path walk with `.`/`..`, per-process cwd (inherited by children), `mkdir`/`rmdir`/`chdir`/`getcwd`/`readdir2`, `cp`/`mv`/`touch`, directories persisted (`dirpersist1/2`) |
| Layout policy (docs/LAYOUT.md) | ✅ (now) | `dirs`, `userproofs` (`fstest`): `/bin` `/etc` read-only, no top-level files, writes only under `/home` `/state` `/tmp`; `/tmp` never persisted (`dirpersist2`) |
| Bounds checking / handle validation | ✅ | `userproofs` (`syserr`) |
| Seek, permissions, hard limits on file size | ❌ | not implemented |

## M10 Minimal networking (done early, in QEMU only)
| claim | status | proof / note |
|---|---|---|
| PCI enumeration (device model, part 1) | 🟡 | `lspci` lists bus 0 (`pci.rs`); virtio-net uses `pci_find`, **but virtio-blk still does its own separate scan** (`virtio.rs`) — the tiny device model is **incomplete (two probe paths, bus 0 only, no hot-plug, no interrupts/MSI)** |
| virtio-net driver | ✅ | `net`: MAC read, RX/TX rings, polled by the "net" kernel thread (10 ms latency; no NIC IRQ yet) |
| DHCP client | ✅ | `net`: lease `10.0.2.15`, gw `10.0.2.2`, dns `10.0.2.3` from QEMU's SLIRP server |
| ARP + ICMP echo | ✅ | `net`: `ping 10.0.2.2` 4/4; the guest also answers ARP/ICMP requests |
| UDP sockets | ✅ | `net`: `udpecho` round trip against a host-side UDP server (`ECHO:hello from rustos`) |
| DNS (user-space `nslookup` over UDP) | ✅ | `net`: `localhost -> 127.0.0.1`; `dns`/`dns-real`: **`example.com` resolves through QEMU's resolver (10.0.2.3 → host) to an address the host itself returns**, and a nonexistent name gives NXDOMAIN (`rcode 3`). A-records only, no TCP fallback/retries/caching; needs host DNS (the check SKIPs if the host is offline) |
| TCP client | ✅ | `tcp`: `httpget` fetches 200 + body and a 404 from a host Python web server; connection refused → clean failure (RST handled) |
| TCP server | ✅ | `httpd-from-host`: guest `httpd` serves files; the host fetches them through QEMU port forwarding (`/etc/motd` 200, `/nosuch` 404) |
| Works without a NIC | ✅ | `nonet`: boot continues, `ifconfig` reports "no network device" |
| Limits | 🟡 | TCP has no congestion control, out-of-order buffering, TIME_WAIT or SACK; fixed 300 ms RTO; IPv4 only, no fragmentation reassembly; one NIC; no IPv6; **not tested on real hardware/real networks**; Ethernet only (Wi-Fi is M16) |

## M11 System generations (host builder + GRUB menu, QEMU only) — see docs/GENERATIONS.md
| claim | status | proof |
|---|---|---|
| declare → build immutable generation | ✅ | `gen`: `configuration.rustos` → `generations/N/{kernel,initrd.tar,manifest.json}`, read-only files/dirs |
| boot the default generation | ✅ | `gen`: default boots generation 2 (hostname, motd, package set come from the config) |
| rollback | ✅ | `gen`: `rollback` makes generation 1 the default; it boots with its own hostname/packages |
| menu with all generations | ✅ | `gen`: grub.cfg lists both, `[default]` marked |
| integrity | ✅ | `gen`: `verify` passes, then detects a tampered initrd |
| bad config rejected atomically | ✅ | `gen`: unknown package → error, no partial generation |
| guest is Nix-free | ✅ | the booted system only sees `/etc` and `/bin`; builder is host Python |
| Not yet | ❌ | on-disk install / GRUB-on-disk rollback, signatures, dependency-aware packages |
| **Honest limits** | 🟡 | (1) Immutability is **host-side only**: generation files are `chmod 0444`/dirs `0555` plus sha256 hashes in the manifest — the owner can still `chmod` and edit; `verify` *detects* that, nothing *prevents* it, and the booted guest has no say. (2) The kernel in a generation is **copied from the last `cargo build`**, not rebuilt from `configuration.rustos`; the config selects packages and `/etc` files, not kernel features. (3) Generations are ISO staging trees, not installed on a disk. |

## M12 Secure OOTB + compat (capabilities) — see docs/SECURITY-PROFILES.md
| claim | status | proof |
|---|---|---|
| profile selected by the system image | ✅ | `sec`: `[SEC] profile strict/compat` from `/etc/security` |
| default-deny sensitive syscalls (strict) | ✅ | `sec`: ping denied + audited (`[CAP] deny ... needs=net`), sync denied; file writes still work |
| explicit grants | ✅ | `sec`: `fg -c net,fs,spawn sh` → `4/4 replies` |
| capabilities can only shrink | ✅ | `sec`: `captest` (`setcaps(all)` is a no-op), `capsh none touch` loses fs |
| caps enforced at *use* of an open fd | ✅ | `sec` (`captest`): write works, `setcaps(0)`, then the same fd's write **and** a new open-for-write are denied; `capfd`: a connected TCP socket's read/write are denied after dropping `net`. (Found by the audit gate: before this fix caps were checked only at open/create.) |
| no ambient root | ✅ | no uid/root concept; kernel threads trusted, user processes never |
| compat profile | ✅ | `sec`: generation 2 (compat) pings by default |
| Not yet | ❌ | per-path caps, device caps, per-program syscall allow-lists, users/auth, binary-compat shim |

## Audit gate result #9 — after writable FAT, runtime mount, orphan re-parenting, idle/ABI/repro checks
Run 2026-12-12 on QEMU 9.1.3. Full log: `docs/obsidian/audit-gate9-full.log`.

**Summary: 192 PASS, 1 FAIL (`sec:nogrow`), exit 1 — not a clean run.** The failure was a stale test assumption, not a kernel bug: `captest` tried to "grow" caps with the literal `127`, which was every capability until the new `mount` capability made the full set `255`. `captest` now passes `0xffffffff` (sets every bit); `sec:caps cannot grow` passes standalone after the fix. The next full gate confirms the whole suite together. Earlier in the same session the first run of this gate set also caught a real test bug in the new reproducible-build check (the initrd embeds `/etc/generation`, so two generations can never be byte-identical): it now compares the kernel hash and every other tar member.
- New and green in this run: `fatrw:*` (38 checks), `orphan`, `idleirq`, `abi` (no raw user-pointer access outside usermem), `gen:reproducible`.

## Firm ground: writable second filesystem + runtime mount (QEMU)
| claim | status | proof |
|---|---|---|
| FAT12/16/32 volumes can be mounted **read-write at runtime** (`mount <disk> [rw]` / `umount`, syscalls 65/66, new `mount` capability; boot-time mount stays read-only) | ✅ | `fatrw:*remounted read-write`, `fatrw:mount needs the mount capability`, `fatrw:boot-time mount stays read-only` |
| create, replace, append, unlink, mkdir, rmdir through the normal syscalls and shell redirects | ✅ | `fatrw:*create/replace/append/mkdir/unlink/rmdir` on all three FAT types |
| the volume stays a valid FAT: **host `fsck.fat` finds it clean** and host `mtools` reads every file the guest wrote (a 150000-byte file byte-for-byte) | ✅ | `fatrw:*fsck.fat…clean`, `fatrw:*host mtools…`, `fatrw:*host reads the 150000-byte copy` |
| unlinking a long-name file also removes its VFAT fragments (host agrees) | ✅ | `fatrw:*unlinking a long-name file` |
| names that would need a VFAT long-name entry are refused instead of mangled | ✅ | `fatrw:names needing VFAT long entries are refused` |
| a bug found on the way: the block poll loop slept with interrupts off (hung forever on the first write) — it now only sleeps when a timer tick can wake it | ✅ | every `fatrw` write |
| **Not claimed** | ❌ | crash safety (no journal: a power cut mid-write can leave a half-written file or lost clusters; no fsck here); data reaches the disk when the *last* descriptor closes (a file still open at power-off is lost); creating long/mixed-case names; second mount points / `/etc/fstab`; partitions; ext2; seek/permissions |

## Firm ground: orphan re-parenting
| claim | status | proof |
|---|---|---|
| when a process exits its children are adopted by `init` (or the kernel shell when no init runs); new syscall `getppid` | ✅ | `orphan` (grandchild's parent pid changes from the dead parent to the heir) |

## Audit gate result #8 — after the true higher-half kernel (full `tools/test.sh`, fresh build, unfiltered log)
Run 2026-12-12 on QEMU 9.1.3. Full log: `docs/obsidian/audit-gate8-full.log` (audit table: `docs/obsidian/audit-gate8-audit.log`).

**Summary: 152 PASS, 0 FAIL, 0 SKIP — `ALL PASS`, exit 0.** New since gate #7: `highhalf`, `highhalf-no-hole`; the isolation check now expects `err=0x4` for a user read of low memory (nothing is mapped there any more; it used to be `0x5`, a supervisor-only mapping). The 2 GiB / 5 GiB big-RAM scenarios pass on the new layout.
- `audit`: TOTAL            5049      184          38        47 / AUDIT OK (budgets: unsafe<=190 static_mut<=39 loc<=5100)

## Audit gate result #7 — after multi-FS (FAT mounts) and the `unsafe` reduction (full `tools/test.sh`, fresh build, unfiltered log)
Run 2026-12-12 on QEMU 9.1.3. Full log: `docs/obsidian/audit-gate7-full.log` (audit table: `docs/obsidian/audit-gate7-audit.log`).

**Summary: 150 PASS, 0 FAIL, 0 SKIP — `ALL PASS`, exit 0.** New since gate #6: the 20 `fat:*` checks (FAT12/16/32, VFAT, nested dirs, 300 KB checksum vs host, read-only mount, cyclic chain, non-FAT disk).
- `audit`: TOTAL            4998      181          38        46 / AUDIT OK (budgets: unsafe<=190 static_mut<=39 loc<=5100) (`unsafe` 213 → 181 by routing ~47 task-table dereferences through one accessor; budget ratcheted to 190)

## Audit gate result #6 — after flight recorder, persistent log, SYSCALL entry, user-space init, ABI check (full `tools/test.sh`, fresh build, unfiltered log)
Run 2026-12-12 on QEMU 9.1.3. Full log: `docs/obsidian/audit-gate6-full.log` (audit table: `docs/obsidian/audit-gate6-audit.log`).

**Summary: 130 PASS, 0 FAIL, 0 SKIP — `ALL PASS`, exit 0.** New since gate #5: `events`, `klog1/2`, `klogcrash1/2`, `syscall`, `initloop`, `abi`, the cap-deny recorder check in `sec`, and the user-space init checks in `daily`.
- `audit`: TOTAL            4724      207          35        46 / AUDIT OK (budgets: unsafe<=212 static_mut<=38 loc<=4850)

## Audit gate result #5 — after crash-consistency, OOM honesty, frame bitmap (full `tools/test.sh`, fresh build, unfiltered log)
Run 2026-12-12 on QEMU 9.1.3. Full log: `docs/obsidian/audit-gate5-full.log` (audit table: `docs/obsidian/audit-gate5-audit.log`).

**Summary: 121 PASS, 0 FAIL, 0 SKIP — `ALL PASS`, exit 0.** New since gate #4: `crash1/2/3`, `crash-atomic`, `crashauto1/2`, `oom`, `oom-recovered`, `oom-no-panic`, `oom-refused`.
- `audit`: TOTAL            4582      203          35        43 / AUDIT OK (budgets: unsafe<=206 static_mut<=38 loc<=4700)
- Bugs found *by the new tests* and fixed in this stage: (1) the kernel heap was exhausted by a per-page process record (`umaps`, ~24 B per 4 KiB page) → a memory hog panicked the kernel; user memory is now derived from the page tables instead; (2) the double-free check walked the whole free list on every `free_frame` (O(n²), hung when ~100k frames were freed) → replaced by an O(1) allocation bitmap that also catches free-of-never-allocated frames.

## Audit gate result #4 — after firm-ground C1 (direct map, big RAM, kernel W^X) (full `tools/test.sh`, fresh build, unfiltered log)
Run 2026-12-12 on QEMU 9.1.3. Full log: `docs/obsidian/audit-gate4-full.log` (audit table: `docs/obsidian/audit-gate4-audit.log`).

**Summary: 111 PASS, 0 FAIL, 0 SKIP — `ALL PASS`, exit 0.** New since gate #3: `bigmem2048`, `bigmem2048-reboot`, `bigmem2048-above-1GiB`, `bigmem5120` (+`-reboot`, `-above-1GiB`, `-above-4GiB`), `wx`, `wx-all-blocked`.
- `audit`: TOTAL            4487      201          37        43 / AUDIT OK (budgets: unsafe<=206 static_mut<=38 loc<=4550) (budgets re-baselined with the reason in `docs/UNSAFE-BUDGET.txt`)
- The long soak (8 cold boots × 60 iterations) was run separately: `docs/obsidian/soak-long.log`, `SOAK OK`.
- Caveats: QEMU only; the direct map is built for the largest RAM range seen (up to 256 GiB); bigmem scenarios use 2 GiB and 5 GiB guests — not tested at 64+ GiB or with real firmware memory maps.

## Audit gate result #3 — after the shell-feel drop (full `tools/test.sh`, fresh build, unfiltered log)
Run 2026-12-12 on QEMU 9.1.3. Full log: `docs/obsidian/audit-gate3-full.log`.

**Summary: 102 PASS, 0 FAIL, 0 SKIP — `ALL PASS`, exit 0.** (New since gate #2: `shellfeel*`, `filters`, `keyboard-arrows`, history-persistence in `daily`.)
- `audit`: TOTAL            4359      193          35        39 / AUDIT OK (budgets: unsafe<=196 static_mut<=38 loc<=4450)
- Honest note: the first run of this gate had 3 failures (`persist1`, `persist2`, `dirpersist1`) — not kernel bugs: the shell now persists `/home/.history`, so each persisted-file count was one higher than the test's hardcoded number. Expectations were updated (with a comment) and the full gate re-run clean. Exact-count assertions will keep needing this when shell behavior changes.

## Audit gate result #2 — after the polish + feels-real pass (full `tools/test.sh`, fresh build, unfiltered log)
Run 2026-12-12 on QEMU 9.1.3. Full log: `docs/obsidian/audit-gate2-full.log` (audit table: `docs/obsidian/audit-gate2-audit.log`).

**Summary: 96 PASS, 0 FAIL, 0 SKIP — `ALL PASS`, exit 0.**

Scenarios: boot; kernel; fs; sched; isolation; multi; usersh; redirect; pipes; kill; ctrlc2; ctrlc3; ctrlc3-frames; ctrlc3-dead; mm; kguard; userproofs; ud2; panic; timer; keyboard; vga; blk; persist1; persist2; corrupt; nodisk; dirs; dirpersist1; dirpersist2; dfheap; dfframe; fork; signals; forkleak; forkleak-frames; time+entropy; nx_stack; nx_heap; nx_data; nx_ok; audit; net; tcp; dns; dns-real; capfd; nonet; httpd; httpd-from-host; gen:two generations listed; gen:boot menu lists both generations; gen:default boots generation 2; gen:generation 2 has its package set; gen:motd comes from the config; gen:rollback boots generation 1; gen:generation 1 lacks packages it never declared; gen:list marks the current generation; gen:verify: hashes match manifests; gen:generation files are read-only; gen:generation directories are read-only; gen:verify detects a tampered generation; gen:unknown package is rejected, no partial generation; gen:failed build left no generation behind; sec:compat profile selected from /etc/security; sec:compat: network available to programs by default; sec:caps cannot grow; sec:strict profile: default caps are fs,spawn,signal; sec:strict: network denied and audited; sec:denied syscall surfaces as an error to the program; sec:strict: ordinary file writes still work; sec:strict: persisting to disk needs the sync capability; sec:explicit grant; sec:capsh none: child lost the fs capability; sec:capsh none: touch failed; sec:captest: strict set is 14; sec:caps are enforced on already-open fds; sec:strict: the kernel log needs the log capability; sec:status works without extra rights and shows generation + profile; sec:explicit grant; sec:no signal capability: cannot kill another process; observe; daily:boots straight into the login shell; daily:generation 2 is the default; daily:motd from the configuration is shown at login; daily:init.caps granted net: ping works in strict; daily:status shows generation + strict profile; daily:strict: direct disk sync is not granted; daily:poweroff flushes /home to disk and exits; daily:rollback boots generation 1; daily:/home survived the generation switch and a cold boot; daily:roll forward: generation 2 sees data written under generation 1; daily:init respawns the shell when it exits; soak boot 1/2; soak boot 2/2; nomem.

- `audit`: TOTAL            4348      193          35        39 / AUDIT OK (budgets: unsafe<=196 static_mut<=38 loc<=4450)
- soak: PASS soak boot 2/2 (32 s): stress: 20 iterations ok; frames free first=63990 last=63990; heap used first=113456 last=113456 (growth/iter 0 B)
- Test-quality fixes made while getting here (the suite was weaker than it looked): (1) `ctrlc3` asserted `"frames allocated=1"` by *substring*, which also matched `frames allocated=17`, so it proved nothing — replaced by an exact before/after comparison plus a "no killed program still alive" check; (2) the `mem` "frames left" figure ignored recycled frames on the free list and under-reported — fixed (`frames_free()`), so before/after leak comparisons are now meaningful; (3) `ps`-based checks that assumed dead slots stay listed were replaced, because process slots are now reused; (4) the `ONLY=` filter no longer runs host-side checks for scenarios it skipped.
- Caveats: QEMU only; network checks depend on host loopback servers and (for `dns-real`) host DNS; the soak is short (2 cold boots × 20 iterations inside the suite; run `tools/soak.sh 6 40` for a longer one).

## Audit gate result #1 (before the polish pass; kept for history)
Run 2026-12-12 on QEMU 9.1.3 (host: user-mode net, virtio-blk disk images created per test). Full unfiltered log: `docs/obsidian/audit-gate-full.log` (audit table: `docs/obsidian/audit-gate-audit.log`).

**Summary: 77 PASS, 0 FAIL, 0 SKIP — `ALL PASS`, exit 0.**

Scenarios: boot; kernel; fs; sched; isolation; multi; usersh; redirect; pipes; kill; ctrlc2; ctrlc3; mm; kguard; userproofs; ud2; panic; timer; keyboard; vga; blk; persist1; persist2; corrupt; nodisk; dirs; dirpersist1; dirpersist2; dfheap; dfframe; fork; signals; forkleak; forkleak-frames; time+entropy; nx_stack; nx_heap; nx_data; nx_ok; audit; net; tcp; dns; dns-real; capfd; nonet; httpd; httpd-from-host; gen:two generations listed; gen:boot menu lists both generations; gen:default boots generation 2; gen:generation 2 has its package set; gen:motd comes from the config; gen:rollback boots generation 1; gen:generation 1 lacks packages it never declared; gen:list marks the current generation; gen:verify: hashes match manifests; gen:generation files are read-only; gen:generation directories are read-only; gen:verify detects a tampered generation; gen:unknown package is rejected, no partial generation; gen:failed build left no generation behind; sec:compat profile selected from /etc/security; sec:compat: network available to programs by default; sec:caps cannot grow; sec:strict profile: default caps are fs,spawn,signal; sec:strict: network denied and audited; sec:denied syscall surfaces as an error to the program; sec:strict: ordinary file writes still work; sec:strict: persisting to disk needs the sync capability; sec:explicit grant; sec:capsh none: child lost the fs capability; sec:capsh none: touch failed; sec:captest: strict set is 14; sec:caps are enforced on already-open fds; sec:no signal capability: cannot kill another process; nomem.

- `audit`: TOTAL            4162      197          53        37 / user-space (programs + runtime): 1246 lines (outside the trusted kernel) / AUDIT OK (budgets: unsafe<=200 static_mut<=53 loc<=4400)
- timer: PASS timer (301 ticks in ~3 s)
- real DNS: PASS dns-real (guest: example.com -> 104.20.23.154, among host answers: 104.20.23.154 172.66.147.243)
- Caveats on this evidence: QEMU only (no real hardware); network tests depend on the host's loopback servers and (for `dns-real`) host DNS; timing-based checks (`timer`, sleeps) tolerate ±10%.
- Tests the gate surfaced and fixed: `kill` (pids shifted by the new `net` thread), `forkleak` (absolute frame count → relative), capability enforcement on open fds, `audit` budgets (re-baselined with written reasons in `docs/UNSAFE-BUDGET.txt`).

## Polish + feels-real pass (QEMU only) — see docs/FEELS-REAL.md
| claim | status | proof |
|---|---|---|
| virtio-blk probes through the shared PCI table (dual scan ended) | ✅ | `blk`, `persist*`; `virtio.rs` no longer scans the bus (still bus 0 only, no MSI/hot-plug) |
| static-mut headroom | ✅ | 53 → 35 `static mut` (scalars → atomics, input queues → safe `ByteRing`); budget ratcheted in `docs/UNSAFE-BUDGET.txt` |
| boot into the login shell (`init`), respawn on exit | ✅ | `daily`: `[INIT] starting /bin/sh`, `exit` → `... again` |
| background sync + flushing `poweroff`/`reboot` | ✅ | `daily`, `soak` (`[POWER] synced`), `persist*` |
| generation switch keeps `/home` (separate disk image) | ✅ | `daily` (gen2 → gen1 → gen2) |
| `status`, `dmesg` (capability-gated), `[READY]` banner | ✅ | `observe`, `sec` (strict denies `dmesg`, `-c log` grants it) |
| process-slot reuse (heap growth 3.1 KB/iter → 0) | ✅ | `soak` (`stress`: frames and heap flat over 80 iterations) |
| shell feel (editing, history, completion, quoting, variables, globs, `;`/`&&`/`||`, scripts, filters) | ✅ | `shellfeel`, `shellfeel-history`, `shellfeel-kill`, `filters`, `keyboard-arrows`; details and limits in `docs/FEELS-REAL.md` |
| Not claimed | ❌ | on-disk boot, journaling, multi-user, crash-safety beyond the 5 s sync window, job control, shell functions/loops |

## Firm ground: (A) harden/soak and (C) deepen — progress
| claim | status | proof |
|---|---|---|
| long soak (8 cold boots × 60 iterations of spawn/fork+exec/pipe/file/ping + fstest/syserr/forktest/HTTP) | ✅ | `docs/obsidian/soak-long.log`: every boot passed; frames and heap flat (0 B/iter); boot counter on disk 1..8 |
| RAM above 1 GiB is usable (direct map, multi-range top-down frame pool) | ✅ (QEMU) | `bigmem2048`, `bigmem5120` (+`-reboot`, `-above-1GiB`, `-above-4GiB`): frames at 0x7ffc7000 and 0x17ffea000; page tables, user pages, virtio DMA rings/buffers all there; fork/exec/stress/ping/poweroff/persist work |
| every frame access goes through one seam (`p2v`/`pptr`) | ✅ | `physmem.rs`; paging, user, virtio, net and shell code converted; no code assumes identity-mapped frames |
| kernel W^X (text r-x, rodata r--, rest rw- never executable) + CR0.WP | ✅ | `wx`: write to text and rodata → `#PF err=0x3`; execute from heap and from a kernel stack → `#PF err=0x11`; only the offending thread dies |
| huge-page split keeps NX | ✅ (bug found) | the old split dropped NX, which would have re-opened execute on heap/direct-map pages after a guard-page split |
| True higher-half kernel link; user address spaces without low kernel memory | ✅ | `highhalf`: kernel code/stack at `0xffffffff80…`, heap in the direct map; a kernel read through the old identity address `0x100000` faults not-present (`err=0`); user reads of low / kernel-image / direct-map memory fault with `err=4` / `5` / `5` — nothing of the kernel is readable from ring 3. A linker bug found on the way: an orphan `.got` landed at a low address and wrapped around on a `call *slot(%rip)` once the identity map was gone — now placed in the high half |
| Open deepen items (being closed) | 🔧 | no KASLR; direct map capped at 256 GiB; the low 1 MiB is mapped through the direct map RW/NX; the kernel image still sits at a fixed physical address (1 MiB) |

## Firm ground: crash consistency, limits, ABI — done and green
| claim | status | proof |
|---|---|---|
| snapshot store is atomic: A/B payload slots + sequence-numbered commit record written last | ✅ | `crash1/2/3`, `crash-atomic`: a power cut before the commit left the previous snapshot (`v1`) intact; a cut after it kept the new one (`v3`); `corrupt` (both slots damaged → clean error, no crash). Assumes a 512-byte sector write is atomic |
| crash window ≈ 0.25 s (+ one sync), no longer 5 s | ✅ | `crashauto1/2`: file written, QEMU killed with no sync/poweroff → present after reboot |
| OOM / limits: 64 live processes, 64 fds each, 256 pipes, 128 TCP and 64 UDP sockets, heap sized from RAM (1/64, 4–256 MiB) | ✅ | `oom*`: fork bomb stops at 62 children with clean refusals and recovers; memory hog on a 256 MiB guest gets 15 of 24 requests granted and 9 refused; all frames returned; kernel never panics |
| O(1) frame double-free / never-allocated detection (allocation bitmap) | ✅ | `dfframe`, `oom` (100k frames freed instantly) |
| user memory accounting needs no heap (derived from page tables) | ✅ | `oom`, `fork`, `forkleak`, `userproofs` |
| ABI documented and checked against the kernel | ✅ | `docs/ABI.md` (48 syscalls: cap, status stable/legacy/debug); `abi` check fails on any drift |
| Not claimed | ❌ | errno-style error codes (ABI v2); sector-write atomicity on real hardware |

## Firm ground: observability, entry path, init — done and green
| claim | status | proof |
|---|---|---|
| flight recorder: last 128 structured events (spawn, exit, fault, cap-deny, signal, sync, net-up, power), lock-free, dumped on panic | ✅ | `events`, `panic` (`-- last N events`), `sec` (a denied syscall appears as `cap-deny`) |
| persistent kernel log `/state/klog` (last 32 KiB, boot markers, flushed every ~5 s and at poweroff) | ✅ | `klog1/2` (clean poweroff), `klogcrash1/2` (killed with no poweroff). Limit: an abrupt kill can lose up to ~5 s of log tail |
| fast `SYSCALL` entry (EFER.SCE, STAR/LSTAR/SFMASK); the user library uses it for everything; `int 0x80` still works | ✅ | `syscall` (both paths agree, 2000 mixed round trips under preemption, bogus user rsp is harmless) and the whole suite now runs through it. Exit is always `iretq` by design (fork/exec/sigreturn rewrite the frame); `sysretq` is not used |
| user-space init (`/bin/init`) supervises the login shell: respawn, report status, give up on a crash loop and hand over to the kernel shell | ✅ | `daily` (`[init] starting sh`, respawn after `exit`), `initloop` |
| Not claimed | ❌ | `sysretq` fast exit; per-CPU `swapgs` stack switch (single-CPU global today — see SMP inventory); init reaping re-parented orphans (the kernel has no re-parenting yet) |

## Firm ground: multi-FS mounts — done and green (QEMU)
| claim | status | proof |
|---|---|---|
| block layer drives up to 4 virtio disks (disk 0 = system/persistence, others = data) | ✅ | `fat:*` boots two disks; `[BLK] virtio-blk 1 (data disk)` |
| read-only FAT12 / FAT16 / FAT32 driver (VFAT long names incl. spaces, case-insensitive paths, nested dirs, multi-cluster files) | ✅ | `fat:FAT12/16/32 …` — images built by `mkfs.fat` + `mtools` (independent of this code); a 300,000-byte file's FNV checksum matches the host's on all three |
| mount table in the VFS (`/mnt/data` appears under `/mnt`; `ls`, `cat`, `cp`, `cksum` work through the normal syscalls and fds) | ✅ | `fat:*`, `mounts` command |
| mounted volumes are read-only | ✅ | `fat:… the mount is read-only (create refused)` |
| hostile/corrupt volumes cannot hang or crash the kernel | ✅ | `fat:cyclic FAT chain` (loop guard), `fat:non-FAT second disk` |
| Not claimed | ❌ | writable second filesystems, a runtime `mount`/`umount` syscall, partition tables (whole-disk volumes only), non-ASCII long names, ext2 |

## Open deepen items (being closed — tracked in docs/FIRM-GROUND.md; nothing here is parked)
Firm and green: everything above in this document. The list below is foundation work I am actively closing, in this order; none of it is claimed done.
1. ~~Crash-consistent persistence~~ — **done, see the table above.**
2. **SMP-safe kernel state** (M4/M5): today correctness relies on one CPU + IRQ-disable. Staging: inventory every global (`docs/SMP-INVENTORY.md`), then locks / per-CPU data, then an `-smp 2` soak. *Status: inventory written; locking not started.*
3. ~~True higher-half kernel link + user address-space cleanup~~ — **done (`highhalf`)**; left under M3: KASLR, raising the 256 GiB direct-map cap.
4. ~~Mounts / multi-FS VFS~~ — **done: read-only and read-write FAT with a runtime mount (see above)**; remaining under M7: crash safety for the writable volume, long-name creation, seek, file permissions.
5. ~~`syscall` entry and a real init~~ — **done (see above)**; remaining under M6: orphan re-parenting, process groups / job control.
6. ~~OOM / limit honesty~~ — **done, see the table above.**
7. **Double-free of a *re-allocated* block** is undetected (M3) — needs an allocation map.
8. ~~Persistent log + flight-recorder-lite, ABI hygiene~~ — **done (see above)**.
9. `xtask` unverified (M0).

## Bugs found by this review (all fixed)
- Lone sleeping thread never woke (wake pass skipped when only one task).
- Exit from a syscall with nothing else runnable spun with IF=0 (deadlock) — also in the exception-kill path (flaky hang, found by `userproofs`).
- `hlt` marked `nomem` let the compiler hoist IRQ-updated statics (keyboard hang).
