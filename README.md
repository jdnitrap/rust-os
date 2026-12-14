# RustOS

**Build a better OS — not another Linux in Rust clothing.**

RustOS is an ambitious operating system written in Rust. We’re building a
system you can actually understand and trust: small enough to audit, strict
about privilege, honest about how the machine is configured, and designed for
a desktop that shows you the truth — generations, security profile, and
capabilities — instead of burying that under a familiar Linux lookalike.

If you’ve ever wanted an OS that feels *yours* — declarative like NixOS, lean
like a research kernel, and aimed at real daily use over time — you’re in the
right place. We start in QEMU, prove everything carefully, then grow toward
metal and a full **Deck** desktop (our own UI direction — not X11 or Wayland).

## Why this exists

Linux is extraordinary — and enormous. RustOS asks a different question:
*what if the default were clarity, least privilege, and a system model you can
hold in your head?*

We’re not cloning distros. We’re building:

- A **compact Rust kernel** you can reason about  
- **Generations** you can roll back — Nix-inspired, Nix-free in the guest  
- **Security profiles and capabilities** that mean something in the UI  
- **Deck** — a control-deck desktop for *this* OS  
- A path to **sandboxed apps** on RustOS terms (Flatpak-like, not a Linux host)

That’s a long road. We’re excited to walk it in the open.

## Where we are

RustOS already boots and runs as a real system under virtualization, with an
early graphical Deck taking shape. There’s a working foundation and a clear
horizon — polished everyday use and broad hardware support are still ahead.
We’d rather show you honest progress than a glossy promise.

## Try it

```bash
git clone https://github.com/jdnitrap/rust-os.git
cd rust-os
nix develop --impure --no-update-lock-file
tools/build.sh
```

Boot the resulting `kernel.iso` in QEMU (see `tools/`) or a VM app like GNOME
Boxes. For graphics and validation details, start with the docs below.

## Learn more

| Topic | Document |
|-------|----------|
| Where the project is headed | [docs/CURRENT.md](docs/CURRENT.md) |
| The design thesis | [docs/IMPROVEMENTS-OVER-LINUX.md](docs/IMPROVEMENTS-OVER-LINUX.md) |
| Deck desktop vision | [docs/desktop_environment.md](docs/desktop_environment.md) |
| Generations & security | [docs/GENERATIONS.md](docs/GENERATIONS.md), [docs/SECURITY-PROFILES.md](docs/SECURITY-PROFILES.md) |
| Running with a display | [docs/GUI-BOOT.md](docs/GUI-BOOT.md) |

## Join in

Curious, critical, or ready to build? See [CONTRIBUTING.md](CONTRIBUTING.md).
Read [docs/CURRENT.md](docs/CURRENT.md) for the latest direction — then pick
something real and make the system better.

---

RustOS isn’t a faster Linux. It’s a chance to build something clearer —
and we’re just getting started.
