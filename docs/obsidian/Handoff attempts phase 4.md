# Phase 4 handoff attempts — M1 banner under GRUB (hard cap: **5**)

Phase 3 Attempt 1 **PASS** (`[BOOT]` via Multiboot1 + GRUB). This table is **new**.

Goal: keep GRUB path; grow serial output one step at a time.

| # | Hypothesis | Result | Log | Notes |
|---|------------|--------|-----|-------|
| 1 | After `[BOOT]`, print `RUST OS v0.1.0` on COM1; no other modules | **✓ PASS** | phase4-attempt1-{build,qemu}.log | Serial shows both `[BOOT]` and `RUST OS v0.1.0`. Multiboot1 header retained. Single-line code change to main.rs. |
| 2 | Wire `panic_handler` to print `PANIC` on COM1; trigger `panic!` after banner | **✗ FAIL** | phase4-attempt2-{build,qemu}.log | REGRESSION: `panic!()` path breaks all COM1 output (serial shows only NUL bytes). Multiboot1 magic still present at ELF 0x1000. Binary lacks ASCII PANIC bytes. Issue: panic!() macro incompatible with bare-metal startup context. |
| 3 | After banner, `com1_write_string("PANIC\n")` + hlt; **no** `panic!` in `_start` | **✓ PASS** | phase4-attempt3-{build,qemu}.log | Direct COM1 write (bypass panic macro). Serial shows all three lines: `[BOOT]`, `RUST OS v0.1.0`, `PANIC`. Multiboot1 intact. |
| 4 | Dual-write `RUST OS v0.1.0` to VGA `0xb8000`; keep serial lines | **✓ PASS** | phase4-attempt4-{build,qemu}.log | VGA helper `vga_write_str(row, col, s)` writes to 0xb8000 with attr 0x0F. Called from _start. Serial unchanged (all 3 lines). No register corruption; kernel halts cleanly. |
| 5 | | | | |

**Attempts used:** 4  
**Remaining:** 1  

Rails: one hypothesis per attempt; build in `/home/John/rust-os-build`; commit in vault only; Grok pushes; no Limine / bootloader 0.9 / rustup; full logs (no head/tail).
