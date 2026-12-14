# RustOS — gaps and open questions

Things that are **under-planned** or only lightly named, relative to the long-term goal: a **bootable daily-driver** OS.  
This is not a milestone list. Schedule stays in [`milestones.md`](milestones.md); philosophy in [`IMPROVEMENTS-OVER-LINUX.md`](IMPROVEMENTS-OVER-LINUX.md).

---

## Already thought through (baseline)

## Strategy lock (John)

**QEMU daily-driver first.** Defer real hardware / spare-PC USB bring-up until the OS feels usable day-to-day under QEMU (shell, FS/dirs/persist, processes, enough net via VirtIO, trusted tests). Then M8 metal. Avoid disk wipe risk until that bar is met.


- Kernel ladder **M0–M7** + proposed **M8–M19**
- Improvements / “better than Linux” + daily-driver product goal
- NixOS-*feeling* `configuration.*`-style generations with **Nix optional / guest Nix-free**
- Secure OOTB (**strict**) vs **compat** profiles
- Dual-AI roles; Claude free rein; **no commit/push** without John’s OK (unless he waives for a stretch)
- QEMU proof culture (`tools/test.sh`, [`VALIDATION.md`](VALIDATION.md))
- Early hardware intuition: spare PC, USB boot, USB–serial preferred; don’t wipe disks
- **Full steam (2026-12-13):** Deck/GUI weeks authorized alongside firm-ground — [`CURRENT.md`](CURRENT.md), [`STAGES-AND-WEEKS.md`](STAGES-AND-WEEKS.md)

---

## Under-planned gaps

| Gap | Why it matters | Suggested next step |
|-----|----------------|---------------------|
| **Checkpoint cadence** | Free rein + rare commits = large loss risk | John authorizes a commit on green suite and/or each evening |
| **Exact daily-driver bar** | “Replace NixOS” is vague for M13/M14 | One-page MVP checklist (≤10 bullets) when nearer M13 |
| **Golden spare machine** | M8+ needs a chosen target | Name the spare PC before first USB boot |
| **Data / backup policy** | Avoid bricking Zenbook or wiping disks | Written rule: USB-only first; never install over primary disk without explicit OK |
| **Multi-user / accounts** | Daily drivers usually need identity | Decide: single-operator forever vs users/auth milestone later |
| **Time & locale** | RTC, timezone, NTP | Add when net exists (after M10) or earlier if RTC-only |
| **Audio** | Common daily-driver expectation | Explicit defer until after M14 bar is set — or add a later M |
| **Power management** | Lid/sleep/battery on laptops | Plan before primary-laptop (M14); spare desktop can wait |
| **Installer UX** | Flash-and-pray vs guided install | Safety-first installer notes before any real disk partitioning |
| **Update channel** | How generations reach the spare PC | USB sneakernet first; net update after M10/M11 |
| **App strategy** | Port tools vs Linux compat vs write all | Decide before M15 grows; keep “starter set” small |
| **Licensing** | Publishing / contributors | Pick MIT/Apache-2.0/GPL etc. and state in README |
| **Security threat model** | Who secure-OOTB defends against | Short note: casual mistakes vs network attacker vs hostile user |
| **Claude session hygiene** | Context burn, degraded sessions | Fresh session when quality drops; `/resume` only when useful |
| **CI** | All proof is local today | Optional GitHub Actions running `tools/test.sh` later |
| **Upstream / `unsafe` policy** | Crate and unsafe growth | Track unsafe budget (see improvements); justify new deps |

---

## Named on the roadmap but still future-hard

These are **not forgotten** — they are hard and correctly late:

- Real hardware variety, Wi-Fi (M16+); GPU/GUI **opened early** under full steam (track in `STAGES-AND-WEEKS.md` / M17–M18)
- Primary daily driver replacing NixOS (M14)
- Wide package ecosystems (explicit non-goal for M15)

---

## Highest-leverage process additions

1. **Commit rhythm** — authorize a checkpoint when Claude reports a green suite, or on a fixed cadence while free rein runs.
2. **Pick a spare PC** before opening serious M8 work.
3. **Daily-driver MVP page** (≤10 bullets) before calling M13 done.
4. **License line** in README.
5. **Installer / disk-safety rules** before any non-USB or partitioning work.

---

## Roles reminder

| Who | Role |
|-----|------|
| **John** | Goals, authorize commit/push, hardware ownership, open milestones |
| **Claude** | Code, build, QEMU/tests, own decisions under free rein |
| **Grok** | Review, briefs when asked, keep docs/rails honest |

---

Updated: 2026-12-11 (Grok; from discussion with John).


## Root tree layout (John)

RustOS uses a **simple rooted directory tree** for clarity. Goal is to **improve on Linux’s FHS mess**, not to clone `/usr`/`/var`/`/lib` history. Define a small documented top-level set (programs, config, scratch, data) when packing initrd/defaults; revisit under VFS mounts / RO root work.
