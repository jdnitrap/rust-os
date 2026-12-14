# Rust OS — Ideas, Plans & Design Notes (README2)

**Purpose of this file:** Preserve project vision, decisions, and design discussions so nothing is lost if AI sessions (Grok / Claude) or chat history disappear.

**Project name:** Rust OS  
**Location:** `/home/John/github-projects/rustos/rust-os-build`  
**Last captured:** 2026-12-11  

Related files:
- `docs/CURRENT.md` — **read first** (full steam)  
- `docs/STAGES-AND-WEEKS.md` — weeks/stages layout (keep)  
- `docs/desktop_environment.md` — Deck vision (keep)  
- `README.md` — quick start  
- `docs/ROADMAP.md` — phased plan  
- `docs/ARCHITECTURE.md` — architecture (scaffold + notes)  
- `docs/milestones.md` — M0–M19 ladder  
- `STATUS.md` — historical scaffold status  

---

## 1. What Rust OS is (and is not)

### Is
- A **complete operating system ambition** written in **Rust**
- Its **own** OS — modular kernel, then userland, then general-purpose use
- **QEMU-first** development, then spare bare-metal machines later
- Aimed long-term at a **general-purpose OS for everyone** (boot, desktop, apps, hardware, updates)

### Is not
- A Linux clone or “Rust rewrite of Linux”
- Required to match Linux ABI/compatibility (unless we choose that later)
- Finished when the folder scaffold exists — code must **run in QEMU** and pass milestones

**Name decision:** “Rust OS” is the official name (user confirmed).

---

## 2. Why this can be done

- Full Rust OSes already exist (notably **Redox OS**): proof the language and goal are viable.
- Redox (since ~2015) is a real Unix-like microkernel OS with GUI, packages, networking — still not “for everyone on every laptop,” which shows the scale of the goal.
- Redox largely does **not** use LLM-generated contributions; a **two-AI workflow** (Grok directs/reviews, Claude codes) can accelerate *writing* code. It does **not** remove hardware bring-up, correctness, or ecosystem work.

**Honest levels of “done”:**

| Level | Meaning | Rough effort |
|-------|---------|----------------|
| Teaching kernel (M0–M7) | Boot, MM, IRQs, tasks, syscalls, simple FS in QEMU | Weeks–months |
| Usable in VM | Shell, apps, net, install image | Months–years |
| General-purpose for everyone | Broad hardware, desktop, app ecosystem, polish | Multi-year campaign |

---

## 3. Development workflow (do not lose this)

| Role | Job |
|------|-----|
| **You (John)** | Goals, decisions, when to push/publish |
| **Claude** | Implements code in the repo (high volume) |
| **Grok** | Directs Claude, reviews, catches false “done,” preserves plans in docs |

Rules used so far:
- Local git commits OK  
- **No GitHub remote/push** until you explicitly ask  
- Prefer bypass-permissions Claude sessions for long coding runs  
- Review lists go to Claude as `/tmp/...md` briefs; results must be verified (QEMU, eval), not trusted on claim alone  

---

## 4. Kernel structure (as laid out)

Boot init order (conceptually):

```
serial/VGA → GDT → memory (mm) → interrupts/PIC → tasks → syscalls → fs → drivers → enable IRQs
```

| Module | Role |
|--------|------|
| `arch/` | x86_64: GDT, IDT |
| `mm/` | frames, paging, heap |
| `interrupt/` | PIC / IRQs |
| `task/` | scheduling |
| `syscall/` | user↔kernel interface |
| `fs/` | VFS / filesystems |
| `driver/` | virtio and devices |
| `serial.rs` / `vga.rs` | early console |

Philosophy: **modular subsystems**, document every `unsafe`, QEMU-testable pieces.

---

## 5. Filesystem design — Linux model and how to improve

### How Linux does it
Linux uses a **VFS (Virtual File System)**:

```
apps → syscalls → VFS → (ext4/XFS/btrfs/NFS/proc/tmpfs/…) → block layer → drivers
```

Core ideas: superblock, inode, dentry, file object, page cache; many FS types behind one API.

### Strengths to keep
- One API for apps (`open`/`read`/`write`)  
- Pluggable filesystems  
- Pseudo-filesystems (`proc`-like) later  

