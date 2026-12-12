# "Does QEMU RustOS feel like a small real OS?" — bar, evidence, and honest gaps

Scope: QEMU only (no metal, per John). Each row names the proof you can re-run. "Feels real" = you can sit down for a short session,
do ordinary things, reboot, and nothing surprising is lost or leaked.

| # | Bar | Status | Proof / how to try |
|---|-----|--------|--------------------|
| 1 | **Cold boot → useful shell, no hand-holding** | ✅ for generations | A generation with `init = "sh"` boots GRUB → kernel → `[INIT] starting /bin/sh` → `$` prompt, motd shown (`daily-test`). The classic dev ISO still lands in the kernel debug shell (`> fg sh`) by design; tests rely on it. Try: `tools/run-gen.sh build` |
| 2 | **/home survives reboot, reliably** | ✅ | background sync daemon (~5 s after a change) + `poweroff`/`reboot` flush first; `daily-test` writes under generation 2, powers off, boots generation 1, then 2 again — data intact; `persist*`, `dirpersist*`, `soak` (boot counter on disk across N cold boots). Limit: snapshot-style store (whole tmpfs rewritten), capped by disk size; a crash within ~5 s of a write can lose it |
| 3 | **Net usable for debug** | ✅ | DHCP, `ping`, `nslookup example.com`, `httpget` (TCP client), `httpd` (guest server reachable from the host via QEMU port forward) — `net`, `tcp`, `dns-real`, `httpd-from-host`; `soak` pings and fetches over HTTP every boot |
| 4 | **Generations workflow you would use** | ✅ | edit `configuration.rustos` → `python3 tools/rustos-build build` → `tools/run-gen.sh` (boots it, persistent `/home` on `system/disk.img`) → `rustos-build rollback` → boot again. `daily-test` runs this loop (build 2 generations, boot, switch, switch back). Limits: ISO-based, not on a disk; kernel is copied from the last build |
| 5 | **Strict profile practical for a short session** | ✅ with a stated trade-off | strict gives the login shell exactly `init.caps` (default: `fs,spawn,signal,net,power`): files, processes, network and poweroff work; the kernel log and direct disk sync are denied and audited (`sec`, `daily`). Trade-off: rights cannot be *raised* inside a running session (no ambient root, no sudo) — change `init.caps` in the config and reboot the generation, or use `capsh` to run a program with *fewer* rights |
| 6 | **Observability** | ✅ (basic) | `[READY] host generation profile` banner, `status` (host/generation/profile/uptime/time/memory/tasks/net/disk/autosyncs; also a user program), `dmesg` (kernel log ring, 16 KiB; needs the `log` capability like Linux `dmesg_restrict` — default-deny under strict), `[CAP] deny ...` audit lines, `[INIT]`/`[POWER]` lifecycle lines (`observe`, `sec`). Not a flight recorder: no per-syscall trace, no persistent log |
| 7 | **Soak** | ✅ (short) | `tools/soak.sh [boots] [iterations]`: repeated cold boots on one disk image; each boot runs a boot counter, `fstest`, `syserr`, `forktest`, an HTTP fetch, a pipe, `stress N` (spawn/fork+exec/pipe/file/ping loops with frame+heap drift check) and `poweroff`. See results below |

## Shell feel (user `sh`, `no_std`, no allocator)
| feature | how to try | proof |
|---|---|---|
| line editing: ←/→, Home/End, Del, Backspace anywhere, Ctrl-A/E/B/F/K/U/W/L, Ctrl-D (EOF) | type, move, insert in the middle | `shellfeel` (inserted `XYZ` mid-line → `echo abcXYZdef`; Ctrl-U discards the line) |
| history: ↑/↓ or Ctrl-P/N, 16 lines, `history`, persisted to `/home/.history` | press ↑ | `shellfeel-history` (↑ re-ran the previous command), `daily` (history survives poweroff + a generation switch) |
| works on both consoles | serial terminals send ESC sequences; the PS/2 driver now emits the same sequences for the extended arrow/Home/End/Del keys | `keyboard-arrows` (QEMU `sendkey up`) |
| Tab completion: commands (first word, from `/bin` + builtins) and paths; lists candidates when ambiguous | `cat /etc/mo<Tab>` | `shellfeel` (completes to `/etc/motd`) |
| words: `'single'`/`"double"` quotes, `$VAR`, `${VAR}`, `$?`, `NAME=value`, `*` globbing, `# comments` | `x=1; echo "$x $?" *.txt` | `shellfeel` |
| control: `a ; b`, `a && b`, `a \|\| b`, pipelines, `> >>`, trailing `&` | | `shellfeel`, `pipes`, `redirect` |
| scripting: `sh file`, `source file`, variables persist across `source` | `sh /tmp/s.sh` | `shellfeel` (`from script`, `x is 7`, `x=7`) |
| filters to pipe through: `grep [-v -c -i]`, `head`, `tail`, `sort [-r -n]`, `uniq [-c]`, `tee`, `wc`, `upper` | `ls /bin \| sort \| head -n 3` | `filters` |
| limits | | no job control (`fg`/`bg`/Ctrl-Z), no functions/loops/`if`, 16 variables, 160-char lines, quotes protect words but a quoted operator inside a *pipeline stage* is parsed by the raw splitter only (quote-aware), globs only match one directory level and use a single `*` per path component, scripts ≤ 2 KiB, no `~` expansion, no aliases |

## Soak notes (what it found)
- First run: frames flat, but **heap grew ~3.1 KB per iteration** — dead process slots were never reused, so a long session would exhaust the 4 MiB heap
  (~1,300 iterations ≈ 6,500 processes). Fixed with slot reuse + zombie semantics (`wait()` marks the exit status collected; a slot is reused once it is
  reaped and collected, its parent is gone, or 30 s have passed). After the fix: **0 B growth per iteration over 80 iterations**, frames identical first/last.
- Caveat: a pid can be reused after 30 s if nobody waited for it, so a very late `wait(pid)` could observe a newer process with the same number (POSIX has the same property for pids).
- Boot-to-READY takes ~2 s under QEMU/TCG; each soak boot (workload + poweroff) takes ~35–45 s with `stress 25–40`.

## Not yet "real"
- No on-disk install/boot (ISO only; M8/M9 is out of scope for now), no multi-user/login/auth, no scrollback or line editing beyond backspace, no tab completion/history,
  no screen console input other than serial/PS/2, no timezone/NTP, one NIC, IPv4 only, TCP without congestion control.
- A crash (kernel panic) loses unsynced writes; there is no journal.
