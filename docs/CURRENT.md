# Current direction (read this first)

**Updated:** 2026-12-13  
**Home (single directory):** `/home/John/github-projects/rustos/rust-os-build` — edit, build, and QEMU here. No separate vault/build trees.

**HEAD:** check `git log -1` on `main` (workspace consolidate `ba28152` and later).  
**John’s call:** **full steam ahead** — firm-ground QEMU OS **plus** Deck/GUI weeks.

## Product north star
**Better than Linux on purpose — not a Linux clone.** Small Rust kernel; least privilege (strict/compat + caps); flat layout; NixOS-like generations with a **Nix-free guest**; Deck chrome that shows **generation / profile / caps**; **Flatpak capability** for sandboxed apps without becoming a Linux Flatpak host (see `IMPROVEMENTS-OVER-LINUX.md` §24, `desktop_environment.md`, `DECK-PLAN.md`).

## Active tracks
1. **Stages & weeks (GUI / Deck)** — [`STAGES-AND-WEEKS.md`](STAGES-AND-WEEKS.md), [`DECK-PLAN.md`](DECK-PLAN.md). Weeks **1–16 landed**; **Week 17+** (Network Monitor, Logs Viewer, and Deck chrome honesty).
2. **Firm-ground leftovers** — `-smp 2` full suite + soak, FAT crash-safety, KASLR / map caps. [`FIRM-GROUND.md`](FIRM-GROUND.md), [`VALIDATION.md`](VALIDATION.md).
3. **Metal later** — [`USB-PROBE.md`](USB-PROBE.md) only when John opens it.

## Proof
- [`VALIDATION.md`](VALIDATION.md) + `docs/obsidian/audit-gate*.log`
- Re-run a **full green** `tools/test.sh` after GUI weeks before claiming suite-complete (gate #9 had a fixed `sec:nogrow` stale fail).
- Audit budgets: [`UNSAFE-BUDGET.txt`](UNSAFE-BUDGET.txt)

## Process
- **Only tree:** this directory (`WORKSPACE.md`).
- Claude: code under full steam; **commit/push only with John’s OK**.
- Grok: briefs, doc hygiene, push when authorized.
- Old vault/Limine handoffs: `docs/obsidian/archive/` (historical only).

## Doc map
| Need | File |
|------|------|
| What we’re doing now | **this file** |
| Pick-up / leftovers | `PAUSE-POINT.md` |
| Week/stage schedule | `STAGES-AND-WEEKS.md`, `WEEK15-SUMMARY.md`, `DECK-PLAN.md` |
| Deck vision + colors | `desktop_environment.md`, `DECK-PLAN.md` |
| Better-than-Linux thesis | `IMPROVEMENTS-OVER-LINUX.md` |
| Milestone ladder | `milestones.md` |
| Proven in QEMU | `VALIDATION.md` |
| Caps / layout / gens / ABI | `SECURITY-PROFILES.md`, `LAYOUT.md`, `GENERATIONS.md`, `ABI.md` |
| Build / rails | `WORKSPACE.md`, `docs/obsidian/Build QEMU.md` |
