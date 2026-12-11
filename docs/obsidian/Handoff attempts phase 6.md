# Phase 6 handoff attempts — GDT segment reload (hard cap: **5**)

Phase 5 closed at **5/5**: only **Attempt 3 PASS** (`lgdt` alone). Data-segment reload still fails under virtual GDTR.base.

Goal: load flat GDT with a **readable** base and reload `ds/es/ss` without reset; print `[GDT]`. Methodical — one hypothesis per attempt.

| # | Hypothesis | Result | Log | Notes |
|---|------------|--------|-----|-------|
| 1 | Physical GDTR.base + flat data `0x00CF92000000FFFF` + ds/es/ss; **no** CS | **✗ FAIL** | phase6-attempt1-{build,qemu}.log | Reset loop; never [GDT]. Physical base + flat data + ds/es/ss (no CS) still resets. Host qemu used (nix-shell glibc mismatch). |
| 2 | | | | |
| 3 | | | | |
| 4 | | | | |
| 5 | | | | |

**Attempts used:** 1  
**Remaining:** 4  

Rails: build in `/home/John/rust-os-build`; vault commit only; Grok pushes; protect `docs/obsidian/`; full logs (no head/tail). Stop after each attempt.
