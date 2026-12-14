# Pause / pick-up point — 2026-12-13

**Direction:** **full steam ahead** (John). GUI/Deck weeks are **in scope**. See [`CURRENT.md`](CURRENT.md) and [`STAGES-AND-WEEKS.md`](STAGES-AND-WEEKS.md).

## Firm and green (QEMU foundation)
- True higher-half kernel, big RAM, W^X — gates through #8 area.
- Read-write FAT + runtime mount/umount; orphan re-parenting; ABI lint; idle IRQ checks.
- SMP: SpinLock, AP bring-up, per-CPU CURRENT, LAPIC work (stages 2–3 in tree). Claim **SMP-safe** only after a completed `-smp 2` full suite + soak.
- Gate #9: had `sec:nogrow` FAIL (stale captest after `mount` cap); fixed standalone — **re-run full suite** after GUI weeks.

## Full-steam GUI (authorized)
- Weeks **1–16** on `main` (VirtIO-GPU → Deck → core apps → polish/file I/O). Layout: `STAGES-AND-WEEKS.md`. Snapshot: `WEEK15-SUMMARY.md`.
- Deck product vision: `desktop_environment.md` (kept).
- Next weeks: continue **17–40** per that layout; keep proving with QEMU + suite when behavior changes.

## Still open (do not drop)
1. Complete **`-smp 2` full `tools/test.sh`** + soak; then more of `SMP-INVENTORY.md`.
2. Writable FAT: flush open files on poweroff/sync; crash safety; long-name creation.
3. KASLR; direct-map size; `sysretq` optional polish.
4. Audit budgets matched to GUI-era kernel (`UNSAFE-BUDGET.txt`).
5. VALIDATION section for GPU/Deck/apps + a post-GUI green gate log.

## Out of scope until John opens
Metal install / USB-probe *implementation* (doc only: `USB-PROBE.md`), Wi-Fi, primary-laptop wipe risk, bash-scale shell feature explosion.

## Commits
Foundation checkpoint examples: `ad3211f`, `2aa1c76`. GUI weeks continue on `main` through current HEAD — use `git log -1`.
