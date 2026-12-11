# RustOS status

Updated: 2026-12-11 (~16:00) — Phase 3 Attempt 1 **PASS** (`[BOOT]` on COM1).

## Repo location
Only clone: `/home/John/Sync Obsidian/RustOS/rust-os` (flakebasic-style). Build workspace: `/home/John/rust-os-build` (no spaces). Sync build → vault before every commit. Claude commits; **Grok pushes**.

## Current boot path
**GRUB + Multiboot1** (Phase 3). Phase 1 (bootloader 0.9 + bootimage) closed 5/5 FAIL. Phase 2 (Limine then GRUB) closed 5/5 FAIL.

| Item | State |
|------|--------|
| Minimal `_start` (COM1 + `[BOOT]` + hlt) | In vault + rust-os-build |
| Multiboot1 header | Rust `#[link_section = ".multiboot"]` + `#[used]` static (`0x1badb002`) |
| Magic in ELF | Offset `0x1000` (within first 8KiB) |
| `grub.cfg` | `multiboot /boot/kernel` |
| QEMU proof | `docs/obsidian/phase3-attempt1-qemu.log` = `[BOOT]` |
| Attempts | Phase 3 **1/5 PASS** |

## Priority 1 — done for minimal boot
Serial `[BOOT]` via GRUB multiboot is proven.

## Phase 4 Attempt 1 — PASS
Serial shows `[BOOT]` and `RUST OS v0.1.0` under GRUB. Commit `5c81055`. Logs: `docs/obsidian/phase4-attempt1-{build,qemu}.log`. Track: [[RustOS/Handoff attempts phase 4]].

## Next
Guided Attempt 2 when ready (e.g. panic path on serial). Keep one change per attempt.

## Build environment
- `cd /home/John/rust-os-build && nix develop --impure --no-update-lock-file`
- Flake pin: `rust-bin.nightly."2025-08-01"` (pure rust-overlay; no rustup)
- Prefer QEMU inside the nix develop shell (host QEMU can hit glibc ABI mismatches)

## Milestone honesty
- M0–M1 path: minimal `[BOOT]` works under GRUB.
- Fuller M2–M7 modules still stub/log-only; do not restore them until guided after boot proof.

## Process
- No unguided drift; one hypothesis per attempt; full logs (no `| head` / `| tail` on builds).
- Never commit nested `build-vault/` or `.git.bak*`; vault root is the only git tree.
