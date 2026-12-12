# Security profiles and capabilities (M12)

Policy lives in the system image: `security.default = "strict" | "compat"` in `configuration.rustos` → `/etc/security`.

| | strict (product default) | compat (apps/dev friendly) |
|---|---|---|
| default caps for programs started from the kernel shell | `fs,spawn,signal` | all (`net,fs,spawn,signal,sync`) |
| network | denied unless granted (`fg -c net,...`) | allowed |
| writing the persistent disk (`sync`) | needs `sync` | allowed |
| root/ambient authority | none in either profile | none |

Rules (kernel/src/os/caps.rs):
1. A process holds a capability mask; sensitive syscalls require a bit (`net`: sockets/ping; `fs`: create/modify/delete files and directories;
   `spawn`: fork/exec/spawn; `signal`: signal or kill another process; `sync`: write the disk).
2. **Inheritance only shrinks**: fork/exec/spawn copy the parent's mask; `setcaps(mask)` *intersects* — a process can drop capabilities but never regain them;
   exec never adds any (no setuid).
3. A denied syscall returns an error to the program and is audited once per (process, capability):
   `[CAP] deny pid=5 prog=ping syscall=54 needs=net`.
4. Grants are explicit and visible: `fg -c net,fs,spawn sh`, or `capsh LIST prog args` from user space to run a program with fewer rights.
5. Kernel threads are trusted; user processes never are.

Proof: `tools/sec-test.sh` (15 checks): compat/strict profile selection from the image, strict denies net and sync with audit lines, file writes still work,
explicit grants work, capsh strips rights from a child, caps cannot grow, a process without `signal` cannot kill another.

Not yet: per-file/path capabilities (only the fixed writable areas of `docs/LAYOUT.md`), device capabilities (`/dev` doesn't exist yet), syscall allow-lists
per program in the config, authenticated users, and the compat shim for foreign binaries.
