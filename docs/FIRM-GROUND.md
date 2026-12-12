# Firm the ground (before GUI / packages / metal)

**Status:** active direction after the shell-feel gate (John). **Progress log:** A: long soak (8 cold boots × 60 iterations) clean; C1: direct map + big RAM + kernel W^X done — see `VALIDATION.md`.  
**Free rein:** **(A) harden/soak** + **(C) kernel deepen** — see `/tmp/rustos-next-A-and-C.md` and `/tmp/rustos-firm-tight.md`.  
**Out until the ground is firm:** Deck/GUI (M17), package universe (M15), metal/USB-probe *implementation* (docs only: `USB-PROBE.md`, `desktop_environment.md`), VirtIO-GPU stub, Wi‑Fi, bash-scale shell growth.

Goal: QEMU foundation is **boringly reliable** and deepen holes are **closed**, not left dangling — before mid/top-level product work.

## Bar (John, tightened)

- **No dangling open deepen items.** Work the checklist down. Do not park “still soft forever.”
- Language: prefer **“open deepen items”** for unfinished foundation work being closed. Reserve **“soft”** for suite-fail / data-loss / VALIDATION-lie risks only. Lead status with what is **firm/green**.
- **Modern machines:** multi-core + lots of RAM. Design and tests must aim there. Keep large-RAM QEMU proofs (2 GiB / 5 GiB class and beyond). Treat single-CPU-only correctness as an open deepen item to **stage toward SMP** (`-smp 2` soak when ready; inventory globals that break under two CPUs). John will eventually use **bigger QEMU** (more RAM, more CPUs) — don’t build a 256 MiB / 1-CPU-only OS by accident.
- GUI / packages / metal stay out until this ground is tight.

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

## Explicitly not ground (parked)

- Packages universe / curated app set expansion  
- Deck desktop / VirtIO-GPU / framebuffer UI  
- USB-PROBE tooling and spare-PC smoke (doc only until John opens M8)  
- AHCI/NVMe install path  
- Wi‑Fi, rich networking beyond current QEMU stack  
- Job control / bash-complete shell  

---

## Related docs

- `FEELS-REAL.md` — QEMU daily-driver bar  
- `milestones.md` — deepen backlog + M0–M7 leftovers  
- `KERNEL-QUALITY.md` / `UNSAFE-BUDGET.txt` — safety ratchet  
- `VALIDATION.md` — evidence  
- `IMPROVEMENTS-OVER-LINUX.md` — thesis  

When a firm chunk is green, ask John before commit/push.
