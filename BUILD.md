# Build guide

**Tree:** `/home/John/github-projects/rustos/rust-os-build`

## Recommended (Nix flake)

```bash
cd /home/John/github-projects/rustos/rust-os-build
nix develop --impure --no-update-lock-file
tools/build.sh          # kernel + userland + initrd + kernel.iso
tools/qemu-run.sh "help" 3
tools/test.sh           # full suite
```

## GUI Boot (Deck Display)

For the graphical Deck shell with VirtIO-GPU display:

```bash
tools/qemu-gui.sh       # Boots with virtio-gpu-pci + display (gtk/sdl)
```

**Note:** GNOME Boxes and standard QEMU lack VirtIO-GPU support; use `tools/qemu-gui.sh` or virt-manager with custom GPU settings. See `docs/GUI-BOOT.md` for details.

`RUSTOS_BUILD` defaults to this repository. Override only for an intentional out-of-tree build.

## Generations (host tool)

```bash
tools/rustos-build build configuration.rustos
tools/rustos-build list
tools/rustos-build rollback
```

Guest stays **Nix-free**. See `docs/GENERATIONS.md`.

## Notes
- Prefer evidence from QEMU serial / `tools/test.sh` over claims.
- Do not revive Limine / `bootloader.asm` paths.
- Detail and pitfalls: `docs/obsidian/Build QEMU.md`, `docs/obsidian/Claude pitfalls.md`.