### Improvements for Rust OS (design goals)
| Linux pain | Rust OS direction |
|------------|-------------------|
| Huge complex VFS | Smaller, clearer VFS first |
| Path-only ambient authority | Later: **capability / handle-based** I/O |
| “Everything is a file” stretched | Files for data; **schemes/channels** for services (Plan 9 / Redox-inspired) optional later |
| C memory unsafety in FS/drivers | Rust; `unsafe` only at hardware edges |
| Support every FS forever | **One solid disk FS** + ramfs first |
| Page-cache complexity | Thin documented cache API — or userspace FS servers later |

### Practical FS build order
1. VFS traits in Rust (`lookup`, `read`, `write`, `create`)  
2. **ramfs** (boot + tests)  
3. **virtio-blk** driver  
4. One persistent FS (simple FAT or custom log/COW)  
5. Syscalls: open/read/write  
6. Later: capabilities, net FS, userspace FS servers  

**Current code reality (do not forget):** `fs/mod.rs` is still largely a **stub** (VFS-shaped placeholders). Real FS is milestone M7 work.

---

## 6. Milestones (Phase 1 teaching kernel)

| ID | Focus |
|----|--------|
| **M0** | Workspace, target, xtask/QEMU scripts, Nix optional |
| **M1** | Bootloader, serial, VGA, panic |
| **M2** | IDT, exceptions, double-fault |
| **M3** | Frame allocator, paging, heap |
| **M4** | PIC, timer, keyboard |
| **M5** | Tasks / yield / scheduler |
| **M6** | Userspace + syscalls |
| **M7** | virtio-blk + FS + file syscalls |

**Rule:** Structure ≠ done. Each milestone needs **QEMU evidence** (serial log), updated in `docs/milestones.md`.

---

## 7. Roadmap phases (summary — full detail in `docs/ROADMAP.md`)

1. **Teaching kernel (M0–M7)** — QEMU vertical slice  
2. **Minimal userland** — ELF, init, shell, coreutils-mini  
3. **Networking** — virtio-net + stack (e.g. smoltcp)  
4. **Bootable image** — USB/UEFI for **spare** hardware only after QEMU is solid  
5. **General-purpose for everyone** — drivers, installer, GUI, apps, updates, docs  

---

## 8. Bare metal / test machines

- **Now:** QEMU / VM only  
- **Later:** bootable USB/ISO, spare disk/machine  
- Do **not** claim installable on arbitrary PCs until real drivers exist beyond virtio  

---

## 9. Inspiration (not targets to copy)

- **Unix tradition:** processes, files, syscalls, user/kernel split (inspiration for growth story)  
- **Redox:** proof a full Rust OS can exist; microkernel + schemes; active through 2026 — *not* our clone target  
- **Plan 9 / capabilities:** optional ideas for cleaner resource access than path-only  

Avoid repeatedly framing Rust OS as “Linux.” Linux is one historical analogy for ambition/scale, not the identity of this project.

---

## 10. AI-assisted development notes

- Faster at scaffolds, modules, docs, bulk implementation  
- Still need human/AI **review**, QEMU proof, and honesty about stubs  
- Two AIs ≠ automatic win over Redox; different process (more codegen, must guard quality)  
- If sessions are lost: **this file + ROADMAP + ARCHITECTURE** are the continuity pack  

---

## 11. Repo / publishing

- Local path: `/home/John/github-projects/rustos/rust-os-build`  
- As of capture: **local git only**, no GitHub remote unless user requests  
- When publishing: create `jdnitrap/rust-os` (or chosen name) only on explicit ask  

---

## 12. Open decisions (fill in later)

- [ ] Microkernel vs monolithic (or hybrid) long-term  
- [ ] POSIX compatibility depth vs clean-room API  
- [ ] GUI stack (none / minimal / Wayland-like later)  
- [ ] Package format  
- [ ] First disk FS choice (FAT vs custom)  
- [ ] Official versioning / release tags  

---

## 13. One-line mission

**Build Rust OS: a real, general-purpose operating system in Rust — QEMU-first, own design, aimed eventually at everyone — without losing the plan when the chat ends.**
