# RustOS desktop environment — “Deck”

**Status:** **active product vision** under John’s **full-steam** direction. Keep this document.  
**Schedule:** [`STAGES-AND-WEEKS.md`](STAGES-AND-WEEKS.md) (Week 8 = Deck shell; Weeks 3–7 = GPU/input/wm; Weeks 9–14 = apps).  
**As-built (2026-12):** VirtIO-GPU + raster + winmgr + Deck + core apps landed largely under `kernel/src/os/` (`gpu`, `raster`, `winmgr`, `deck`, `filemgr`, …). That is the full-steam implementation path.  
**Target architecture (still the north star):** prefer moving UI toward **userspace** over time so the trusted kernel stays smaller; generations + caps remain visible in the chrome. Kernel keeps framebuffer/GPU/input drivers.

Concept mockup (identity — gen / caps / status deck):

![RustOS Deck concept](rustos-deck-concept.jpg)

---

## Name / feel

**Deck** (working name; also “Panel”) — one always-visible strip + tiled or floating panes. Calm, dense, readable. Dark default, one accent. Feels like a **control deck for a generation**, not a consumer app store.

## Core idea

The desktop **exposes the OS model** instead of hiding it:

| Always visible | Why |
|----------------|-----|
| **Generation # + name** | You’re never unsure what you booted |
| **Profile** (strict / compat) | Security is ambient UI, not buried in Settings |
| **Caps of focused app** | Click an app → see `fs` `net` `log` chips; missing cap = greyed action, not silent fail |
| **Sync / dirty** | “home dirty · sync in 3s” so the write window is honest |
| **Net / disk one-liners** | Same facts as `status`, presented clearly |

Denial toast example: `[CAP] deny dmesg needs=log` → optional one-click “run with log” (intersect-only; no sudo theater).

## Layout (v1 in QEMU)

1. **Top bar (Deck)** — host · gen · profile · clock · net · power  
2. **Main area** — 1–4 tiles (terminal first-class; editor; files; status)  
3. **Launcher** — packages from **this generation only** (no global “all apps on earth”); later also **Flatpak-like** sandboxed apps from `/state` (Flatpak capability — not a Linux Flatpak host; see `IMPROVEMENTS-OVER-LINUX.md` §24)  
4. **No nested start-menu archaeology** — search + pinned from `configuration.rustos`

## Apps (tiny set)

- **Term** — the RustOS shell (history / line editing as shell-feel matures)
- **Files** — layout policy visible: `/home` RW, `/etc` RO badges
- **Editor** — plain text
- **Status** — GUI `status` / `dmesg` (`log` gated like today)
- **Config** — view/diff generation; “rebuild + reboot into N” as a first-class action (host-assisted in QEMU at first)

## Tech shape (fits this stack)

- **Userspace only** — compositor + apps; kernel does not run UI or models
- **QEMU first:** VirtIO-GPU / simple framebuffer + VirtIO-input
- **Custom toolkit** (immediate-mode or tiny retained) — no Electron; no full GTK/Qt port day one
- **IPC:** messages + capabilities; GUI apps are ordinary processes under strict/compat
- **Generations:** e.g. `gui = true` / package list; rollback = different DE/apps, same `/home`

## What we deliberately avoid

- Full Wayland-everything in year one
- App-store infinite scroll
- Transparency / blur arms race
- GNOME/KDE familiarity for its own sake
- AI assistant living in the panel or in the kernel
- Putting UI code in ring 0

## Personality

**NixOS-style generations + capability chips + a ship’s status board**, with a first-class terminal. Distinct from mainstream Linux desktops because **rollback and least privilege are the wallpaper**, not footnotes.

## Why this design (rationale)

- Status deck makes generations / strict / sync **ambient**, matching VALIDATION and FEELS-REAL honesty.
- Terminal-first tiles match QEMU / serial / shell-feel reality.
- Cap chips make the existing kernel capability model visible.
- RO/RW badges reinforce layout policy (`/bin` `/etc` RO, `/home` `/state` RW).
- Tiny app set protects auditable size and “not a Linux clone.”

## When / how (updated)

**Opened:** full steam (John). Week 8+ implements Deck; continue Weeks 17–40 per `STAGES-AND-WEEKS.md`.  
Keep serial as debug console. Align UI chrome with generations / profile / caps from this doc as apps mature.  
Milestones **M17/M18** track the same work on the long ladder (`milestones.md`).

## Related docs

- `CURRENT.md` — active direction
- `STAGES-AND-WEEKS.md` / `WEEK15-SUMMARY.md` — week campaign
- `FEELS-REAL.md` — QEMU text-OS bar (still required underneath)
- `IMPROVEMENTS-OVER-LINUX.md` — thesis (least privilege, generations, honesty)
- `milestones.md` — M17/M18
- `LAYOUT.md` — filesystem policy the Files app should show
