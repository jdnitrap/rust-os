# RustOS — Build & QEMU (NixOS host)

## Preferred build environment (John 2026-12-11) — ENFORCED
Use **Nix** for control: `nix develop` on the repo flake with a **pure rust-overlay pin**.  
**No rustup** in the flake (not in buildInputs, not in shellHook). Toolchain must be traceable to `flake.nix` + rust-overlay.  
Not thin `shell.nix`; not podman as the long-term path.

### Host nix (zenbook / vault flakebasic)
Live flakebasic: `/home/John/Sync Obsidian/Nixos/Flakes/flakebasic` (not github-projects).  
zenbook needs `nix.settings.trusted-users` + `sandbox = "relaxed"` so rust-overlay can build (see `modules/features/hosts/zenbook-host.nix`). Apply with your usual flakebasic switch, then:
`nix develop --impure` in `/home/John/rust-os-build`.

Podman + pinned nightly was a temporary workaround while getting the first bootimage. After the current Claude run settles, switch tooling to flake `devShell`.

### Flake `nix develop` (target)
Repo: `/home/John/Sync Obsidian/RustOS/rust-os`

Existing `flake.nix` already pulls rust-overlay + `x86_64-unknown-none` + qemu. Still needs:
- A **pinned** nightly that builds with `x86_64` 0.14 (or bump that crate) — `latest` may hit `Step::forward_overflowing`
- `llvm-tools-preview` / bootimage support
- `bootimage` 0.10.3 on PATH (package in the shell or `cargo install` inside the develop shell)

```bash
cd "/home/John/Sync Obsidian/RustOS/rust-os"
nix develop
cargo bootimage --release -p kernel
```

If `nix develop` fails (e.g. resolv.conf bind), fix the flake/shell — don’t silently go back to podman unless blocked.

### Thin `shell.nix`
Stable nixpkgs rustc/cargo only — **insufficient** for this kernel. Prefer the flake.

## Artifact
`target/x86_64-unknown-none/release/bootimage-kernel.bin`

## Run QEMU
```bash
timeout 8 qemu-system-x86_64 \
  -drive format=raw,file=target/x86_64-unknown-none/release/bootimage-kernel.bin \
  -serial stdio -display none -m 256
```

Do **not** use plain `-kernel` on the ELF with bootloader 0.9.

## Proof
Paste real serial into `QEMU_BOOT_PROOF.md` / `docs/milestones.md` and update [[RustOS/Status]].

## Legacy (temporary)
Podman `rustlang/rust:nightly` + `rustup default nightly-2025-06-23` + `bootimage` 0.10.3 — only until Nix develop path is solid.
