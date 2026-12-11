# Handoff attempts (hard cap: **5**)

Each attempt = **one** hypothesis + full `cargo bootimage` (no head/tail) + Claude runs QEMU + transcript pasted here.

After **5 failed** attempts with no `[BOOT]`, **STOP**. Do not start attempt 6. Grok + John choose a different path (e.g. Limine, bootloader 0.11 builder, blog_os template clone).

| # | Hypothesis | Bootloader | Result | Log | Notes |
|---|------------|------------|--------|-----|-------|
| 1 | Minimal UART kernel + bootimage 0.9.23 + map_physical_memory | 0.9.23 + map | FAIL — SeaBIOS second-stage reset | `/tmp/rust-os-nographic-proof.txt` (09:08) | kernel_main not entered |
| 2 | | | | | |
| 3 | | | | | |
| 4 | | | | | |
| 5 | | | | | |

**Attempts used:** 1 (count only completed build+QEMU cycles with a recorded result).  
**Remaining:** 4  

Success anytime: `[BOOT]` in serial/nographic → stop the counter, sync to vault.
