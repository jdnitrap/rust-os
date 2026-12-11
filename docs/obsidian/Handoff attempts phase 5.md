# Phase 5 handoff attempts — minimal GDT under GRUB (hard cap: **5**)

Phase 4 closed at **4/5** (3 PASS, 1 FAIL): banner, panic! FAIL, PANIC-string→then HALT cleanup in P5A1, VGA helper. Boot path remains GRUB + Multiboot1.

Goal: load a flat GDT, reload segments, print `[GDT]` on COM1 without breaking serial boot.

| # | Hypothesis | Result | Log | Notes |
|---|------------|--------|-----|-------|
| 1 | Minimal flat GDT + lgdt + segment reload; print `[GDT]`; rename happy-path PANIC→HALT | **✗ FAIL** | phase5-attempt1-{build,qemu}.log | Reset loop before [GDT]. Virtual GDTR.base + ds/es/ss. |
| 2 | Physical/LMA GDTR.base (+ CS reload if needed); print `[GDT]` | **✗ FAIL** | phase5-attempt2-{build,qemu}.log | Physical base + retfq CS; still reset loop. |
| 3 | `lgdt` only (virtual GDTR.base); **no** segment reloads; print `[GDT]` | **✓ PASS** | phase5-attempt3-{build,qemu}.log | Serial: [BOOT], version, HALT, [GDT]. lgdt alone is fine. |
| 4 | After working `lgdt`, reload **only** ds/es/ss (`0x10`); **no** CS/`retfq` | **✗ FAIL** | phase5-attempt4-{build,qemu}.log | ds/es/ss reload alone resets before [GDT]. Data desc was `0x0000920000000000` (limit 0). |
| 5 | Change data desc to flat `0x00CF92000000FFFF`; keep lgdt + ds/es/ss; no CS | **✗ FAIL** | phase5-attempt5-{build,qemu}.log | Same reset loop; never [GDT]. Flat data desc did not fix ds/es/ss reload. Host qemu used (nix-shell glibc mismatch). Phase 5 cap (5) reached. |

**Attempts used:** 5 (cap reached)  
**Remaining:** 0

Rails: one hypothesis per attempt; build in `/home/John/rust-os-build`; vault commit only; Grok pushes; protect `docs/obsidian/`; full logs (no head/tail). Methodical — stop after each attempt.
