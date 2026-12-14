# Claude pitfalls (current)

## Paths
- **Only work in** `/home/John/github-projects/rustos/rust-os-build`.
- Do not use `Sync Obsidian/…`, `/home/John/rust-os-build`, or a separate vault clone.
- Spaces in paths break toolchains; this tree has none.

## Build
- Enter via `nix develop --impure --no-update-lock-file` from the repo root.
- Prefer `tools/build.sh`, `tools/qemu-run.sh`, `tools/test.sh`.
- Do not revive Limine, `bootloader.asm`, or “100% complete” status fiction.

## Product
- Better than Linux on purpose — not a Linux clone.
- Deck chrome should show generation, security profile, and caps.
- Guest stays Nix-free; generations come from `configuration.rustos`.

## Process
- Short briefs; one success criterion per stretch.
- Commit locally when asked; push only when John/Grok authorize.
