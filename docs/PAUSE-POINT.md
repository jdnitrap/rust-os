# Pause point — 2026-12-12 (pick up here)

## Firm and green (QEMU)
- True higher-half kernel (`highhalf`), identity map removed, no low kernel memory in user address spaces — gate #8, 152 PASS.
- Read-write FAT12/16/32 + runtime `mount`/`umount` + `mount` capability — `fatrw` (38 checks, verified by host `fsck.fat` + mtools).
- Orphan re-parenting + `getppid` (`orphan`), idle IRQ discipline (`idleirq`), ABI usermem lint (`abi`), reproducible generations (`gen:reproducible`).
- SMP stage 2: ticket `SpinLock`, INIT/SIPI AP bring-up, cross-CPU lock stress under `-smp 2` / `-smp 4` (`smp2`, `smp4`): the locked counter is exact, an unlocked one loses updates (the CPUs really overlap).
- Gate #9: 192 PASS + 1 FAIL (`sec:nogrow`, a stale test assumption after adding the `mount` capability; fixed, passes standalone).

## Not yet proven
- **Full suite with `-smp 2`** (`RUSTOS_SMP=2 tools/test.sh`, log `/tmp/gate13-smp2-full.log`) was still running when this was written: 125 PASS, 0 FAIL at that point. Re-run it to completion before claiming more than "APs start and the lock works".
- A single clean full `tools/test.sh` after the `captest` fix (gate #9's one FAIL is fixed but not re-run as a whole).

## Open deepen items (in suggested order)
1. Run user tasks on APs: per-CPU current task / TSS / syscall stack (`swapgs`), LAPIC timer, TLB shootdown IPI, then convert `irq_save` sections to `SpinLock` (`docs/SMP-INVENTORY.md`); finish with an `-smp 2` soak. Nothing is claimed SMP-safe yet.
2. Writable FAT: files still open at power-off are lost (flush on poweroff/sync not done); no journal / crash safety; no long-name creation.
3. `sysretq` fast exit; KASLR; direct map capped at 256 GiB.
4. `xtask` verification (M0); errno-style ABI v2; heap double-free of a re-allocated block.

## Out of scope (unchanged)
GUI/Deck, package expansion, metal/USB-probe work, Wi-Fi, bash-scale shell features.

## Commits
`2aa1c76` holds everything above; not pushed.
