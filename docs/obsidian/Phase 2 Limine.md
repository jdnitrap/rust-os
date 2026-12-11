# Phase 2 — Limine boot (new path)

Phase 1 (bootloader 0.9 + bootimage) ended after **5/5** attempts: build works, QEMU **triple-faults** at handoff (`#UD`→`#GP`→`#DF`), no `[BOOT]`.

## Goal
Boot a **minimal** kernel under **Limine** and print `[BOOT]` on COM1 serial in QEMU.

## Constraints (unchanged)
- Vault: `/home/John/Sync Obsidian/RustOS/rust-os`
- Build dir without spaces: `/home/John/rust-os-build` (sync from vault)
- Pure **rust-overlay** pin in flake (keep dated pin; document if changed)
- No rustup, no unguided drift, everything traceable
- Claude builds + runs QEMU; update attempt log

## New attempt log
See [[RustOS/Handoff attempts phase 2]] — fresh cap **5**.

## Success
QEMU serial/nographic shows `[BOOT]` without SeaBIOS reset loop / triple-fault cascade.
