# RustOS — ways to be “better than Linux” (focused, not vague)

Linux wins at **breadth** (drivers, apps, hardware). RustOS can win at **chosen dimensions**. None of these are claimed done until proven and reviewed. This file is **not** a milestone list — see **How this relates to milestones** below. Keep M0–M7 open items firm before John opens M8+.

Primary thesis (draft):

> **RustOS: a way better OS than Linux on purpose — not a Linux clone. The kernel itself must also be better than the Linux kernel on chosen dimensions.** Smallest auditable Unix-*inspired* kernel in safe Rust; least-privilege by default; saner layout than FHS; declarative generations; proof for every milestone. Borrow good Unix ideas; refuse Linux historical baggage.


**Long-term product goal (John):** a **bootable RustOS daily-driver setup** (real machine boots, usable day-to-day), not only a QEMU teaching demo. Near-term still: firm/validate/review **M0–M7** in QEMU; then disk/USB boot; then spare-machine soak; then daily-driver via **compat** profile + declarative generations. Do not skip hardening for desktop scope.

**Packaging / system model (John):** aim to be **NixOS-like** for how the *system* is defined and shipped — declarative machine config → build a bootable **generation** → boot → **rollback**. Prefer a classical **`configuration.nix`-style** file (that *feeling*). **Nix the tool is optional:** may be host-only for builds today; the **guest/RustOS system should stay Nix-free** (no nix-daemon/nixpkgs required to *run*). Long-term builder may be a custom `rustos-build` with the same model. Not a new kernel milestone until M0–M7 are reviewed.

---

Also see [`GAPS-AND-OPEN-QUESTIONS.md`](GAPS-AND-OPEN-QUESTIONS.md) for under-planned ops/product questions (commit cadence, spare PC, license, daily-driver MVP bar, etc.).

## How this relates to milestones

**Milestones** ([`milestones.md`](milestones.md)) = **what / when** — ordered delivery (M0–M19), evidence, open/closed.  
**This file** = **why / how** — product philosophy (“better than Linux” on chosen dimensions).

They are not two competing checklists. Improvements are **constraints and goals** that shape how each milestone is implemented. An improvement idea does **not** by itself open a new milestone.

### Process
1. John opens a milestone (e.g. M11 generations, M12 secure OOTB).
2. The brief pulls **1–3 matching sections** from this file.
3. Implement + prove (`tools/test.sh` / hardware smoke) + keep [`VALIDATION.md`](VALIDATION.md) honest.
4. When an improvement is adopted in practice, note it in VALIDATION / RUSTOS-STATE (optional one-line tick here).

### Mapping (examples)

| Improvement theme | Natural home |
|-------------------|--------------|
| Safety / small `unsafe` / auditable size | Every milestone; audit at checkpoints |
| Secure OOTB, capabilities, default deny | **M12** (habits start in M6 syscalls) |
| `configuration.*`, generations, guest Nix-free | **M11** (§10, §23) |
| Strict vs compat (daily-driver escape hatch) | **M12** → enables **M13/M14** (§21, §22) |
| Reproducible builds / flake | **M0** ongoing + **M11** |
| Starter packages | **M15** |
| Flatpak capability (sandboxed bundles) | **M15** + Deck Week 18+ (§24) |
| Wi-Fi / GPU / GUI / wide hardware | **M16–M19** |
| Observability / flight recorder / fuzzing | Harden during **M8–M10+**, not a separate M |
| Tiny ABI / unsafe budget | Continuous; review at each checkpoint |

### Free rein vs philosophy
Claude may read this file for philosophy anytime. **John (2026-12-13): full steam ahead** includes Deck/GUI weeks (`STAGES-AND-WEEKS.md`) while keeping firm-ground quality (multi-core, big RAM, honest VALIDATION). Metal/Wi-Fi still wait for an explicit open. Philosophy guides work; `CURRENT.md` is the active queue.

---

## 1. Safety by default (Rust’s edge)

- Keep almost all kernel logic in safe Rust; quarantine `unsafe` to boot, traps, and a few primitives.
- **Better than Linux at:** fewer whole classes of memory bugs in *new* code.
- **Not better at:** drivers, hardware coverage, or app compatibility.

