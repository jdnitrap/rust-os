# Handoff attempts (hard cap: **5**)

Each attempt = **one** hypothesis + full `cargo bootimage` (no head/tail) + Claude runs QEMU + transcript pasted here.

After **5 failed** attempts with no `[BOOT]`, **STOP**. Do not start attempt 6. Grok + John choose a different path (e.g. Limine, bootloader 0.11 builder, blog_os template clone).

| # | Hypothesis | Bootloader | Result | Log | Notes |
|---|------------|------------|--------|-----|-------|
| 1 | Minimal UART kernel + bootimage 0.9.23 + map_physical_memory | 0.9.23 + map | FAIL — SeaBIOS second-stage reset | `/tmp/rust-os-nographic-proof.txt` (09:08) | kernel_main not entered |
| 2 | Builtin target + bootloader 0.9.23 without map_physical_memory + bootimage 0.10.3 (cargo install pinned) | 0.9.23 + bootimage 0.10.3 | FAIL — SSE incompatibility | /tmp/attempt2-build.log | BLOCKER: core library rebuild error "SSE register return with SSE disabled" in nightly 2025-06-23. LLVM cannot compile core when x86_64-unknown-none target disables SSE but core has SSE code. Affects bootloader build stage. No workaround found within constraints. |
| 3 | Nightly pin to 2025-08-01 to fix SSE core library incompatibility; bootloader 0.9.23 no map, bootimage 0.10.3, builtin target | 0.9.23 + bootimage 0.10.3 + nightly 2025-08-01 | FAIL — SSE persists | /tmp/attempt3-build.log | Nightly 2025-08-01 passes type validation but SSE error moves to float.rs in core. Root cause: x86_64-unknown-none target spec has `-sse` disabled but core lib code uses SSE registers for float ops. Issue not date-specific, affects target+build-std combination. **STOP per rails; need different path.** |
| 4 | Enable SSE in bootloader target to allow core float ops; nightly 2025-08-01, bootloader 0.9.23 no map, bootimage 0.10.3 | 0.9.23 + bootimage 0.10.3 + nightly 2025-08-01 + SSE enabled | FAIL — reset loop, no [BOOT] | /tmp/attempt4-build.log /tmp/attempt4-qemu.log | ✓ BUILD SUCCESSFUL (SSE fixed by removing `-sse`, panic handler fixed by removing `#[no_mangle]`). ✗ QEMU: SeaBIOS → bootloader stages → reset loop, kernel_main NOT entered (no [BOOT] output). Same pattern as Attempt 1. Handoff/entry issue, not build. |
| 5 | Handoff/entry focus: restore map_physical_memory on bootloader 0.9.23; debug ELF entry; QEMU debug logs for triple-fault detection | 0.9.23 + map_physical_memory + bootimage 0.10.3 + nightly 2025-08-01 + SSE enabled | FAIL — triple-fault cascade | /tmp/attempt5-build.log /tmp/attempt5-qemu.log /tmp/attempt5-qemu-debug.log | ✓ BUILD SUCCESS. ✗ QEMU: TRIPLE-FAULT DETECTED. Debug log shows exception cascade: #UD (0x6) → #GP (0xd) → #DF (0x8) → reset loop. Kernel code triggers invalid opcode or unprotected memory access during handoff. ELF entry looks correct (0x1340). Root cause: kernel code issue, not toolchain. **HARD STOP — Attempt 5/5 complete. Need code-level debugging or different kernel approach.** |

**Attempts used:** 1 (count only completed build+QEMU cycles with a recorded result).  
**Remaining:** 4

**Guided next (John/Grok):** Attempt 5 = handoff: ELF `_start`/entry inspect + restore `map_physical_memory` on 0.9.23 with working SSE build; QEMU + `-d int,guest_errors`. Last of 5.  

Success anytime: `[BOOT]` in serial/nographic → stop the counter, sync to vault.
