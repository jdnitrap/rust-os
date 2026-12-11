# RustOS workflow

## Roles
- **John** — goals and decisions.
- **Claude** (tmux `0:0.0`, usually `--dangerously-skip-permissions --add-dir` on the vault clone) — **all coding and runtime**: edits, podman/cargo/bootimage, QEMU runs, local commits when asked. Claude can handle more coding at once than Grok; let him. Cwd / add-dir: `/home/John/Sync Obsidian/RustOS/rust-os` only (not `~/github-projects`).
- **Grok** — **reviewer and instructor only**: read tree + build/serial evidence, write `/tmp` briefs, send next steps into Claude’s pane, verify claims. Never take over long builds or large edit loops unless John explicitly asks.

## How to hand work to Claude
1. Write a tight brief in `/tmp/` (e.g. `/tmp/rust-os-qemu-brief.md`).
2. Clear leftover prompt input (`C-c` / `C-u`).
3. Submit with literal send-keys then `C-m`.
4. Prefer **one** build/run at a time — no overlapping `sleep` + QEMU waiters.
5. Pause Claude when reviewing a frozen tree.

## Fresh Claude sessions have NO memory
Every new `claude` process starts blank. **Always** on first message of a fresh session:
1. Tell him to read [[RustOS/Claude pitfalls]] (path: `/home/John/Sync Obsidian/RustOS/Claude pitfalls.md`).
2. Point at the current `/tmp` brief for this stretch.
3. Restate build dir `/home/John/rust-os-build`, vault path, and the single success criterion (`[BOOT]` / no second-stage reset).
Do not assume he remembers podman thrash, panic_abort, path spaces, or prior QEMU logs.

## Main rule (John) — no unguided drift
- Claude follows the current Grok/John brief only. **No drifting** unless explicitly guided.
- All work must stay **traceable and trackable** (flake pin, deps, attempts table, QEMU logs, vault/GitHub). That rule itself is not optional and must not be drifted from.

## Commits and push (ENFORCED — part of trackability)
- After each **completed attempt** (pass, fail, or blocker), **Claude commits** on `main` in `/home/John/Sync Obsidian/RustOS/rust-os` with phase/attempt/outcome in the message.
- Sync from `/home/John/rust-os-build` into the vault clone before committing (exclude `target/`, images, ISOs).
- Update `docs/obsidian/` attempt tables in the same commit.
- **Claude must NOT `git push`.** Only **Grok** pushes to `origin` (`jdnitrap/rust-os`) when John wants the remote updated.
- No silent multi-hour work that only lives under `rust-os-build`.

## Done means evidence
- No “production-ready” / “100% complete” without a pasted **QEMU serial** transcript in-repo (and mirrored here under Status).
- Prefer real QEMU transcripts over trusting Claude’s summary.

## Build and QEMU
- **Claude** edits, builds (`nix develop` + `cargo bootimage`), **and runs QEMU** (capture with `tee` / timeout). John asked for this so he doesn’t have to run QEMU by hand.
- Report the serial/nographic transcript; iterate on handoff until `[BOOT]` / no SeaBIOS reset loop.
