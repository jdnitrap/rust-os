# System generations (M11) — NixOS-like workflow, Nix-free guest

```
configuration.rustos  ──►  tools/rustos-build build  ──►  system/generations/N/{kernel,initrd.tar,manifest.json}
                                                          (read-only, sha256 manifest)
system/current = N   ──►  rustos-build grub  ──►  GRUB menu with every generation (default = current)
rustos-build rollback ──► default becomes the previous generation (nothing is deleted)
```

- **Declare**: `configuration.rustos` (TOML-ish): `hostname`, `motd`, `security.default = "strict"|"compat"`, `boot.menu_timeout`,
  `packages = [...]` (the programs that exist in `/bin`), and an `[etc]` table of extra read-only files.
- **Build**: `python3 tools/rustos-build build [config]` takes the last kernel/user build, packs the selected programs plus generated
  `/etc/{hostname,motd,generation,security}` into a ustar initrd, copies the kernel, hashes both, and makes the directory read-only.
  Unknown packages abort the build and leave no partial generation.
- **Boot**: `tools/gen-iso.sh` wraps the staging tree in a GRUB ISO. The menu lists all generations, newest first; `[default]` marks the current one.
  The booted system sees only the result (`/etc`, `/bin`): it never needs Nix, the builder, or the config file.
- **Roll back**: `rustos-build rollback [N]` re-points the default; older generations stay bootable from the menu.
- **Verify**: `rustos-build verify` re-hashes every generation against its manifest (detects tampering/corruption).
- Host-side only. Nix is *not* required (Python 3 + `grub-mkrescue` from the flake shell for the ISO). A Rust `rustos-build` can replace the script later; the model stays.

Proof: `tools/gen-test.sh` (14 checks): two generations with different hostnames/packages/security, default boots the newest, rollback boots
the older one, menu lists both, hashes verify, tampering is detected, generation files/dirs are read-only, bad configs are rejected.

Not yet: on-disk installation + GRUB-on-disk rollback (M8/M9), signed generations, package versions/dependencies, `rustos-build switch` without a rebuild of the ISO.
