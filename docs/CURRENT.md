# Current direction (read this first)

**Updated:** 2026-12-13  
**Home (single directory):** `/home/John/github-projects/rustos/rust-os-build` — edit, build, and QEMU here. No separate vault/build trees.

**HEAD (typical):** `main` / `d97b203` (check `git log -1`)  
**John’s call:** **full steam ahead** — firm-ground QEMU OS **plus** Deck/GUI weeks, not “GUI forbidden until later.”

## Active tracks
1. **Stages & weeks (GUI / desktop campaign)** — see [`STAGES-AND-WEEKS.md`](STAGES-AND-WEEKS.md). Weeks 1–16 largely landed (SMP display stack → Deck → core apps → polish). Continue the 40-week layout.
2. **Firm-ground leftovers** — SMP soak (`-smp 2` full suite), FAT crash-safety, KASLR / map caps, etc. Tracked in [`FIRM-GROUND.md`](FIRM-GROUND.md) and [`VALIDATION.md`](VALIDATION.md). Do not abandon; run in parallel when they block “real” multi-core / big-RAM use.
3. **Product vision** — [`desktop_environment.md`](desktop_environment.md) (Deck), [`IMPROVEMENTS-OVER-LINUX.md`](IMPROVEMENTS-OVER-LINUX.md), [`USB-PROBE.md`](USB-PROBE.md) (metal later).

## Proof
- Best evidence log: [`VALIDATION.md`](VALIDATION.md) + `docs/obsidian/audit-gate*.log`
- Last recorded full-suite note around gate #9 had a `sec:nogrow` FAIL (fixed standalone); **re-run a full green gate** after GUI weeks before claiming 100% suite.
- Audit budgets: [`UNSAFE-BUDGET.txt`](UNSAFE-BUDGET.txt) (GUI-era baseline).

## Process
- Claude: free rein under full steam; still **no commit/push without John’s explicit OK** unless John says otherwise for a stretch.
- Grok: review / brief; push when John authorizes.
- Prefer updating docs over deleting them. Older STATUS / phase-handoff notes are **historical** — see banners there.

## Doc map
| Need | File |
|------|------|
| What we’re doing now | **this file** |
| Week/stage schedule | `STAGES-AND-WEEKS.md`, `WEEK15-SUMMARY.md` |
| Deck vision | `desktop_environment.md` |
| Milestone ladder M0–M19 | `milestones.md` |
| What is proven | `VALIDATION.md` |
| Phased roadmap | `ROADMAP.md` |
| Caps / layout / gens / ABI | `SECURITY-PROFILES.md`, `LAYOUT.md`, `GENERATIONS.md`, `ABI.md` |
