# Firm the ground (foundation quality)

**Status:** foundation track **continues in parallel** with **full-steam GUI** (John, 2026-12-13). See [`CURRENT.md`](CURRENT.md) and [`STAGES-AND-WEEKS.md`](STAGES-AND-WEEKS.md).  
**Progress:** soak, direct map + big RAM + W^X, higher-half, FAT RO/RW + mounts, syscall/init, orphans, SMP inventory → SpinLock/AP/per-CPU/LAPIC — see `VALIDATION.md`.  
**GUI/Deck:** **authorized** (weeks layout). Vision: `desktop_environment.md`. Not blocked on “perfect” firm-ground, but **do not abandon** SMP soak, FAT crash-safety, or audit honesty.  
**Still out until John opens:** metal/USB-probe *implementation* (`USB-PROBE.md` only), Wi‑Fi, primary-disk wipe risk.

Goal: QEMU foundation stays **boringly reliable** under multi-core + large RAM while the weeks campaign ships Deck/apps.

## Bar (John, tightened)

- **No dangling open deepen items** on the foundation list — close or explicitly defer with a note.
- Language: prefer **“open deepen items”**; reserve **“soft”** for suite-fail / data-loss / VALIDATION-lie risks. Lead with **firm/green**.
- **Modern machines:** multi-core + lots of RAM; keep big-RAM proofs; finish **`-smp 2` full suite + soak** before claiming SMP-safe. Bigger QEMU later.
- Full-steam GUI does **not** cancel this file — it runs **alongside** `STAGES-AND-WEEKS.md`.

---

## Spine (already chosen)

| Track | Focus |
|-------|--------|
| **(A) Harden / soak** | Longer soak, chase flakes, budget ratchet, fix real bugs soak finds, honest VALIDATION/FEELS-REAL soft limits |
| **(C) Deepen** | Prefer higher-half / 1 GiB ceiling first; then mounts / multi-FS; then `sysret` + real init polish |

Practical order: **soak/flakes → higher-half staged → mounts/crash-window → init/`sysret` → audit/cap/ABI hygiene → light persistent log.**

---

## Full groundwork menu (informational checklist)

### Kernel / memory (highest leverage)

1. **Higher-half / drop 1 GiB identity-map ceiling** — biggest soft floor; stage carefully with suite + soak after each stage.
2. **User/kernel execute separation** — NX exists; identity-map still blurs the line.
3. **`syscall` entry + real init** — ✅ done: SYSCALL via MSRs (iretq exit by design), user-space `/bin/init` supervisor; generation boots go straight to the login shell. (orphan re-parenting ✅ `orphan`; `sysretq` fast exit remains open under M6.)
4. **Page-fault / OOM honesty** — ✅ done (`oom*`): bounded processes/fds/sockets, heap sized from RAM, clean refusals, full recovery, no kernel panic; found and fixed a heap-exhaustion design flaw and an O(n²) free path.

### Storage / VFS

5. **Mounts / multi-FS** — ✅ done: multi-disk block layer + read-only FAT12/16/32 mounted at `/mnt/data` (`fat:*`). Writable FAT + runtime `mount`/`umount` ✅ (`fatrw:*`, verified by host `fsck.fat`). Open: crash safety of the writable volume, long-name creation.
6. **Crash window** — shrink or document the ~5 s sync loss; sync-on-critical-path for important files if needed.
7. **Block layer completeness** — one stable block API (PCI + virtio done directionally); keep virtio-only until metal, API-stable.

### Concurrency / reliability

8. **Long soak + stress matrix** — multi-hour or high-iter; net + fork + persist together.
9. **Idle / IRQ discipline** — no mystery wakeups; bound net poll cost.
10. **Flake budget** — any FAIL = root-cause or fix the bad test assumption (e.g. `.history` file counts).

### Safety / audit (thesis ground)

11. **Unsafe / `static mut` headroom** — stay under ceiling with room to breathe; ratchet down when possible.
12. **usermem / `copy_*` coverage** — every new syscall uses the seam.
13. **Cap holes pass** — write-after-drop done; sweep other TOCTOUs; keep strict practical.
14. **Syscall surface freeze lite** — ✅ `docs/ABI.md` + `abi` drift check.

### Observability (ground, not GUI)

15. **Persistent or ring-buffer logs** that survive one reboot — ✅ `/state/klog` (`klog*`).
16. **Flight-recorder lite** — ✅ last 128 events, dumped on panic (`events`).

### Process / proof

17. **VALIDATION = suite always** — no milestone ✅ without a log on disk.
18. **Reproducible ISO/gen build** — same config → same hashes locally (firms generations).

---

## Explicitly deferred (until John opens)

- USB-PROBE tooling and spare-PC smoke (doc only: `USB-PROBE.md`)  
- AHCI/NVMe install path / metal wipe  
- Wi‑Fi  
- Job control / bash-scale shell explosion  

## Active non-foundation (full steam — not parked)

- Deck / VirtIO-GPU / windowing / core apps — **`STAGES-AND-WEEKS.md`**  
- Deck product identity — **`desktop_environment.md`**  

---

## Related docs

- `CURRENT.md` — what to read first  
- `STAGES-AND-WEEKS.md` / `WEEK15-SUMMARY.md` — week campaign  
- `FEELS-REAL.md` — QEMU text-OS bar  
- `milestones.md` — M0–M19 ladder  
- `KERNEL-QUALITY.md` / `UNSAFE-BUDGET.txt` — safety ratchet  
- `VALIDATION.md` — evidence  
- `IMPROVEMENTS-OVER-LINUX.md` — thesis  

When a chunk is green, ask John before commit/push (unless he waived that for a stretch).
