# RustOS root tree (not an FHS clone)

Goal (IMPROVEMENTS §6): a **small, documented, rooted tree**. Every top-level name has one purpose; there is no
`/usr` vs `/usr/local` vs `/var` vs `/lib` vs `/sbin` history. Linux compatibility is a *profile* (M12 `compat`), not the base layout.

| path | purpose | mutable? | persisted? | source |
|------|---------|----------|------------|--------|
| `/bin` | **every** executable (system + starter packages); static ELF, one flat dir | no (read-only system image) | part of the image | initrd / generation |
| `/etc` | system configuration, generated from the machine config (`configuration.*`) | no (RO) | part of the image | initrd / generation |
| `/home` | user data (one subdir per user later) | yes | **yes** (`sync`) | tmpfs overlay → disk |
| `/state` | mutable *system* state: logs, package/generation metadata, caches that must survive reboot | yes | **yes** | tmpfs overlay → disk |
| `/tmp` | scratch; always empty after boot | yes | **never** | tmpfs |
| `/dev` *(planned)* | device access as capabilities (M12) | – | – | kernel |
| `/sys` *(planned)* | live kernel introspection (tasks, mem, irq counters) | read-only | – | kernel |

Rules
- **One place per kind of thing.** Programs: `/bin`. Config: `/etc`. User data: `/home`. System state: `/state`. Scratch: `/tmp`.
- **Read-only system.** `/bin` and `/etc` cannot be written at run time (they come from the booted generation; changing them means
  building a new generation — IMPROVEMENTS §10/§21). Writes elsewhere go to the tmpfs overlay; only `/home` and `/state` are persisted.
- **No setuid, no world-writable surprises**, no hidden dotfile directories required by the base system.
- **Paths are plain**: components separated by `/`, `.`/`..` resolved in the kernel (`vfs::normalize`), per-process cwd.
- Anything an application wants beyond this goes under its own name inside `/home` or `/state`, never in a new top-level directory.

Compat profile (later): symlinks such as `/usr/bin → /bin` can be added *only* by the `compat` security profile for foreign binaries.
