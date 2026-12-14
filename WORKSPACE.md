# RustOS workspace (single directory)

**Path:** `/home/John/github-projects/rustos/rust-os-build`

This is the only tree. Edit, `nix develop`, build, and QEMU all happen here.  
Old Sync Obsidian / `/home/John/rust-os-build` dual trees are gone.

## Read first
1. `docs/CURRENT.md` — direction
2. `docs/PAUSE-POINT.md` — pick-up / leftovers
3. `docs/VALIDATION.md` — what is proven
4. `docs/IMPROVEMENTS-OVER-LINUX.md` — better than Linux on purpose; NixOS-like, Nix-free guest
5. `docs/desktop_environment.md` + `docs/DECK-PLAN.md` — Deck + Cellwork colors; chrome shows gen / profile / caps
6. `docs/SECURITY-PROFILES.md` + `docs/GENERATIONS.md`

## Build / test
```bash
cd /home/John/github-projects/rustos/rust-os-build
nix develop --impure --no-update-lock-file
tools/build.sh
tools/test.sh
```

## Claude rails
- Stay in this directory only.
- Follow the current brief; no dual vault/build trees.
- Do not revive Limine / bootloader.asm / “100% complete” status docs.
- Prefer evidence (QEMU serial / `tools/test.sh`) over claims.
- Historical notes only under `docs/obsidian/archive/`.

## QEMU testing (John)
When diagnosing GUI/boot, **start a visible QEMU window on John's desktop** (`-display gtk`, pass through real `DISPLAY`/`XAUTHORITY`). Do **not** rely on headless/background-only QEMU that John cannot see. Leave the window up long enough for him to look; say when it is up.

While it is up, **also analyze it yourself**: watch serial (`/tmp/rustos-qemu-serial.log` or stdio), note hang points, GPU/Deck lines, page faults, mouse/input, and whether the on-screen Deck matches `docs/desktop_environment.md`. Report findings to John; fix from that evidence.
