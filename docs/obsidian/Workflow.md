# Workflow

**Single directory:** `/home/John/github-projects/rustos/rust-os-build`

- **Claude** — coding, build, QEMU, local commits when asked. Stay in this tree only.
- **Grok** — briefs, review, push when John authorizes.
- **John** — direction, success criteria, when to commit/push.

## Build
```bash
cd /home/John/github-projects/rustos/rust-os-build
nix develop --impure --no-update-lock-file
tools/build.sh
tools/test.sh
```

## Rules
- Prefer evidence (QEMU serial / test.sh) over claims.
- No Limine / bootloader.asm revival.
- No dual vault/build trees.
- Better than Linux on purpose; Deck shows gen / profile / caps.
