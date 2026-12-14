# RustOS Deck v0.1 - User Guide

Welcome to **RustOS Deck**, a transparent, capability-based operating system built entirely in Rust. This guide covers everything you need to get started using the system.

---

## Table of Contents

1. [Getting Started](#getting-started)
2. [The Kernel Shell](#the-kernel-shell)
3. [System Status & Transparency](#system-status--transparency)
4. [Core Applications](#core-applications)
5. [System Configuration](#system-configuration)
6. [Troubleshooting](#troubleshooting)
7. [Keyboard Shortcuts](#keyboard-shortcuts)
8. [Security & Capabilities](#security--capabilities)

---

## Getting Started

### Boot

RustOS Deck boots in QEMU with:

```bash
qemu-system-x86_64 -smp 2 -m 256M -kernel kernel.iso -enable-kvm
```

You'll see startup messages ending with:

```
[READY] rustos generation dev profile compat -- type 'help' (kernel shell) or 'fg sh' (user shell)
>
```

### First Steps

1. **View system status:**
   ```
   > status
   ```
   This displays generation, profile, uptime, memory, tasks, and network status.

2. **Start the user shell:**
   ```
   > fg sh
   ```
   The user shell gives you a traditional command-line interface.

3. **List files:**
   ```
   > ls /
   ```

4. **Get help:**
   ```
   > help
   ```

---

## The Kernel Shell

The kernel shell is the initial command prompt you see on boot. It offers low-level diagnostics and system control:

### Available Commands

#### System Information
- `status` — Full system status report (generation, capabilities, resources)
- `uptime` — System uptime in seconds
- `ticks` — Internal timer ticks
- `mem` — Detailed memory layout (kernel, heap, frames)
- `dmesg` — Kernel diagnostic messages
- `events` — Recorded kernel events (page faults, capabilities denied)

#### Process Management
- `ps` — List running processes with PID, state, capabilities
- `spawn <prog>` — Start a kernel thread (privileged)
- `fg <prog>` — Run a user program in foreground
- `yield` — Yield CPU to next process

#### Filesystem
- `ls <path>` — List directory contents
- `cat <file>` — Display file contents
- `mkdir <path>` — Create directory
- `rm <file>` — Delete file
- `df` — Disk space usage

#### Networking
- `ifconfig` — Show network interfaces
- `ping <host>` — Ping (ICMP echo) if caps permit
- `nslookup <domain>` — DNS lookup

#### Capabilities & Security
- `caps [net,fs,spawn,signal,sync,log,power,mount]` — Set capabilities for next program
- `capsh` — Show current process capabilities

#### Diagnostic & Testing
- `panic` — Trigger kernel panic (for testing)
- `int3` — Breakpoint interrupt
- `div0` — Divide by zero (tests exception handling)
- `doubleframe` — Double free (tests allocator)
- `stackov` — Stack overflow (tests guard pages)

#### System Control
- `poweroff` — Shut down
- `reboot` — Reboot
- `smpstress` — Multi-core stress test (if SMP enabled)

---

## System Status & Transparency

One of RustOS Deck's core philosophies is **transparency**. The system shows exactly what resources are being used and what operations are allowed.

### Viewing System State

**Command:** `status`

Displays:
- **Host/Generation/Profile:** Current system configuration (e.g., "generation dev, profile strict")
- **Uptime:** System running time
- **Memory:** Total, used, free (heap and frames)
- **Tasks:** Live tasks and total slots
- **IRQ Counts:** Interrupt frequency (timer, keyboard, serial, other)
- **Network:** Interface status and assigned IPs
- **Disk:** Storage device and mounted filesystems
- **Events:** Recent system events (autosync results, failures)

### Capability Tracking

Every process has an explicit capability set. If a process tries an operation it's not permitted, the denial is logged:

```
[CAP] deny pid=5 prog=client syscall=50 needs=net
```

This means: Process 5 (client) tried a network syscall (50) but lacks the `net` capability.

Capabilities are:
- `net` — Network I/O
- `fs` — File read/write
- `spawn` — Fork/exec processes
- `signal` — Send signals to processes
- `sync` — Write to persistent disk
- `log` — Read kernel logs
- `power` — Power off/reboot
- `mount` — Mount/unmount filesystems

---

## Core Applications

### System Status App

**Command:** `fg status`

Displays real-time system metrics in a window (GUI mode):
- CPU usage per core
- Memory breakdown (used/available/total)
- Disk I/O rates
- Network bandwidth
- Capabilities of focused process

### Terminal

**Command:** `fg sh`

Full-featured shell with:
- Command history
- Redirection (`>`, `<`, `>>`, `|`)
- Job control (`&` for background, `fg`, `bg`)
- Variable assignment (`VAR=value`)
- Pipes and filters

### File Manager

**Command:** `fg files`

Browse filesystem with:
- Directory navigation (double-click folders)
- File preview (text and binary)
- Read-only/read-write badges (green for writable, grey for read-only)
- File properties (size, modification time)

### Editor

**Command:** `fg editor`

Text editor with:
- Syntax highlighting (Rust, shell, markdown)
- Find/replace (Ctrl+F, Ctrl+H)
- Undo/redo (Ctrl+Z, Ctrl+Shift+Z)
- Save indicator (asterisk * in title)

### Configuration

**Command:** `fg config`

Manage system configuration:
- View current generation
- List available generations (rollback targets)
- Switch theme (dark/light)
- Set security profile (strict/compat)
- Rebuild and reboot into new generation

### Network Monitor

**Command:** `fg netmon`

Real-time network statistics:
- Interface bandwidth (upload/download)
- Active connections (TCP/UDP)
- DNS queries
- Packet counts

### System Monitor

**Command:** `fg sysmon`

Low-level performance dashboard:
- Per-core CPU utilization
- Memory metrics with per-core breakdown
- Disk and network I/O
- Running task count

---

## System Configuration

### Profiles

RustOS Deck runs in one of two security profiles:

#### `compat` (Compatible)
- Programs get all capabilities by default
- More permissive, easier to run untrusted code
- Used for compatibility with existing workflows

#### `strict` (Strict)
- Programs get minimal capabilities by default (`fs spawn signal`)
- Requires explicitly granting capabilities
- More secure, enforces least-privilege

Switch the profile in the **Config** app.

### Generations

RustOS Deck uses **NixOS-inspired generations** for system configuration management:
- Each generation is an immutable snapshot of the system
- Change settings → rebuild generates a new generation
- Reboot into any previous generation to roll back
- Inspect diffs between generations

---

## Troubleshooting

### System Hangs

If the system appears unresponsive:

1. Press Ctrl+C to interrupt (kernel shell) or Ctrl+Q (user shell)
2. Check `ps` to see if a rogue process is consuming CPU
3. Use `kill <pid>` to terminate (if caps permit)
4. Reboot with `reboot` or Ctrl+Alt+Delete

### Out of Memory

If you see "heap exhausted":

1. Check `mem` to see heap usage
2. Kill memory-hungry processes: `ps` then `kill <pid>`
3. Run `gc` if available (memory compaction)
4. Increase `-m` in QEMU if testing

### No Network

If ping/DNS fails:

1. Check interfaces: `ifconfig`
2. Verify process has `net` capability: `ps`
3. If denied, grant capability: `fg -c net ping 8.8.8.8`
4. Check kernel logs: `dmesg | grep -i net`

### File Permissions

If a file appears as read-only (grey badge):

- The filesystem was mounted read-only (check `mounts`)
- The process lacks `fs` write capability
- In **strict** mode, non-system processes are `fs` read-only by default

---

## Keyboard Shortcuts

### System
- `Ctrl+Alt+L` — Lock screen (if GUI)
- `Alt+F4` — Close window
- `Ctrl+Alt+Delete` — Reboot

### Window Manager
- `Alt+Tab` — Next window
- `Alt+Shift+Tab` — Previous window
- `Ctrl+N` — New terminal
- `Ctrl+Q` — Quit app
- `Ctrl+W` — Close window

### Editor
- `Ctrl+S` — Save
- `Ctrl+Z` — Undo
- `Ctrl+Shift+Z` — Redo
- `Ctrl+F` — Find
- `Ctrl+H` — Find & Replace

### Shell
- `Ctrl+C` — Interrupt
- `Ctrl+D` — End of file (exit shell)
- `Up/Down` — Command history
- `Ctrl+R` — Reverse search

---

## Security & Capabilities

### Understanding Capabilities

Capabilities are Unix-like but explicit and mandatory:

- **Without a capability**, an operation is denied and logged
- **With a capability**, an operation is allowed
- **Capabilities are inherited** but can only be dropped (via `setcaps`)
- **No ambient authority:** there is no "root"; each operation requires explicit permission

### Example: Restrict a Network Client

```bash
> fg -c spawn client
```

This runs `client` with only `spawn` capability. If `client` tries:
- To open a network socket → **DENIED** (needs `net`)
- To fork a child → **ALLOWED** (has `spawn`)
- To read a file → **ALLOWED** (all processes can read; `fs` is for write)

### Viewing Denials

Check recent capability denials in the **Status** app or via:

```
> events
```

Each event shows the process, syscall number, and required capability.

---

## Advanced Topics

### Multi-Core Support

RustOS Deck supports multi-core systems (tested with `-smp 2` and `-smp 4` in QEMU):

- Each CPU has its own scheduler queue
- Load balancing automatically distributes tasks
- Shared kernel data structures are protected with spinlocks
- TLB shootdown IPI ensures cache coherency

Stress test multi-core with:

```
> smpstress
```

### Persistent Storage

The system supports both RAM-based and persistent filesystems:

- `/` — Initrd (read-only)
- `/home` — tmpfs (read-write, but lost on reboot)
- `/state` — tmpfs (read-write, persistent with disk if configured)
- `/mnt/disk` — Optional FAT32 disk (if `-blockdev` passed to QEMU)

### SSH Access

If SSH server is enabled:

```bash
ssh -i ~/.ssh/id_rsa rustos@10.0.2.15
```

(Default SSH port: 22, default user: `rustos`)

---

## Getting Help

### In-System Help

```
> help
```

Shows all available kernel shell commands.

```
> help <command>
```

Shows help for a specific command (if available).

### Online Resources

- **Build docs:** See `docs/` directory in source
- **Kernel design:** `docs/ARCHITECTURE.md`
- **Capability system:** `docs/CAPABILITIES.md`
- **Build/test:** `BUILD.md`

---

## What's Next?

This is **RustOS Deck v0.1** — a stable, feature-complete OS with full GUI, multi-core support, and transparency-first design.

Future versions may include:

- Graphical bootloader with generation selector
- Advanced debugging tools (memory profiler, CPU profiler)
- Audio support
- Full USB support
- Advanced filesystem features (snapshots, compression)

Enjoy exploring RustOS Deck!

---

**RustOS is built with Rust, freestanding (no Linux clone), and open-source.**
