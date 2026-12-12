# SMP inventory — what is only correct on one CPU today, and how it gets closed

Design target: modern machines (many cores, lots of RAM). The kernel currently runs on the boot CPU only (no AP startup), and its
shared state is protected by **IRQ-disable critical sections** (`irq_save`/`irq_restore`) — correct on one CPU, *not* on two.
This file is the staging plan. Nothing here is claimed SMP-safe until the `-smp 2` soak (last row of the plan) passes.

## Plan (stages, each ends with a green suite)
1. **Inventory** (this file) — every mutable global, its owner, and the remedy.
2. **Lock primitive**: a ticket/spin lock with IRQ-disable (`SpinLock<T>`), owner-comment + debug assert on re-entry; replace `static mut` + `unsafe` accessors with `SpinLock<T>` globals one subsystem at a time (this also *removes* `static mut`/`unsafe` from the audit budget).
3. **Per-CPU data**: `CURRENT` task, TSS/IST stacks, GDT/TSS per CPU, per-CPU run queue + idle thread; LAPIC timer instead of the PIT for preemption.
4. **AP bring-up** (INIT/SIPI via ACPI MADT or the Multiboot-provided CPU info), IPI for TLB shootdown (`invlpg` on other CPUs after unmap/permission change), scheduler load balance.
5. **`-smp 2` / `-smp 4` soak** in QEMU with the existing `soak.sh` + a lock-ordering stress (fork/pipe/net/persist at once). Only then is "SMP-safe" claimed.

## Inventory (35 `static mut` + 1 function-local; verified by `grep` — re-run `tools/audit.sh` for the current count)
| global | file | shared by | breaks under 2 CPUs because | remedy |
|---|---|---|---|---|
| `TASKS`, `CURRENT` | sched.rs | every syscall, IRQ, scheduler | task table mutated/read without a lock; `CURRENT` is per-CPU by nature | `SpinLock<TaskTable>` + per-CPU `current` |
| `NAMES` (intern table) | sched.rs | spawn/exec | non-atomic Vec push | `SpinLock` (or lock-free append-only) |
| `TMPFS`, `DIRS`, `PIPES` | vfs.rs | all fs syscalls, syncd | `BTreeMap`/`Vec` mutation under IRQ-off only | one `SpinLock<Fs>`; pipes get their own lock per pipe |
| `NET`, `UDP`, `TCPS` | net.rs, tcp.rs | net thread + syscalls | state machines mutated from two contexts | `SpinLock<NetStack>` (net thread owns RX; syscalls enqueue) |
| `NIC`, `BLK` | netdev.rs, virtio.rs | net thread / any block I/O | ring indices and descriptor use | per-device lock (blk already has a busy flag → real mutex) |
| `HEAP`, `HEAP_USED`, `HEAP_LO/HI` | mm.rs | every allocation | free-list mutation (`GlobalAlloc` is IRQ-off only) | `SpinLock` around the heap (or per-CPU caches later) |
| `POOL`, `NPOOL`, `FREE_FRAMES`, `FRAMES_ALLOCATED`, `BOOT_NEXT/END`, `REGIONS`, `NREGIONS`, `TOTAL_RAM`, `RESERVE_END` | mm.rs | every page-table op, fork, exec | frame pool + free list; the last five are init-only (read-only after boot → plain `OnceCell`) | `SpinLock` on pool/free list; init-only ones become immutable after boot |
| `LOAD_PAGES` | user.rs | ELF loader | shared scratch across concurrent execs | make it a local of `load_elf` |
| `PCI_DEVS`, `INITRD` | pci.rs, fs.rs | boot-time only | written once at boot, then read-only | `OnceCell` (no lock needed after init) |
| `IDT`, `GDT`, `TSS`, `DF_STACK` | idt.rs, gdt.rs | CPU descriptor tables | one TSS/IST stack/GDT per CPU needed; IDT shared read-only | per-CPU GDT/TSS/IST stack; IDT stays global & immutable after boot |
| `POOL` (entropy) | time.rs | `getrandom`, ASLR later | state mutated concurrently | `SpinLock` or per-CPU generators seeded from the pool |
| time/log/input rings (`KLOG`, `SERIAL_IN`, `KBD_IN`, `ByteRing`) | util.rs | IRQ producer / thread consumer | already atomics, single-producer/single-consumer — fine for 2 CPUs if producer and consumer are fixed; multi-producer log needs a ticket | keep; make `KLOG` multi-producer-safe (it already uses `fetch_add`) |
| scalars (`TICKS`, `PREEMPT`, `RESCHED`, `STRICT`, …) | irq.rs, caps.rs, … | many | already atomics | keep; audit orderings when per-CPU timers arrive |

## Other single-CPU assumptions (not globals)
- **IRQ-disable as the only mutual exclusion** in `irq_save()` sections everywhere (vfs, net, sched, mm): becomes `SpinLock` acquisition.
- **`schedule()` / context switch** assumes one runqueue and one current task; `switch_to` + CR3 + TSS.rsp0 handling become per-CPU.
- **TLB maintenance** uses local `invlpg`/CR3 reload only; needs shootdown IPIs.
- **Syscall wrapper** sets `in_kernel`/`killed` on the task without a lock.
- **PIC/PIT** are single-CPU interrupt sources; SMP needs LAPIC/IOAPIC.
- **Kill/signal delivery** reads another task's state directly; needs the task lock and an IPI to interrupt a remote CPU.
