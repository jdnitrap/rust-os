# RustOS status

Updated: 2026-12-11 (repo relocated into vault; Claude still paused).

## Repo location
Only clone: `/home/John/Sync Obsidian/RustOS/rust-os` (flakebasic-style: entire project lives in the vault). No `~/github-projects/rust-os`.

## Build environment decision
- **Chosen:** `nix develop` (flake) — John 2026-12-11.
- After current Claude run settles, next brief: harden flake (pin nightly, bootimage, llvm-tools) and build/run only via `nix develop`.
- Podman is fallback only if nix develop is blocked.

## Stopping point (2026-12-11 ~09:09)
Claude finished this stretch. **Bootimage builds; kernel does not enter.**

| Item | State |
|------|--------|
| Minimal `kernel_main` (UART + `[BOOT]`) | In vault + `/home/John/rust-os-build` |
| `.cargo/config.toml` (core+compiler_builtins only) | Good |
| Build dir without spaces | `/home/John/rust-os-build` (symlink `/home/John/rust-os` still hits spaces when canonicalized) |
| `bootimage-kernel.bin` | Builds (~54K @ 09:08 in rust-os-build) |
| QEMU `/tmp/rust-os-nographic-proof.txt` | SeaBIOS → second stage → **reset loop**; **no `[BOOT]`** |

**Next session:** ELF/`entry_point!` handoff (verify `_start`/entry in kernel ELF, bootloader 0.9 expectations, maybe drop `map_physical_memory` or match blog_os layout). Not UART init.

## Priority 1
**QEMU serial boot** showing `[BOOT]` / `RUST OS v0.1.0` via **bootloader 0.9 + bootimage**.

| Check | State |
|-------|--------|
| `target/.../release/bootimage-kernel.bin` | Missing (last clean build failed compile) |
| Serial banner captured in docs | Missing |
| `scripts/run-qemu.sh` uses bootimage path | Fixed in working tree (was wrong `-kernel` ELF path) |

## Working tree (dirty) — boot-path fixes present
- `.cargo/config.toml`, `rust-toolchain.toml` (`nightly-2025-06-23`)
- BootInfo `memory_map` (0.9), GDT x86_64 0.14 API, serial dual-write `println!`
- `LockedBump` GlobalAlloc newtype
- Mutex `try_lock` → `Option`/`Some` in task/fs
- Duplicate `eprintln!` macro removed; `volatile` pinned toward **0.2.7** (0.4.x API is reference-based and broke VGA)

## Milestone honesty
- M0–M1 path is the real near-term goal (boot + output).
- M2–M7 code exists in skeleton form; much of mm/paging/heap, virtio, syscall entry, and task switch is **stub/log-only**. Docs that say 100% complete are wrong until demos + serial proof exist.

## Claude session note
- Pane `0:0.0` was paused (~89% context) after thrashing with multiple sleep/QEMU waiters.
- Prefer a **fresh Claude session** for the next coding round when context is that high.

## Process (John)
Claude sometimes goes off-rails (config thrash, /tmp-only trees). Briefs must keep a short fixed sequence: full error → coherent config → one bootimage → vault sync → Claude runs QEMU.
