# RustOS

A small **x86_64** operating system in Rust for QEMU first (metal later).  
**Not a Linux clone** — better than Linux on chosen dimensions: auditable size, least privilege, flat layout, NixOS-like generations with a **Nix-free guest**, and a Deck desktop that surfaces generation / profile / caps.

**Home (only tree):** `/home/John/github-projects/rustos/rust-os-build`  
**Read first:** [`docs/CURRENT.md`](docs/CURRENT.md) · [`WORKSPACE.md`](WORKSPACE.md)

**Stage:** Full steam — QEMU firm-ground **plus** Deck weeks (1–16 landed; 17+ continuing).

## Quick start

```bash
cd /home/John/github-projects/rustos/rust-os-build
nix develop --impure --no-update-lock-file
tools/build.sh
tools/qemu-run.sh "help" 3
# full suite:
tools/test.sh
```

## Continuity

| Need | Doc |
|------|-----|
| Direction now | [`docs/CURRENT.md`](docs/CURRENT.md) |
| Pick-up point | [`docs/PAUSE-POINT.md`](docs/PAUSE-POINT.md) |
| Week map | [`docs/STAGES-AND-WEEKS.md`](docs/STAGES-AND-WEEKS.md) |
| Deck + colors | [`docs/desktop_environment.md`](docs/desktop_environment.md), [`docs/DECK-PLAN.md`](docs/DECK-PLAN.md) |
| Thesis | [`docs/IMPROVEMENTS-OVER-LINUX.md`](docs/IMPROVEMENTS-OVER-LINUX.md) |
| Proof | [`docs/VALIDATION.md`](docs/VALIDATION.md) |
| Ideas vault | [`README2.md`](README2.md) |

GitHub: `jdnitrap/rust-os` (`main`).
