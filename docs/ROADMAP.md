# Rust OS Roadmap

**Mission:** Build **Rust OS** — a complete, general-purpose operating system written in Rust, for everyone eventually. Own design (not a Linux clone). QEMU-first; bare metal later.

**Current direction (2026-12-13):** **Full steam ahead** — foundation **and** Deck/GUI weeks in parallel. Start at [`CURRENT.md`](CURRENT.md) and [`STAGES-AND-WEEKS.md`](STAGES-AND-WEEKS.md). Keep this phased roadmap; checkboxes below are the long ladder (many Phase 1–3 items are already done in QEMU — see `VALIDATION.md`).

**Continuity:** `CURRENT.md`, `STAGES-AND-WEEKS.md`, `desktop_environment.md`, `README2.md`, `ARCHITECTURE.md`, `milestones.md`. Older `STATUS.md` is historical.

**Last updated:** 2026-12-13  

---

## Guiding principles

1. **General-purpose end state** — boot, desktop/apps path, hardware, updates, docs normal people can use.  
2. **Own OS** — Unix-inspired *ideas* OK; identity is Rust OS.  
3. **Prove in QEMU** before claiming milestones or bare-metal readiness.  
4. **Structure ≠ done** — stubs and docs don’t count without serial/QEMU evidence.  
5. **Safety** — Rust everywhere practical; document every `unsafe`.  
6. **Small then grow** — one clear VFS + one disk FS before a zoo of filesystems.  

---

## Phase 0 — Continuity & tooling (ongoing)

- [x] Repo layout under `/home/John/github-projects/rustos/rust-os-build`  
- [x] Local git history  
- [x] `README2.md` idea vault  
- [x] Architecture + milestones docs  
- [ ] Reliable nightly + `x86_64-unknown-none` toolchain (rustup or lean Nix)  
- [ ] Documented one-command QEMU run that always works  
- [ ] GitHub remote only when owner requests  

---

## Phase 1 — Teaching kernel vertical slice (M0–M7)

**Goal:** All major kernel subsystems exist and **demo in QEMU**.

| Milestone | Focus | Exit criteria |
|-----------|--------|----------------|
| **M0** | Workspace, target, xtask/scripts | `cargo`/`xtask` builds kernel |
| **M1** | Boot, serial, VGA, panic | Serial shows banner; panic path works |
| **M2** | GDT/IDT, exceptions, double-fault | Breakpoint/fault visible on serial |
| **M3** | Frames, paging, heap | `Box`/`Vec` demo on heap |
| **M4** | PIC, timer, keyboard | Ticks + key echo on serial |
| **M5** | Tasks / scheduler | Two+ tasks interleave on serial |
| **M6** | Ring 3 + syscalls | Userspace print via syscall |
| **M7** | virtio-blk + VFS + FS | open/read/write against ramfs and/or disk FS |

**FS plan inside Phase 1 (see README2 §5):**
1. VFS traits  
2. ramfs  
3. virtio-blk  
4. One persistent FS  
5. File syscalls  

**Status discipline:** Update `docs/milestones.md` with command + serial snippet per completed milestone.

---

## Phase 2 — Minimal userland

**Goal:** Real programs run on Rust OS.

- [ ] ELF loader  
- [ ] `init` process  
- [ ] Spawn/exec model (or explicit spawn API)  
- [ ] Minimal shell  
- [ ] Core utilities in Rust (ls, cat, echo, …)  
- [ ] stdin/stdout tied to console  
- [ ] Simple package or static bundling of userland into image  

---

## Phase 3 — Networking & richer I/O

- [ ] virtio-net  
- [ ] TCP/IP stack (e.g. smoltcp) or thin custom stack  
- [ ] DNS / DHCP as appropriate  
- [ ] Sockets API (or scheme-based equivalent)  
- [ ] Optional: userspace network services  

---

## Phase 4 — Storage & filesystem maturity

- [ ] Production-minded disk FS (journaling or COW — choose explicitly)  
- [ ] Page/block cache with documented rules  
- [ ] Multiple mounts / simple namespaces  
- [ ] Explore **capability-based** file access (not only global paths)  
- [ ] Optional Plan-9-like **schemes** for services vs overloading “everything is a file”  

---

## Phase 5 — Bootable images & spare hardware

**Only after Phase 1–2 are solid in QEMU.**

- [ ] UEFI boot path producing flashable image  
- [ ] USB/ISO installer story for **spare** machines/disks  
- [ ] Real keyboard/display/storage drivers beyond virtio  
- [ ] Hardware compatibility list (what was tested)  
- [ ] Recovery / don’t-wipe-wrong-disk warnings in docs  

---

## Phase 6 — Toward “for everyone” (general purpose)

Long campaign — track honestly:

- [ ] Broader hardware support  
- [x] GUI path opened — Deck + core apps (Weeks 3–16); continue 17–40 (`STAGES-AND-WEEKS.md`, `desktop_environment.md`)  
- [ ] App ecosystem (native and/or ports) — starter apps exist; grow carefully  
- [ ] Installer + updates that don’t brick  
- [x] Security defaults (capabilities / strict|compat) — deepen further  
- [ ] Documentation for non-experts  
- [ ] Stable releases and versioning  

**Benchmark of ambition (not a clone target):** Redox OS shows a full Rust OS can exist and still take years to approach “everyone.” Rust OS aims at the same *class* of outcome on its own terms.

---

## Phase 7 — Stretch / research (optional forks)

- [x] SMP started (SpinLock, APs, per-CPU/LAPIC) — soak/`-smp 2` full suite still required before “SMP-safe”  
- [ ] aarch64 / RISC-V ports  
- [ ] Microkernel split vs monolithic hybrid  
- [ ] Formal-ish invariants around `unsafe` boundaries  
- [ ] Self-hosting (build Rust OS on Rust OS)  

---

## Suggested near-term order (next actions)

1. Fix toolchain; prove **M1** in QEMU (serial log).  
2. Implement **M2→M7** for real (no stub-only “complete”).  
3. Freeze Phase 1 demo; tag `v0.1.0-qemu` locally.  
4. Start Phase 2 userland.  
5. Create GitHub repo **only when owner says push**.  

---

## Decision log (append-only)

| Date | Decision |
|------|----------|
| 2026-12-11 | Official name: **Rust OS** |
| 2026-12-11 | Not a Linux clone; Unix-inspired growth OK |
| 2026-12-11 | End goal: general-purpose OS for everyone |
| 2026-12-11 | QEMU first; bare metal later on spare machines |
| 2026-12-11 | FS: VFS + ramfs + one disk FS; improve on Linux via simplicity, Rust safety, later capabilities/schemes |
| 2026-12-11 | Dev workflow: Claude codes, Grok directs/reviews; no push until asked |
| 2026-12-11 | Continuity docs: `README2.md` + this roadmap |

*(Append new rows here whenever a decision is made.)*
