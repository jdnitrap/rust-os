# Kernel quality bar — where RustOS aims to beat the Linux kernel (and where it does not yet)

Scope: the **kernel** (`kernel/src/`), not userspace. Measured by `tools/audit.sh` and enforced as budgets (`docs/UNSAFE-BUDGET.txt`).
Not a Linux clone: smaller trusted core, safer defaults, explicit invariants, proof for every claim.

> **Re-run `tools/audit.sh` for live numbers.** Full-steam GUI grew the trusted kernel (Deck/GPU in `os/`); budgets were rebaselined in `UNSAFE-BUDGET.txt` (2026-12-13). Long-term: move UI to userspace to shrink the TCB again. Table below is a **historical snapshot** from the pre-GUI firm-ground era — kept for comparison.

## Measured (historical snapshot — pre-GUI firm-ground)
| metric | value | note |
|---|---|---|
| trusted kernel size | ~3.0 k lines Rust + 37 asm blocks | one person can read it in a day (Linux: tens of millions of lines) |
| `unsafe` tokens | 169 (was 183 before `usermem`) | syscall layer `user.rs` 28 (was 44), VFS globals (`vfs.rs` 24), shell 16 (debug-only), paging 15, sched 13, mm 12 |
| `static mut` globals | 42 | single-CPU, protected by IRQ-off sections; **no locks** — the main thing that blocks SMP |
| user-space code needed to boot a shell | 883 lines | lives outside the trusted core |

## Design invariants (stated, tested where noted)
1. **A fault in ring 3 never takes the kernel down** — any exception kills only that process (`isolation`, `userproofs`, `sigtest`).
2. **Every user pointer is validated page-by-page before the kernel dereferences it** (`syserr`: 24 error paths). Gap: validation and use are
   separate steps (TOCTOU is harmless today because there is one CPU and IRQ-off during a syscall, but not once SMP/preemption-in-syscall exists).
3. **Resources are owned and reclaimed**: frames, page tables, fds, pipe ends are freed on exit/kill/exec (`forkleak`, `ctrlc3`: `frames allocated=1`).
4. **Kernel heap/frame corruption is loud**: double free and wild free panic with an address (`dfheap`, `dfframe`).
5. **Stacks have guards** (kernel threads: `kguard`; user stack: `userproofs`).
6. **System image is read-only; writable areas are fixed and small** (`docs/LAYOUT.md`, `dirs`, `fstest`).
7. **Blocking never spins with interrupts off** (found and fixed three times; covered by `kill`, `ctrlc*`, `userproofs`).

## Where we are *not yet* better than Linux (honest list)
- No capabilities yet: the syscall surface is open to every process (planned: M12, default-deny per process).
- `static mut` + IRQ-off instead of typed ownership/locks; single CPU only.
- User memory accessed through raw pointers after a range check (planned: a `UserSlice`/`copy_from_user`-style safe API; target is to cut
  `user.rs` unsafe sharply — tracked by the unsafe budget).
- No fuzzing of the syscall surface yet (IMPROVEMENTS §16): planned `syscall-fuzz` user program driving random args (must never panic/triple-fault).
- No flight recorder / structured events yet (§17).
- User pages are W^X-clean (NX on stack/heap/data/rodata); the kernel identity map (2 MiB pages, incl. heap/stacks) is still executable — to be split and NX'd.
- Dead `Task` slots are never reused (~0.25 KiB per process ever started) — needs pid reuse with real zombie/wait semantics.
- `exception_handler` and `syscall_dispatch` are long match statements; should become a table with per-syscall docs.

## Next kernel-quality work (priority order, each with a test)
1. ✅ done: NX enforced (EFER.NXE, NX bit on every non-X user page); `nxtest` jumps into stack/heap/.data → #PF `err=0x15`. Remaining: kernel's own data/heap are still on the executable identity map.
2. ✅ done: `usermem.rs` (`copy_from_user`/`copy_to_user`/`user_check`) is the only code that touches user memory; syscalls use bounce buffers, never hold user references while blocking.
3. Syscall fuzzer + flight recorder (last N syscalls/faults dumped on panic).
4. Capability-gated syscalls (strict profile) — M12.
5. Replace remaining `static mut` with owned structures behind a single `KernelState` accessed only with interrupts off (explicit owner comments).
