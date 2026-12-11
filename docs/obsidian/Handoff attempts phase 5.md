# Phase 5 handoff attempts — minimal GDT under GRUB (hard cap: **5**)

Phase 4 closed at **4/5** (3 PASS, 1 FAIL): banner, panic! FAIL, PANIC-string→then HALT cleanup in P5A1, VGA helper. Boot path remains GRUB + Multiboot1.

Goal: load a flat GDT, reload segments, print `[GDT]` on COM1 without breaking serial boot.

| # | Hypothesis | Result | Log | Notes |
|---|------------|--------|-----|-------|
| 1 | Minimal flat GDT + lgdt + segment reload; print `[GDT]`; rename happy-path PANIC→HALT | **✗ FAIL** | phase5-attempt1-{build,qemu}.log | GDT load causes triple-fault/reset loop. Kernel repeats [BOOT]/version/HALT without reaching [GDT]. Likely higher-half virtual GDTR.base; only ds/es/ss reloaded. |
| 2 | Physical/LMA GDTR.base (+ CS reload if needed); print `[GDT]` | **✗ FAIL** | phase5-attempt2-{build,qemu}.log | Same reset loop as Attempt 1. GDTR.base = phys (virt - 0xffffffff80000000); retfq CS reload. Issue persists. GRUB long-mode context may not tolerate arbitrary GDT reloads; lgdt/segment changes may require paging/IDT setup or different approach. |
| 3 | `lgdt` only (virtual GDTR.base); **no** segment reloads; print `[GDT]` | **✓ PASS** | phase5-attempt3-{build,qemu}.log | Serial: [BOOT], RUST OS v0.1.0, HALT, [GDT], no reset loop. lgdt with virtual base is fine; the reset in A1/A2 came from the segment reloads (ds/es/ss, CS retfq). Note: QEMU run outside nix shell (nix-shell qemu hit glibc mismatch; see phase5-attempt3-qemu-nixshell-glibc-fail.log), same args, same ISO. |
| 4 | After working `lgdt`, reload **only** ds/es/ss (`0x10`); **no** CS/`retfq` | IN PROGRESS | | |
| 5 | | | | |

**Attempts used:** 3 (Attempt 4 starting)  
**Remaining:** 2  

Rails: one hypothesis per attempt; build in `/home/John/rust-os-build`; vault commit only; Grok pushes; protect `docs/obsidian/`; full logs (no head/tail).
