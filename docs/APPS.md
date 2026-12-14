# RustOS Deck Applications Reference

Detailed documentation for each application in RustOS Deck v0.1.

---

## System Applications

### Status / System Monitor

**Launch:** `fg status` (GUI window) or `status` (kernel shell)

Shows real-time system state:

| Metric | Meaning |
|--------|---------|
| CPU Total | Average CPU utilization (0-100%) |
| Core X | Per-core usage (useful for multi-core systems) |
| Memory | RAM used / total (percentage filled) |
| Available | Free RAM immediately usable |
| Disk I/O | Read/write bandwidth in bytes/sec |
| Network | Upload/download bandwidth |
| Uptime | System running time in seconds |
| Tasks | Number of live processes |

**Capability Chips:** Shows focused process's allowed/restricted operations.

---

### System Configuration

**Launch:** `fg config`

Manage system settings:

- **Generation:** Immutable snapshots of system configuration
  - View current active generation
  - List available generations (rollback targets)
  - Switch to previous generation (requires reboot)
  
- **Theme:** Toggle dark/light mode across all UI
  - Dark (Nix snowflake blue) — default
  - Light (high contrast)
  
- **Security Profile:**
  - `compat` — Programs get all capabilities by default
  - `strict` — Programs get minimal capabilities (must grant explicitly)

- **Rebuild:** Create new generation with updated config

---

### Terminal

**Launch:** `fg sh` (or start directly on boot)

Full shell with:

- **Commands:** `ls`, `cat`, `echo`, `cp`, `mv`, `rm`, `mkdir`, `cd`, `pwd`, `ps`, `kill`, `ping`, `ifconfig`
- **I/O Redirection:** `>`, `<`, `>>`, `|` (pipe)
- **Background:** `cmd &` (run in background), `fg`, `bg`, `jobs`
- **History:** Arrow keys to browse command history
- **Variables:** `VAR=value` syntax
- **Globbing:** `*`, `?`, `[...]` patterns

#### Built-in Commands

- `help` — Show available commands
- `exit` — Leave shell
- `cd <path>` — Change directory
- `pwd` — Print working directory
- `export VAR=value` — Set environment variable
- `set` — Show all variables

---

### File Manager

**Launch:** `fg files`

Browse and inspect the filesystem:

- **Navigation:**
  - Double-click folder to enter
  - Back button to go up
  - Current path shown in title bar

- **File Info:**
  - Name, size, modification time
  - **Green badge:** File is writable
  - **Grey badge:** File is read-only
  - Right-click for menu (if supported)

- **Preview:**
  - Text files shown in preview pane
  - Syntax highlighting for code files
  - Hex dump for binary files

#### Mounted Filesystems

Visible paths:
- `/` — Root filesystem (read-only initrd)
- `/home` — User files (tmpfs, lost on reboot)
- `/state` — Persistent storage (tmpfs, survives reboot if disk backed)
- `/tmp` — Temporary files (always ephemeral)
- `/mnt/disk` — Optional FAT32 disk (if `-blockdev` passed to QEMU)

---

### Text Editor

**Launch:** `fg editor`

Edit text files with syntax highlighting:

#### Features

- **Syntax highlighting** for Rust, shell, Markdown, plain text
- **Line numbers** on left
- **Find (Ctrl+F):**
  - Type search term
  - Yellow highlight for matches
  - Arrow keys to navigate
  - Esc to close

- **Find & Replace (Ctrl+H):**
  - Two text fields: find and replace
  - Replace one or all occurrences

- **Undo (Ctrl+Z)** / **Redo (Ctrl+Shift+Z)**

- **Save (Ctrl+S):**
  - Asterisk (*) in title bar if unsaved
  - Confirmation dialog before overwriting

#### Supported Languages

| Extension | Language |
|-----------|----------|
| `.rs` | Rust |
| `.sh` | Shell script |
| `.md` | Markdown |
| `.txt` | Plain text |

---

### Network Monitor

**Launch:** `fg netmon`

Real-time network statistics:

- **Interfaces:** List of active network devices (eth0, lo, etc.)
- **Bandwidth:** Upload and download bytes/second
- **Active Connections:** TCP and UDP sockets (remote IP, port, state)
- **DNS Queries:** Recent DNS lookups (domain → IP)
- **Traffic Graph:** 10-minute bandwidth history (if implemented)

#### Network Operations (Require `net` Capability)

- Creating sockets
- Sending/receiving packets
- DNS lookups
- TCP/UDP connections
- Network interface configuration

---

### System Logs Viewer

**Launch:** `fg logs`

View kernel and application logs:

- **Kernel Logs (dmesg):**
  - System boot messages
  - Hardware detection results
  - Capability denials
  - Performance warnings

- **Application Logs:**
  - Per-process output
  - Timestamped entries
  - Filterable by level (INFO, WARN, ERROR)

- **Real-time Tail:**
  - New entries appear as they're logged
  - Automatically scroll to latest

#### Log Levels

- `[INFO]` — Informational
- `[WARN]` — Warning
- `[ERROR]` — Error
- `[DEBUG]` — Debug-level details
- `[CRIT]` — Critical system issue

---

### Clipboard Manager

**Launch:** `fg clipboard`

Browse copy/paste history:

- **Recent Items:** Grid showing last 100 clipboard entries
- **Preview:** Click item to see full contents
- **Restore:** Click to restore to clipboard
- **Clear History:** Delete all stored items
- **Search:** Filter by keyword

Automatically tracks all copy/paste operations:

```
Ctrl+C → item added to history
Ctrl+V → paste from history
```

---

### Screenshot Tool

**Launch:** `fg screenshot`

Capture screen to file:

- **Full Screen:** Capture entire display
- **Region:** Click and drag to select area
- **Delay:** Wait N seconds before capture (for setup)
- **Save Location:** `~/screenshots/` by default

Screenshots are PNG format with timestamp in filename.

---

## Developer Tools

### Debugger GUI

**Launch:** `fg debugger`

Basic debugging for user programs:

- **Load Binary:** Select executable to debug
- **Disassembly:** View assembly instructions
- **Breakpoints:** Click line number to set/clear
- **Registers:** View CPU register state
- **Memory:** Inspect memory at address
- **Step:** Step into, step over, step out
- **Continue:** Run until next breakpoint

#### Keyboard Shortcuts

- `F5` — Continue
- `F10` — Step over
- `F11` — Step into
- `Shift+F11` — Step out

---

### Build GUI

**Launch:** `fg build`

Compile and run build commands:

- **Command:** Text field with build command (default: `cargo build --release`)
- **Run:** Execute command
- **Output:** Colored live output (errors in red, warnings in yellow)
- **Stop:** Interrupt running build
- **Clear:** Clear output

---

### Markdown Viewer

**Launch:** `fg markdown <file>`

Render Markdown to formatted output:

- **Headers:** Different sizes for H1-H6
- **Lists:** Bullet and numbered lists
- **Code Blocks:** Monospace with syntax highlighting
- **Links:** Underlined and clickable
- **Tables:** Rendered as ASCII tables
- **Images:** Loaded from filesystem if available

---

## Package Manager

**Launch:** `fg pkgmgr`

Install and manage software packages:

- **Browse:** List available packages
- **Install:** Download and extract package
- **Dependencies:** Automatically install required packages
- **Uninstall:** Remove package (with dependent warning)
- **Update:** Check for newer versions

#### Package Metadata

- **Name/Version:** Package identifier
- **Kind:** `system` (privileged), `user` (normal), `flatpak-like` (sandboxed)
- **Capabilities:** Required/sandbox permissions
- **Size:** Installed size in KiB

---

## SSH Server

**Launch:** `fg sshd` (or background with `sshd &`)

Remote shell access:

```bash
ssh user@10.0.2.15
```

Default port: `22`

Supports:
- Key-based authentication (`~/.ssh/authorized_keys`)
- Shell access
- Command execution
- Proper exit codes

---

## Browser

**Launch:** `fg browser [url]`

Minimal HTML renderer for local documentation:

- **Supported Tags:** `<p>`, `<div>`, `<h1-h6>`, `<a>`, `<img>`, `<code>`, `<pre>`, `<ul>`, `<ol>`, `<li>`
- **Styling:** Basic CSS (font-size, color, background)
- **Links:** Clickable, underlined
- **Navigation:** Back/forward buttons, URL bar
- **History:** Browse previously visited pages

#### Loading Local Files

```bash
browser file:///path/to/index.html
browser /home/user/docs/readme.html
```

---

## Command-Line Utilities

### grep

Pattern matching and searching:

```bash
grep "pattern" file.txt
grep -r "pattern" /directory
grep -n "pattern" file  # Show line numbers
grep -i "pattern" file  # Case-insensitive
```

### sed

Stream editor for text transformation:

```bash
sed 's/old/new/' file.txt          # First match per line
sed 's/old/new/g' file.txt         # All matches
sed '10,20d' file.txt               # Delete lines 10-20
sed '1,5p' file.txt                 # Print lines 1-5 (with duplicates)
```

### awk

Text processing and data extraction:

```bash
awk '{print $1}' file.txt           # Print first column
awk 'NR > 10' file.txt              # Skip first 10 lines
awk 'END {print NR}' file.txt      # Count lines
awk '{sum += $1} END {print sum}' nums.txt  # Sum column
```

---

## Troubleshooting

### "Permission Denied" Running Application

The process lacks a required capability. Check:

```bash
> ps  # View capabilities of running processes
```

If needed, grant capability when launching:

```bash
> fg -c net,fs myapp
```

### Application Crashed / Exited

Check kernel logs:

```bash
> dmesg | tail
```

Look for segmentation faults or capability denials.

### Slow Performance

Check CPU/memory usage:

```bash
> fg status  # View real-time metrics
```

If memory full, kill large processes:

```bash
> ps  # Find memory-intensive process
> kill <pid>
```

---

## Tips & Tricks

1. **Command History:** Arrow up/down in shell to browse recent commands
2. **Pipe to grep:** `ls | grep pattern` to filter output
3. **Redirect to file:** `cmd > output.txt` to save output
4. **Background jobs:** `cmd &` to run in background, `fg` to bring to foreground
5. **Search logs:** `dmesg | grep keyword` to find specific messages

---

**All applications in RustOS Deck are freestanding (not Linux clones) and built entirely in Rust.**