## 2. A kernel you can actually understand

- Stay small enough that one person can read the whole trusted core.
- **Better than Linux at:** auditability, teaching, trust through simplicity.

## 3. No ambient “root can do anything”

- Capabilities from day one (or no global root / UID 0 god mode).
- Explicit rights per process, file, and syscall.
- **Better than Linux at:** default least privilege (harder UX, stronger story).

## 4. Cleaner security / IPC story

- Small, checked syscall surface.
- Explicit pipes/channels with clear ownership.
- Optional later: message-passing between isolated servers (microkernel-ish) with a tiny trusted core.
- **Better than Linux at:** a simpler isolation model — only if designed on purpose, not by cloning Linux’s special cases.

## 5. Honesty and testability as a product feature

- Every milestone has QEMU / serial proof; no “complete” without logs.
- **Better than Linux at:** engineering culture for a small OS (not raw runtime features).

## 6. Filesystem *policy* — improve the root tree, do not clone Linux FHS

John’s intent: keep a **simple rooted tree** people can understand (`/`, programs, config, scratch, home later) — **not** a Linux **FHS clone** (`/usr` vs `/usr/local` vs `/var` vs `/lib` history).

- Tiny VFS with strong invariants.
- **Deliberately smaller / clearer layout** than Linux FHS: fewer overlapping directories, fewer “historical accident” paths, documented purpose for every top-level name RustOS ships.
- Policy can be stricter than Linux: e.g. RO system image, explicit writable mounts, no setuid, no world-writable surprises.
- Initrd/defaults should match that RustOS layout (not “copy Debian’s tree”).
- **Better than Linux at:** a saner small FS *story* and layout — **not** throughput, compatibility, or FHS compliance.


## 7. Reliability and operations

- Deterministic boots (same ISO, flags, serial transcript).
- Crash stories that don’t lie (clear panic/backtrace on serial; no silent reset loops).
- Built-in regression gate (“won’t claim boot without green suite”).

## 8. Resource and scheduling policy

- Hard memory budgets per process from the start.
- Simple, predictable scheduler with documented rules.
- Partitioned allocators (kernel vs user-facing); no global heap free-for-all.

## 9. Interface design

- Tiny stable syscall ABI, versioned early (one `SYS_*` table, written compatibility policy).
- No setuid / no ambient authority (pairs with capabilities).
- Explicit device access (capability to a device, not “root can mmap anything”).

## 10. Build and supply chain

- Reproducible nix flake builds; lockfile-pinned toolchain.
- No rustup / no hidden host tools on the blessed path (pure rust-overlay).
- Honest inventory of every `unsafe` use and why.
- **NixOS-like system model (Nix optional):**
  - **Wanted feeling:** declare the machine in a classical config file → build an immutable **generation** → boot it → **rollback** if bad (same habit as NixOS).
  - **Config file:** `configuration.nix`-*style* is the UX target (name/shape); the language may be Nix **or** later TOML/KDL/RON/custom — the model matters more than the evaluator.
  - **Nix the tool:** optional. Fine as **host-only** build glue today (flake, pins). **Guest must not depend on Nix** to run (no nix-daemon, no nixpkgs inside the booted system as a requirement).
  - **Without Nix long-term:** a `rustos-build` (or similar) reads config → writes `generations/N/` (kernel + initrd + manifest hash) + boot menu entries; same declare/build/rollback loop.
  - Prefer **atomic generations + rollback** once disk boot exists. Kernel stays Rust; system *composition* is declarative. Do not reimplement all of nixpkgs.
## 11. Isolation models (longer-term)

- Process = strong boundary (separate page tables; minimize shared mutable kernel globals).
- Optional userspace servers for FS/net later.
- Lightweight invariant asserts in debug builds on every syscall.

## 12. Human / product

- Teaching-first docs that match reality.
- One-machine excellence (“perfect on QEMU + one spare PC”) over “kinda works everywhere.”

## 13. Time and predictability

- Bounded interrupt work — IRQs only wake; heavy work in threads (no “IRQ does everything”).
- Latency budgets — document max time for syscall / context switch in QEMU and measure it in tests.
- No hidden timers — every tick source and sleep path listed in one place.

