# Stages and weeks layout (keep this structure)

**Status:** canonical schedule for the **full-steam** campaign after the QEMU firm-ground base.  
**Detail snapshot:** `WEEK15-SUMMARY.md` (end of week 15).  
**Direction:** [`CURRENT.md`](CURRENT.md).

John authorized continuing this weeks layout while also keeping firm-ground / multi-core / big-RAM quality.

---

## Stage A — Firm QEMU kernel (pre-week / foundation)

Already largely proven in QEMU (see `VALIDATION.md`): boot, MM, IRQs, tasks, userspace, virtio blk/net, generations, caps, higher-half, FAT mounts, SMP stage 1–3 groundwork.

This stage is **not discarded**; leftovers stay on the firm-ground list.

---

## Stage B — Infrastructure weeks (Weeks 1–7)

| Week | Theme | In tree (approx.) |
|------|--------|-------------------|
| **1–2** | SMP synchronization, per-CPU CURRENT, LAPIC | `spin.rs`, `smp.rs`, sched/IRQ work |
| **3** | VirtIO-GPU foundation | `gpu.rs` |
| **4** | Software rasterizer + bitmap font | `raster.rs` |
| **5** | Input event system | `input.rs` |
| **6** | Window manager + renderer | `winmgr.rs`, `render.rs` |
| **7** | GUI toolkit (widgets) + render loop | `widgets.rs` |

---

## Stage C — Deck desktop (Week 8)

| Week | Theme |
|------|--------|
| **8** | Deck shell — branded desktop (taskbar, wallpaper, window chrome) — `deck.rs` |

Product vision (gen/caps/status identity): [`desktop_environment.md`](desktop_environment.md).  
As-built note: current Deck stack lives largely under `kernel/src/os/` (full-steam choice); long-term may move more to userspace.

---

## Stage D — Core apps (Weeks 9–14)

| Week | App |
|------|-----|
| **9** | File Manager — `filemgr.rs` |
| **10** | Text Editor — `editor.rs` |
| **11** | Terminal Emulator — `terminal.rs` |
| **12** | System Monitor — `sysmon.rs` |
| **13** | Settings — `settings.rs` |
| **14** | Browser stub — `browser.rs` (+ seven core apps complete) |

---

## Stage E — Polish & extend (Weeks 15–40)

| Weeks | Focus |
|-------|--------|
| **15** | Polish & performance summary (`WEEK15-SUMMARY.md`) |
| **16** | File I/O + browser fixes (landed) |
| **17–20** | Extended features (file I/O depth, network in GUI, clipboard, …) |
| **21–30** | Performance, advanced GUI |
| **31–40** | Hardening, docs, production polish |

Exact tickets inside 17–40 may shift; **keep the week numbering** when committing (`Week N: …`).

---

## Parallel (not a separate week number)

- Full `-smp 2` / `-smp 4` suite + soak before claiming SMP-safe  
- FAT crash-safety / open-file flush  
- Audit budget honesty after GUI growth  
- Metal / USB-probe only when John opens it (`USB-PROBE.md`)  

---

## Commit message convention

Prefer: `Week N: <short theme>` so history stays navigable (already used on `main`).
