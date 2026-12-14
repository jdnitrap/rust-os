# Claude pitfalls — read on EVERY fresh session

Fresh Claude sessions know **nothing** of prior work. Always open this note (or `/tmp` brief that includes it) before coding.

## Project paths
- **Vault (canonical):** `/home/John/github-projects/rustos/rust-os-build`
- **Working directory (single tree):** `/home/John/github-projects/rustos/rust-os-build` — real copy; use this for `cargo bootimage` / QEMU
- **`/home/John/rust-os`** is a symlink to the vault; tools often **canonicalize** to `Sync Obsidian` and **break on the space**. Do not assume the symlink fixes linker paths.
- Do **not** use `~/github-projects/rust-os` (removed; project lives only in the vault).

## Roles
- Claude: edit, build, run QEMU, capture logs (`tee`).
- Grok: review + instruct only (unless John says otherwise).
- John: goals / decisions.

## Toolchain — ENFORCED (traceable)
- **Pure rust-overlay** in `flake.nix`. Pin `pkgs.rust-bin.nightly."2025-06-23"` (or John-approved date) with `x86_64-unknown-none`, `rust-src`, `llvm-tools-preview`.
- **No rustup** in `buildInputs` or `shellHook` (`rustup default` / `toolchain install` / `target add` forbidden).
- Enter only via `nix develop` / `nix develop --impure` from `/home/John/github-projects/rustos/rust-os-build` (or vault after sync).
- Prove: `which rustc` is the overlay store path; `command -v rustup` fails or unused.
- Do not flip nightly dates to chase handoff bugs.

## Proven facts (do not re-discover the long way)
1. Bootloader **0.9.x** + **bootimage 0.10.3** (not bootloader 0.10 — no `map_physical_memory`).
2. QEMU must use **bootimage disk** (`-drive format=raw,file=…/bootimage-kernel.bin`), not `qemu -kernel` on the ELF.
3. Capture shows: SeaBIOS → first stage → **second stage → reset loop**. **No `[BOOT]`** ⇒ `kernel_main` never runs (handoff/triple-fault), not “UART forgot a bit.”
4. Minimal `kernel_main` (COM1 init + `[BOOT]` + hlt) is the right proof kernel **once entered**.
5. `.cargo/config.toml` for proof: `build-std = ["core", "compiler_builtins"]` only — **no `alloc`**, **no `panic_abort`** in build-std (panic_abort broke bootimage rebuilds).
6. Keep `[build] target = "x86_64-unknown-none"` in config.
7. Custom `x86_64-unknown-none.json` with `"code-model": "kernel"` is **suspect** for bootloader 0.9 — prefer **builtin** target unless proven otherwise.

## Mistakes to NEVER repeat
- Parallel podman / overlapping `sleep` + QEMU waiters
- Claiming “done” / production-ready without pasted serial/`[BOOT]`
- `| tail` / `| grep` hiding full `cargo`/`rustc` errors while debugging
- Bootloader 0.10 “upgrade” for this stack
- Re-adding full `mod arch/mm/interrupt/…` before `[BOOT]` works
- Config thrash (toggling runner/build-std without one clear hypothesis)
- `rm -rf` build trees that just produced a good bootimage
- Living only in `/tmp/...` without syncing working fixes back to the vault
- Long flake/rustup debates while handoff is still broken
- Building under a path with **spaces**

## Current next focus
ELF / `entry_point!` / bootloader handoff: verify `_start`+ELF entry, builtin target, then try 0.9 **without** `map_physical_memory` if still resetting. One change per rebuild. QEMU + `tee` every attempt.

## Anti-drift + attempt cap (ENFORCED) — John main rule
- **Claude may not drift unless Grok/John explicitly guides a change.** No self-directed side quests, “quick tries,” or silent hypothesis swaps.
- **Everything must be traceable and trackable:** flake pin, bootloader version, build dir, commands, QEMU logs, attempt table. If it isn’t written down (attempts table / commit / brief), don’t do it.
- **No drifting from traceability itself** — no system Rust, no undated `nightly.latest`, no undocumented `/tmp` trees as source of truth, no hidden `| head`/`| tail` that discard evidence.
- Track attempts in [[RustOS/Handoff attempts]] — **hard cap 5** full build→QEMU cycles.
- Each attempt: state the hypothesis in one line → build → QEMU → write result into that table.
- **No attempt 6.** If 5 fail, stop and wait for John/Grok for a different path.
- Off-rails = stop immediately and say “off-rails”: version flip-flops without QEMU, flake nightly date flips, `| head`/`| tail` on build errors, `rm -rf target` without cause, new workspaces, podman, restoring full kernel mods before `[BOOT]`, or any change not in the current brief.


## KEY FINDING (test mode, 2026-12-11) — read before any more GDT/segment experiments
GRUB Multiboot1 enters the kernel in **32-bit protected mode with paging off**, not long mode. The old kernel's "64-bit" code was being run as 32-bit code (QEMU monitor: `CS32`, `CR0=0x11`, `EFER=0`) — that is why every `lgdt`/segment-reload attempt in Phases 5–6 reset. Fix = 32-bit entry stub that enables PAE/LME/paging and far-jumps to a 64-bit GDT code segment (now in `kernel/src/os/boot.rs`). Full state: `docs/RUSTOS-STATE.md`; tests: `tools/test.sh`.