## 14. Networking (when you get there)

- Userspace network stack behind a tiny kernel NIC driver — smaller trusted core than in-kernel Linux networking.
- Explicit net capability — process can’t talk to the network unless granted.

## 15. Storage and data safety

- Crash-safe tiny log FS (append-only + checkpoint) before a big POSIX FS — safer semantics for a small OS.
- Checksummed blocks by default on the teaching disk image.
- Read-only root + explicit writable mounts (policy Linux often softens for convenience).

## 16. Concurrency and correctness

- Single-writer rules for kernel structures (or explicit locks with “who owns this” comments + debug asserts).
- No global `static mut` without a named owner and a test that races don’t corrupt.
- Syscall fuzzing in QEMU as a first-class tool (random args; must not triple-fault).

## 17. Observability

- Flight recorder — ring buffer of last N syscalls/IRQs/faults, dumpable on panic.
- Structured serial events (`EVENT sched_switch …`) so tests parse machines, not English.
- Per-process accounting (cpu ticks, bytes read/written) from day one of user mode.

## 18. Update and trust

- Signed initrd / measured boot in QEMU first (even a simple HMAC) — trust story kept tiny and mandatory.
- Immutable release artifacts — flake outputs the ISO; “what booted” is a store path hash.

## 19. Developer experience

- One command: `tools/test.sh` = truth; docs never ahead of that.
- ABI freeze policy — breaking syscalls requires a version bump and a migration note.
- “Unsafe budget” — count of `unsafe` blocks; budget only grows with written justification.

## 20. UX of power

- No silent privilege — every privileged op prints once in debug builds (`CAP_USE …`).
- Default deny for new syscalls until explicitly enabled in an allowlist for the process.

## 21. Secure out of the box

Linux can be locked down; defaults are often convenience-first. RustOS can ship **deny-by-default** as the blessed path (e.g. `security.default = "strict"` in a future classical `configuration.nix`).

| Default | Linux-ish habit | RustOS target |
|--------|------------------|---------------|
| Privilege | Root can do almost everything | **No ambient root**; capabilities / explicit grants |
| New process | Inherits a lot | **Minimal rights** until granted |
| Network / devices | Often open if root | **No net/device** without a capability |
| Syscalls | Huge surface | **Small allowlisted ABI**; unknown = deny |
| Writable system | Easy to mutate `/` | **RO root**; write only where declared (fits NixOS-like generations) |
| Memory | Large C attack surface | **Safe Rust by default**; tiny `unsafe` budget |
| Updates | Easy to get wrong | **Signed/measured image** + rollback (with `configuration.nix` generations) |

Concrete OOTB policies:

1. **Default deny syscalls** — process only gets the set it was started with.
2. **No UID 0 god mode** — admin is a capability set, not a user id.
3. **W^X + non-executable stack/heap** everywhere user code runs.
4. **Separate page tables** per process + no accidental shared kernel mutables.
5. **Initrd/system image read-only**; tmpfs for scratch only.
6. **Panic/fault = kill process**, not “hope”; optional kernel halt on unexpected paths in a hardened profile.
7. **`configuration.nix` security profile** — e.g. `security.default = "strict"` enables the above as the only blessed build.

Not claimed yet: not automatically safer than a hardened Linux desktop; not done until M0–M7 are firm and these policies are implemented and proven.


## 22. Daily-driver compatibility of these improvements

Some “better than Linux” defaults would create friction for a future daily driver if treated as absolute forever. Most are fine if they are **profiles with escape hatches**, not unbreakable religion.

### Usually fine for a future daily driver

| Idea | Why it’s OK |
|------|-------------|
| Safe Rust / small `unsafe` budget | Helps a daily driver |
| Reproducible flake + `configuration.nix` | Same as NixOS — *helps* daily use |
| Atomic generations / rollback | Daily-driver gold |
| Observability / flight recorder / tests | Helps reliability |
| W^X, separate page tables | Normal hardening |
| Signed/measured images | Fine if updates stay usable |

### Can hurt daily-driver UX if too rigid

