# Phase 5 handoff attempts — minimal GDT under GRUB (hard cap: **5**)

Phase 4 closed at **4/5** (3 PASS, 1 FAIL): banner, panic! FAIL, PANIC-string→then HALT cleanup in P5A1, VGA helper. Boot path remains GRUB + Multiboot1.

Goal: load a flat GDT, reload segments, print `[GDT]` on COM1 without breaking serial boot.

| # | Hypothesis | Result | Log | Notes |
|---|------------|--------|-----|-------|
| 1 | Minimal flat GDT + lgdt + segment reload; print `[GDT]`; rename happy-path PANIC→HALT | **✗ FAIL** | phase5-attempt1-{build,qemu}.log | GDT load causes triple-fault/reset loop. Kernel repeats [BOOT]/version/HALT without reaching [GDT]. Likely higher-half virtual GDTR.base; only ds/es/ss reloaded. |
| 2 | Physical/LMA GDTR.base (+ CS reload if needed); print `[GDT]` | **✗ FAIL** | phase5-attempt2-{build,qemu}.log | Same reset loop as Attempt 1. GDTR.base = phys (virt - 0xffffffff80000000); retfq CS reload. Issue persists. GRUB long-mode context may not tolerate arbitrary GDT reloads; lgdt/segment changes may require paging/IDT setup or different approach. |
| 3 | | | | |
| 4 | | | | |
| 5 | | | | |

**Attempts used:** 2  
**Remaining:** 3  

Rails: one hypothesis per attempt; build in `/home/John/rust-os-build`; vault commit only; Grok pushes; protect `docs/obsidian/`; full logs (no head/tail).