| Idea | Risk later |
|------|------------|
| **No ambient root / capabilities-only** | Broken apps, painful admin, unless there is a clear privileged path |
| **Default-deny syscalls + tiny ABI** | Great for security; **kills compatibility** unless the ABI grows or a compat layer exists |
| **RO root always** | Fine with Nix-style updates; painful if people expect mutable `/usr` like classic Linux |
| **Userspace-only networking** | Possible, but early daily driver may want a boring in-kernel stack first for Wi-Fi/perf |
| **Hard memory budgets / strict scheduler** | Can feel sluggish or kill heavy apps if budgets are naive |
| **“One-machine excellence” only** | Conflicts with “runs on many machines” |
| **Microkernel-ish everything in userspace** | Strong story; more IPC latency and engineering cost for desktop feel |

### Design move (keep the thesis without painting into a corner)

Put sharp edges behind profiles in classical `configuration.nix`, for example:

```nix
security.default = "strict";   # OOTB secure (thesis default)
# or
security.default = "compat";   # daily driver / app-friendly
```

**Strict by default** for the product thesis; **compat profile** when real apps matter. None of the improvements forbid a daily driver; the ones that bite are absolute no-root, tiny frozen ABI, and never-mutable system without a NixOS-like update story.


## 23. NixOS-like without requiring Nix

John’s mental picture: **like NixOS in workflow**, not necessarily **powered by Nix** forever.

| Layer | Intent |
|-------|--------|
| Declarative machine config | Yes — classical `configuration.nix` *feeling* |
| Generations + rollback | Yes |
| Reproducible boot artifacts | Yes |
| Nix language / nix-daemon / nixpkgs **inside the guest** | **No** (guest stays Nix-free) |
| Nix on the **build host** today | Optional convenience (already used for rust-overlay flake) |
| Custom `rustos-build` later | Allowed — same model, different engine |

**Storyboard (Nix-free guest):**

```
configuration.*          # nix-style or other syntax
        │
        ▼
  rustos-build / nix     # host tool (Nix optional)
        │
        ▼
  generations/42/        # kernel + initrd + manifest
  generations/41/        # rollback
        │
        ▼
  boot menu → RustOS gen 42
```

---

## 24. Flatpak capability (sandboxed apps — better than a Linux clone)

**John (product):** RustOS needs **Flatpak capability** — install and run sandboxed desktop apps without becoming a Linux distro.

| Intent | Detail |
|--------|--------|
| Why | Daily-driver apps need isolation; Flatpak is the mental model users know |
| Not | Shipping a Linux userland just to run upstream Flatpak as-is |
| Better than Linux | Sandboxes map onto **RustOS caps + strict/compat**, RO generations, and `/state` — not ambient root + bubblewrap-on-Linux only |
| Near-term | Flatpak-**like** bundles: name/version, confined filesystem, explicit caps, install under `/state` or generation-friendly paths; Deck package UI can list/install them |
| Mid-term | Import **Flatpak/OSTree-shaped** artifacts where practical (metadata, app dirs), still enforced by RustOS policy |
| Long-term | Optional Linux-ABI / compat path only if John opens it — never the default identity of the OS |

**Ties to:** Week 18+ package manager (`DECK-PLAN.md`), M15 starter packages, M12 caps, Deck chrome honesty.

**Non-goals:** nixpkgs-scale mirrors; “every Flathub app tomorrow”; pretending we are Debian/Fedora Flatpak hosts.

---

## What not to chase as “better than Linux”

- More drivers, better laptop support, bigger app ecosystem.
- **Near-term** primary daily-driver replacement for NixOS / Linux desktop (long-term daily-driver *is* the product goal — after M0–M7, disk boot, and soak).
- Outperforming ext4/btrfs on throughput or enterprise features.
- GPU stack, Wi-Fi chipsets, thousands of laptops, running Chrome.

---

## Shortlist to remember

**Safety · auditable size · least privilege · secure OOTB · tiny ABI · reproducible builds · NixOS-like `configuration.nix` · proof-backed milestones · observability · deterministic tests.**

Updated: 2026-12-11 (Grok; kernel bar: better than Linux kernel on chosen dimensions).