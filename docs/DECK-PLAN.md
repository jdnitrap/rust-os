# RustOS Deck: Complete 40-Week Aggressive Implementation Plan

**Goal:** Ship a complete, branded daily-driver GUI OS in QEMU with multi-core support, transparency-first design, and full feature set.

**Scope:** SMP stage 3 (foundation) + Deck desktop environment + all apps + system tools

**Timeline:** 35–40 weeks continuous, aggressive development

---

## 📋 Final Feature Scope

### Foundation (SMP Stage 3)
- Per-CPU CURRENT task pointer
- LAPIC timer (each CPU gets its own)
- TLB shootdown IPI
- Multi-core task scheduling + load balancing
- Full `-smp 2 / -smp 4` test suite validation

### Deck GUI Shell
- Top bar: generation, profile, clock, net status, power, theme toggle
- Tiled/stacking window manager
- App launcher
- Window switcher + focus management
- Cellwork design system (dark/light themes)

### Core Apps
- **Terminal** — shell with multi-tab, history, colors
- **Files** — file manager with RO/RW badges, preview
- **Status** — system info (caps, profile, net, activity graph, logs)
- **Editor** — text editor with syntax highlighting, linting
- **Config** — view/diff generations, rebuild + reboot UI
- **Calendar** — date/time display
- **Settings** — preferences, theme toggle, keyboard shortcuts
- **System Monitor** — real-time CPU/memory/IO graph

### Developer Tools
- **Debugger GUI** — breakpoints, step execution
- **Build GUI** — run cargo/make, see output visually
- **Markdown Viewer** — render markdown, rst, plain text
- **Search Tool** — full-text search, regex support

### System Tools
- **Network Monitor** — bandwidth, connections, DNS queries
- **System Logs Viewer** — kernel logs, app logs, dmesg
- **Screenshot Tool** — capture screen, save to file
- **Clipboard Manager** — copy/paste history
- **Package Manager** — install/uninstall programs from repos
- **SSH Server** — remote access for development workflow

### CLI Tools
- grep, sed, awk (Rust implementations)
- make wrapper
- cc compiler wrapper

### Additional Features
- Web browser (minimal HTML renderer + text mode)
- Boot menu GUI (generation selector)
- Network GUI (wifi/ethernet setup)
- Rich CLI utilities
- Documentation/Help system (built-in man pages, tutorials)
- Window manager keyboard shortcuts (documented)
- Activity/performance graphs
- Capability chips (show what app can do)
- Sync status indicator
- Multi-core verified working

---

## 🏗️ Architecture Overview

### Rendering Stack
- **Display:** VirtIO-GPU (2D scan-out mode)
- **Framebuffer:** Linear RGBA8888 in guest memory
- **Rasterizer:** Custom software rasterizer (Rust, no deps)
- **Font:** DejaVu Sans Mono bitmaps (cell-based grid)
- **Compositing:** Z-order based, no alpha blending day 1

### Input Handling
- **Keyboard:** PS/2 (already working)
- **Mouse:** VirtIO-input device (absolute position + buttons)
- **Event Queue:** IRQ-driven ring buffer

### GUI Toolkit
- **Paradigm:** Immediate-mode GUI
- **Widgets:** Button, TextBox, Panel, Label, Icon, Slider, Chart, Tree
- **Layout:** Grid-based (matches Cellwork monospace cells)
- **Themes:** Dark (default) + Light (via toggle)
- **Interaction:** Click, hover, text input, keyboard focus

### Window Manager
- **Strategy:** Tiling + stacking (can switch)
- **Default:** 3-pane tiled
- **Windows:** User processes, spawned by shell/launcher
- **IPC:** Unix pipes, shared framebuffer through QEMU
- **Decoration:** Minimal titlebars (name + close button)

### Design System (Cellwork)
```
Night theme (default):
  --bg-deep: #06080d
  --bg: #0a0d15
  --bg-raised: #10141f
  --fg: #d3cfc3
  --fg-strong: #f6f2e6
  --accent: #7ebae4 (Nix light blue)
  --accent-fill: #5277c3 (Nix dark blue)
  --green: #8dd28a
  --red: #ff7468
  --yellow: #f0b950
  --cyan: #6fd2c6
  --purple: #b9a0f5
```

---

## ⏱️ Detailed 40-Week Timeline

### PHASE 0: SMP Foundation (Weeks 1–3)

#### Week 1: Per-CPU CURRENT + Architecture Setup

**Days 1–2: Investigation**
- Read x86 GS register docs (Thread-Local Storage via GS base)
- Review current CURRENT implementation in sched.rs
- Design per-CPU data structure layout
- Plan GS base initialization on each CPU

**Days 3–4: Per-CPU Storage**
- Create per-CPU data array: `[CurrentTask; MAX_CPUS]`
- Implement `cpu_id()` accessor using CPUID (already in smp.rs)
- Write `get_current_cpu()` and `set_current_cpu()` functions
- Test that each CPU reads/writes its own CURRENT

**Day 5: Testing + Commit**
- Verify `-smp 2` test suite still passes
- Each CPU correctly returns different CURRENT
- Commit: "Per-CPU CURRENT task pointer implementation"

**Deliverable:** Each CPU has its own CURRENT, test suite passes

---

#### Week 2: LAPIC Timer + Interrupt Routing

**Days 1–2: LAPIC Timer Setup**
- Read LAPIC spec (register addresses, timer mode)
- Implement `lapic_timer_init()` in ap_entry() for each CPU
- Set timer to fire at 100 Hz (same as PIT, 10ms intervals)
- Configure timer interrupt vector (use 32, same as PIT)

**Days 3–4: Interrupt Handling**
- Modify `irq_handler()` to handle vector 32 from both PIT and LAPIC
- Each CPU processes its own LAPIC timer IRQ
- Increment shared TICKS counter (already atomic)
- Handle potential race when both PIT and LAPIC fire

**Day 5: Testing + Validation**
- Run `-smp 2` kernel test (sleep test should work)
- Verify timer fires on both CPUs independently
- Check no timer crashes under load
- Commit: "LAPIC timer per-CPU initialization and interrupt routing"

**Deliverable:** Each CPU has working LAPIC timer, test suite passes

---

#### Week 3: TLB Shootdown IPI + Load Balancing + Full Validation

**Days 1–2: TLB Shootdown IPI**
- Implement `tlb_shootdown_ipi()` function
- After paging change (unmap/perm change), notify other CPUs
- Each CPU invalidates its TLB for changed addresses
- Use existing `send_ipi()` infrastructure from smp.rs

**Days 3: Per-CPU Run Queue + Load Balancing**
- Create per-CPU scheduler run queue
- Implement task migration (move ready task to idle CPU)
- Balance load across CPUs (simple: steal from busiest)
- Ensure no deadlock in scheduler under multi-core

**Day 4: Stress Testing**
- Run fork bomb under `-smp 2 / -smp 4`
- Verify no crashes, deadlocks, data corruption
- Check all CPUs are actually processing work (no one idle while others busy)

**Day 5: Full Validation + Commit**
- Run complete `-smp 2` and `-smp 4` test suite
- SMP stage 2 → Stage 3 upgrade (APs now run user tasks, not just kernel jobs)
- Extended soak test (fork/pipe/file/net under multi-core)
- Commit: "SMP stage 3: per-CPU tasks, LAPIC timer, TLB IPI, load balancing"

**Deliverable:** ✅ **Multi-core kernel fully operational, all cores can run user tasks**

---

### PHASE 1: Display Foundation (Weeks 4–5)

#### Week 4: VirtIO-GPU Driver

**Days 1–2: VirtIO-GPU Spec + Device Discovery**
- Read VirtIO-GPU spec (2D scan-out mode)
- Implement VirtIO device discovery (PCI)
- Allocate command queue, response queue
- Map MMIO registers

**Days 3–4: Framebuffer Mapping**
- Request framebuffer from device (RESOURCE_CREATE_2D)
- Map framebuffer memory into kernel address space
- Set resolution (e.g., 1024×768) and pixel format (RGBA8888)
- Implement framebuffer flush (RESOURCE_FLUSH) to update display

**Day 5: Testing + Commit**
- Display colored rectangles on QEMU monitor
- Test basic write pattern (should see on screen)
- Commit: "VirtIO-GPU driver: 2D scan-out mode, framebuffer mapping"

**Deliverable:** Pixels on screen, can write RGBA colors directly

---

#### Week 5: Software Rasterizer + Font Engine

**Days 1–2: Rasterizer Primitives**
- Implement line drawing (Bresenham)
- Implement filled rectangle
- Implement circle/arc (optional, can skip day 1)
- Implement pixel blending (simple: opaque + 50% alpha for anti-alias)

**Days 3: Font Engine**
- Bake DejaVu Sans Mono into monospace bitmap font
- Create font atlases for small sizes (10px, 12px, 14px)
- Implement glyph lookup by character code
- Implement text rendering (render glyphs at position)

**Day 4: UTF-8 Support + Cellwork Colors**
- Support UTF-8 text input
- Measure text width (for layout)
- Integrate Cellwork color tokens (define as Rust constants)
- Test rendering colored text in Cellwork palette

**Day 5: Testing + Commit**
- Display "RustOS Deck" title + status text in Cellwork colors
- Verify font quality on QEMU
- Test various text sizes and colors
- Commit: "Software rasterizer + font engine + Cellwork integration"

**Deliverable:** ✅ **Can render colored text on screen in Deck design system**

---

### PHASE 2: Input + Window Manager (Weeks 6–7)

#### Week 6: Input Handling

**Days 1–2: VirtIO-Input Driver**
- Implement VirtIO-input device discovery
- Handle mouse events (absolute position, button press/release)
- Handle keyboard events (key press/release, repeat)
- Build input event queue (IRQ-driven)

**Days 3: Keyboard Event Processing**
- Map PS/2 scancodes to ASCII + modifiers (Shift, Ctrl, Alt)
- Build text input buffer (handle backspace, arrows)
- Implement keyboard focus (which window gets input?)

**Day 4: Mouse Event Processing**
- Track mouse position (cursor)
- Detect click (button press + release on same location)
- Detect hover (position changes)
- Detect drag (button held while moving)

**Day 5: Testing + Commit**
- Verify keyboard input works (type text, see it appear)
- Verify mouse click location is accurate
- Test keyboard modifiers (Shift, Ctrl)
- Commit: "VirtIO-input driver: keyboard + mouse event handling"

**Deliverable:** Input events working, can click and type

---

#### Week 7: Window Manager + Tiling Layout

**Days 1–2: Window Struct + Data Structures**
- Define Window struct (title, bounds, z-order, app PID, state)
- Implement window creation/destruction
- Track window list in z-order

**Days 3: Tiling Layout Engine**
- Implement 3-pane tiling (left/center/right or top/middle/bottom)
- Calculate window positions based on screen size
- Handle window resizing (dragging edge to resize pane)
- Implement pane switching (which pane is focused)

**Day 4: Window Decoration + Focus**
- Draw title bar on each window (name + close button)
- Draw focus indicator (highlight focused window)
- Implement close button click detection
- Handle window close (destroy window, reflow layout)

**Day 5: Testing + Commit**
- Open 3 windows, see tiled layout
- Click to focus different windows
- Click close button to close window
- Test reflow when window closes
- Commit: "Window manager: tiling layout, decoration, focus management"

**Deliverable:** ✅ **Windows tile side-by-side, can interact with them**

---

### PHASE 3: GUI Toolkit (Weeks 8–9)

#### Week 8: Widget Framework + Basic Widgets

**Days 1–2: Immediate-Mode Widget Trait**
- Define Widget trait (render(&mut fb, rect) + handle_input(&mut state, event))
- Implement state management (mutable struct that persists between frames)
- Create UI context (tracks hot/active widget, event dispatch)

**Days 3: Button + Label Widgets**
- Button (render on hover/press, click detection)
- Label (render text at position)
- Icon widget (render icon glyph)
- Test: clickable buttons change color

**Day 4: Panel + Container Widgets**
- Panel (container with border/background)
- Group (layout children in grid)
- Scroll area (render scrollbar, handle scroll events)

**Day 5: Testing + Commit**
- Build a simple form with buttons + labels
- Test button click detection
- Verify hover states render correctly
- Commit: "GUI toolkit: immediate-mode widgets (button, label, panel)"

**Deliverable:** Can build simple interactive UIs

---

#### Week 9: Layout Engine + Text Input Widget

**Days 1–2: Grid-Based Layout Engine**
- Implement grid layout (position children in cells)
- Match Cellwork monospace grid (1ch width, 1 line-height height)
- Support cell spanning (widget takes multiple cells)
- Support alignment (left/center/right, top/middle/bottom)

**Days 3: TextBox Widget**
- Render text field with border
- Render text cursor (blinking)
- Handle text input (accumulate characters)
- Handle selection (Shift+arrow to select text)
- Handle copy/paste (Ctrl+C/V)

**Day 4: Compose Widgets into Dialogs**
- Create simple dialogs (OK/Cancel buttons + text field)
- Build forms (multiple inputs + submit button)
- Test keyboard focus navigation (Tab to next widget)

**Day 5: Testing + Commit**
- Build multi-widget UI
- Test text input, selection, copy
- Test keyboard navigation
- Commit: "GUI toolkit: layout engine, text input widget, dialog composition"

**Deliverable:** ✅ **Can build complex interactive UIs from widgets**

---

### PHASE 4: Deck Shell + Terminal (Weeks 10–11)

#### Week 10: Deck Shell Core

**Days 1–2: Top Bar UI**
- Render top bar (height: 1 line)
- Show: "RustOS Deck" logo | GEN 2 | STRICT | HH:MM | 📡 | 🔋 87% | 🔙
- Implement real-time updates (clock, net status, battery)
- Make theme toggle button (click to switch dark/light)

**Days 3: App Launcher**
- Read available programs from filesystem
- Build launcher panel (grid of app icons + names)
- Handle app icon click → spawn process
- Implement search (type to filter apps)

**Day 4: Window List + Switcher**
- Show window list in top bar or sidebar
- Click window name to focus/raise
- Show indicator for active window
- Handle window close in list

**Day 5: Main Event Loop + Render Loop**
- Event loop: (read input → dispatch to focused widget → render frame → repeat)
- Render loop: (render top bar → render all windows → render mouse cursor → flush to framebuffer)
- Target 30 FPS (100ms per frame, leave 50ms for work)
- Commit: "Deck shell: top bar, launcher, window switcher, main event loop"

**Deliverable:** Desktop shell with working launcher and window management

---

#### Week 11: Terminal Window App

**Days 1–2: Terminal Widget**
- Spawn kernel shell process (fork + exec)
- Pipe I/O to shell (stdin/stdout/stderr)
- Render terminal output (text, colors, scrollback)
- Implement scrollbar (show position in scrollback)

**Days 3: Terminal Input + Output**
- Capture keyboard input → send to shell stdin
- Read shell stdout → render to terminal buffer
- Support color codes (ANSI escape codes: bold, colors)
- Support scrollback (Up arrow shows older output)

**Day 4: Multi-Tab Terminal (optional, can simplify)**
- Allow multiple terminal tabs in one window
- Switch tabs with mouse click or Ctrl+Tab
- Each tab has independent shell session

**Day 5: Testing + Commit**
- Run shell commands in terminal window (ls, cat, echo, etc.)
- Verify output renders correctly
- Test scrollback
- Commit: "Terminal app: shell subprocess, I/O handling, multi-tab, scrollback"

**Deliverable:** ✅ **Can run shell inside GUI window, fully interactive**

---

### PHASE 5: Core Apps (Weeks 12–14)

#### Week 12: Files + Status Apps

**Days 1–2: Files App**
- Implement directory listing (read dir, show files)
- Render file icon + name + size + modification date
- Show RO/RW badges (grey for read-only, green for writable)
- Implement navigation (double-click folder → enter, back button)

**Days 3: File Preview**
- Click file → show content preview (for text files)
- Implement syntax highlighting for code files (Rust, shell, markdown)
- Show hex dump for binary files

**Day 4: Status App**
- Display `status` output (generation, profile, uptime, capabilities)
- Show "Focused App" section with capability chips
  - fs chip (blue): "Read:/etc (ro), Read/Write:/home (rw)"
  - net chip (cyan): "Egress only · eth0 · 10.0.0.16"
  - log chip (green): "Local only · /var/log/ship-control.log"
- Real-time update (refresh every 1s)

**Day 5: Activity Graph in Status**
- Plot CPU/memory/IO usage over time (10-minute window)
- Update graph every 100ms
- Show current/min/max values
- Commit: "Files + Status apps: directory navigation, capability chips, activity graph"

**Deliverable:** Can browse files and see system status

---

#### Week 13: Editor App

**Days 1–2: Text Editor Core**
- Open/edit/save files
- Text buffer management (insert/delete characters)
- Line numbering on left side
- Scroll with mouse wheel or arrow keys

**Days 3: Syntax Highlighting**
- Implement simple syntax highlighting for Rust, shell, markdown
- Keywords → blue, strings → green, comments → grey
- Detect language from file extension

**Days 4: Editor Features**
- Find/Replace (Ctrl+F, Ctrl+H)
- Undo/Redo (Ctrl+Z, Ctrl+Shift+Z)
- Save indicator (show "*" in title if modified)
- Confirmation on close if unsaved

**Day 5: Testing + Commit**
- Edit and save files
- Verify syntax highlighting works
- Test undo/redo
- Commit: "Editor app: text editing, syntax highlighting, find/replace, undo/redo"

**Deliverable:** Can edit and save text files in GUI

---

#### Week 14: Calculator + Settings Apps

**Days 1–2: Calculator App**
- Number buttons (0–9)
- Operations (+, −, ×, ÷)
- Decimal point, equals
- Clear button
- Display (show current input + result)

**Days 3: Settings App**
- Theme toggle (dark/light Cellwork)
- Keyboard shortcuts reference (help)
- Font size selector (10px, 12px, 14px)
- Display brightness (if applicable)
- Language selector (future-proofing)

**Day 4: Calendar App**
- Show current date/month/year
- Display calendar grid (highlight today)
- Previous/next month buttons
- Show weekday abbreviations

**Day 5: Testing + Commit**
- Test calculator (basic arithmetic)
- Verify settings apply immediately
- Check calendar display
- Commit: "Calculator, Settings, Calendar apps"

**Deliverable:** Additional utility apps working

---

### PHASE 6: Developer Tools + System Tools (Weeks 15–17)

#### Week 15: Debugger GUI + Build/Compile GUI

**Days 1–2: Debugger GUI**
- Load program binary
- Display disassembly / source code
- Implement breakpoint setting (click line number)
- Show registers, memory at current instruction

**Days 3: Debugger Stepping**
- Step over (F10) / step into (F11) / continue (F5)
- Show stack trace (function call chain)
- Inspect variables (hover over variable name)

**Day 4: Build GUI**
- Text field for build command (default: "cargo build --release")
- Run button → execute command
- Show live output in text area
- Color output (errors in red, warnings in yellow)

**Day 5: Testing + Commit**
- Load simple Rust program in debugger
- Set breakpoint, step through
- Run build command, see output
- Commit: "Debugger GUI: breakpoints, stepping, disassembly. Build GUI: live output"

**Deliverable:** Can debug and compile from GUI

---

#### Week 16: Markdown Viewer + Search Tool

**Days 1–2: Markdown Viewer**
- Parse markdown syntax (bold, italic, headers, lists, code blocks)
- Render nicely formatted output
- Support syntax highlighting in code blocks
- Navigate with arrow keys / mouse wheel

**Days 3: Search Tool**
- Text field for search query
- Checkbox for regex mode
- Search button or live search as typing
- Display results (file path + line + matching text)
- Click result → open file in editor at that line

**Day 4: Search Improvements**
- Full-text search across all files in directory
- Exclude certain paths (.git, /tmp, etc.)
- Show number of results
- Sort by relevance / date modified

**Day 5: Testing + Commit**
- View markdown files nicely
- Search for text, verify results
- Test regex patterns
- Commit: "Markdown viewer + search tool"

**Deliverable:** Can read documentation and find files

---

#### Week 17: Network Monitor + System Logs Viewer

**Days 1–2: Network Monitor**
- Show active network interfaces (eth0, lo, etc.)
- Display bandwidth usage (upload/download in real-time)
- Plot bandwidth over time (10-minute window)
- Show active connections (TCP, UDP)

**Days 3: DNS Queries**
- Show recent DNS queries (domain name → IP)
- Show resolver status (10.0.2.3 for QEMU)

**Day 4: System Logs Viewer**
- Display kernel logs (dmesg)
- Show application logs (from various processes)
- Filter by log level (INFO, WARN, ERROR)
- Real-time update (tail -f behavior)

**Day 5: Testing + Commit**
- Verify network traffic shows real data
- Trigger DNS queries, see them logged
- Run programs that generate logs, verify display
- Commit: "Network monitor + system logs viewer"

**Deliverable:** ✅ **Can see network activity and system logs (transparency)**

---

### PHASE 7: Package Manager + SSH + Additional Tools (Weeks 18–19)

#### Week 18: Package Manager (+ Flatpak capability path)

**Product:** generation-friendly packages under RustOS layout (`/state`, not FHS `/usr`). Also start **Flatpak capability** — sandboxed app bundles that feel like Flatpak without cloning Linux Flatpak hosts (see `IMPROVEMENTS-OVER-LINUX.md` §24).

**Days 1–2: Package Registry**
- Define package format (name, version, dependencies, install script)
- Extend format with **sandbox / caps metadata** (Flatpak-like: confined paths, required caps)
- Build simple package repo (file list in `/packages` or `/state/packages`)
- Implement package listing (show available packages)
- Implement package query (show details for a package)
- Mark package *kind*: `system` | `user` | `flatpak-like` (honest labels)

**Days 3: Install Workflow**
- Download package (from `/packages` repo)
- Run install script (extract files, set permissions)
- Track installed packages under `/state` (mutable); never pretend RO generation `/bin` is apt
- Handle dependencies (install required packages first)
- For flatpak-like: install into a sandboxed app dir; record caps in metadata

**Day 4: Uninstall Workflow**
- Uninstall package (remove files, run cleanup script)
- Handle dependents (warn if other packages depend on this)

**Day 5: GUI Integration**
- Package browser UI (list packages, search, install button)
- Show installed/available status + kind (including Flatpak-like)
- Display package details (version, dependencies, description, sandbox/caps)
- Commit: "Package manager: install/uninstall, dependency resolution, Flatpak-like path"

**Deliverable:** Can install new programs; Flatpak capability is designed and at least stubbed/partially working — not a Linux Flatpak clone

---

#### Week 19: SSH Server + Clipboard Manager + Screenshot Tool

**Days 1–2: SSH Server**
- Minimal SSH implementation (just shell access, no SFTP yet)
- Key authentication (read ~/.ssh/authorized_keys)
- Spawn shell on SSH connection
- Pipe I/O over SSH

**Days 3: Clipboard Manager**
- Track copy/paste history (last 100 items)
- Display history in grid (most recent first)
- Click to restore previous copy
- Clear history button

**Day 4: Screenshot Tool**
- Capture entire screen (Ctrl+Print or menu button)
- Save to ~/screenshots/ with timestamp
- Show preview of captured image
- Toast notification: "Screenshot saved"

**Day 5: Testing + Commit**
- SSH into RustOS from host, run shell commands
- Test clipboard history
- Take screenshots, verify saved
- Commit: "SSH server + clipboard manager + screenshot tool"

**Deliverable:** Remote access + system utilities working

---

### PHASE 8: CLI Tools + Rich Utilities (Weeks 20–21)

#### Week 20: grep, sed, awk Implementation

**Days 1–2: grep (Rust implementation)**
- Basic pattern matching (literal strings)
- Regular expressions (Rust regex crate)
- Line numbers (-n flag)
- Recursive search (-r flag)
- Color output for matches

**Days 3: sed (Stream Editor)**
- Substitution (s/pattern/replacement/)
- Delete lines (d)
- Append/insert lines (a, i)
- Multiple addresses/ranges

**Day 4: awk**
- Field splitting
- Pattern-action rules
- Built-in variables (NR, NF, FS, RS, OFS, ORS)
- Expressions and string functions

**Day 5: Testing + Commit**
- Test grep with files, pipes
- Use sed for text transformation
- Run awk scripts on data
- Commit: "Rich CLI tools: grep, sed, awk"

**Deliverable:** Powerful text processing tools available

---

#### Week 21: Web Browser (Minimal HTML Renderer)

**Days 1–2: HTML Parser**
- Simple HTML parser (not full spec, just enough for basic docs)
- Understand tags: p, div, h1-h6, a, img, code, pre, ul, ol, li
- Ignore unknown tags
- Parse attributes (href, src, etc.)

**Days 3: Rendering Engine**
- Render text nodes (using font engine)
- Render block elements (divs, paragraphs)
- Implement links (clickable, hover effect)
- Support images (render from files)

**Day 4: Navigation + Styling**
- Click link → navigate to new URL/file
- Basic CSS support (font-size, color, background)
- Implement back/forward buttons
- Show URL bar

**Day 5: Testing + Commit**
- Load local HTML files from filesystem
- Navigate between pages
- Click links
- View markdown rendered as HTML
- Commit: "Web browser: HTML parser, rendering engine, navigation"

**Deliverable:** ✅ **Can browse local documentation and simple HTML**

---

### PHASE 9: Boot Menu + Network GUI + Documentation (Weeks 22–24)

#### Week 22: Boot Menu GUI + Network GUI

**Days 1–2: Boot Menu GUI**
- Display at startup (before Deck shell)
- List available generations with descriptions
- Show current default (highlighted)
- Click to select generation, press Enter to boot
- Implement timeout (boot default after 5s)

**Days 3: Network GUI**
- Interface configuration UI
- Show current IP, gateway, DNS
- Interface enabler (enable/disable eth0, lo)
- DHCP vs static IP toggle
- DNS server configuration

**Day 4: Wireless Setup**
- Scan available wifi networks
- Show signal strength
- Prompt for password
- Connect to selected network

**Day 5: Testing + Commit**
- Verify boot menu displays and works
- Change network settings via GUI
- Verify settings persist after reboot
- Commit: "Boot menu GUI + network configuration GUI"

**Deliverable:** System configuration accessible via GUI

---

#### Week 23: Documentation/Help System

**Days 1–2: Help System Core**
- Build help database (embedded or on disk)
- Topics: "Getting Started", "Apps", "Keyboard Shortcuts", "Settings", "Troubleshooting"
- Implement help viewer (search + browse)
- Link between topics (clickable cross-references)

**Days 3: Keyboard Shortcuts Reference**
- Document all Deck shortcuts
- Show quick reference card (Ctrl+? to toggle)
- Organize by category (window, text, system)

**Day 4: Tutorials**
- "First Steps" tutorial (how to open apps, files, run commands)
- "Using the Shell" (pipe, redirect, run scripts)
- "Edit and Save Files" (create file, edit, save)
- Interactive tutorials (walk user through tasks)

**Day 5: Testing + Commit**
- Access help system from various places
- Search help topics
- Follow tutorials
- Verify shortcuts documented accurately
- Commit: "Documentation/Help system: topics, shortcuts, tutorials"

**Deliverable:** ✅ **Self-teaching OS (users can learn from built-in help)**

---

#### Week 24: Window Manager Keyboard Shortcuts + Polish

**Days 1–2: Keyboard Shortcut Implementation**
- Window management shortcuts:
  - Alt+Tab: next window
  - Alt+Shift+Tab: previous window
  - Ctrl+N: new terminal
  - Ctrl+Q: quit app
  - Ctrl+W: close window
  - Alt+1-3: switch to pane 1/2/3
- Editor shortcuts: Ctrl+S save, Ctrl+Z undo, Ctrl+F find
- System shortcuts: Ctrl+Alt+L lock, Alt+F4 close window

**Days 3: Shortcut Documentation**
- Visible shortcut hints (next to buttons)
- Shortcut legend in help system
- Show shortcuts in menu bars

**Day 4: Customizable Shortcuts**
- Settings app to rebind shortcuts
- Save to config file
- Reload on restart

**Day 5: Testing + Commit**
- Test all major shortcuts
- Verify customization works
- Keyboard-only navigation possible (no mouse needed)
- Commit: "Window manager keyboard shortcuts + customization"

**Deliverable:** ✅ **GUI is fully keyboard-navigable**

---

### PHASE 10: Final Integration + Cellwork Polish (Weeks 25–27)

#### Week 25: Cellwork Design System Complete Integration

**Days 1–2: Color Audit**
- Verify all UI uses Cellwork tokens, not hardcoded colors
- Check contrast ratios (target 4.5:1 on all text)
- Apply consistent spacing (use cell grid)

**Days 3: Light Theme Polish**
- Test light theme on all apps
- Fix readability issues in light theme
- Adjust colors for accessibility in light mode

**Day 4: Typography Polish**
- Ensure consistent font sizes (10px, 12px, 14px only)
- Align text to grid (start at cell boundaries)
- Fix line-height for readability

**Day 5: Testing + Commit**
- Visual audit: all UI matches Cellwork spec
- Light/dark theme both work
- Accessibility verified (color blindness simulator)
- Commit: "Cellwork design system: complete color/typography audit"

**Deliverable:** Visually cohesive, accessible UI

---

#### Week 26: Performance Optimization + Rendering Polish

**Days 1–2: Dirty Rectangle Updates**
- Implement dirty rect tracking (only redraw changed regions)
- Profiling: measure frametime, identify bottlenecks
- Target: 30 FPS on QEMU (33ms per frame)

**Days 3: Glyph + Image Caching**
- Cache rasterized glyphs (don't re-rasterize every frame)
- Cache scaled images
- Measure memory usage

**Day 4: Input Latency**
- Measure input-to-screen latency (mouse click → highlight)
- Optimize event dispatch (remove unnecessary allocations)
- Target: <50ms latency

**Day 5: Testing + Commit**
- Verify 30+ FPS under realistic load
- Stress test: 10 windows open, rapid switching
- Measure frametime and latency
- Commit: "Performance optimization: dirty rects, caching, input latency"

**Deliverable:** Smooth, responsive UI

---

#### Week 27: Extended Stability Testing + Soak

**Days 1–3: Extended Soak Testing**
- Run Deck for 8+ hours continuously
- Perform realistic workflows:
  - Edit files, save, close
  - Run build, watch output
  - Browse files, navigate deeply
  - Open/close apps repeatedly
  - Manage windows (tile, focus, close)
- Monitor for memory leaks, hangs, crashes

**Days 4: Bug Fixes**
- Fix any crashes or hangs found
- Address memory leaks
- Optimize hotspots

**Day 5: Final Commit + Tag**
- Commit: "Extended stability: 8-hour soak test passed, all major features stable"
- Tag: "v0.1-deck-ready"

**Deliverable:** ✅ **Stable, ready for daily use**

---

### PHASE 11: Final Features + System Integration (Weeks 28–30)

#### Week 28: Config App (Generation Management)

**Days 1–2: Generation Viewer**
- Display current generation (name, number)
- List available generations (1, 2, etc.)
- Show generation details (packages, kernel version, profile)

**Days 3: Diff Viewer**
- Compare two generations side-by-side
- Show what changed (new packages, removed packages, config changes)
- Color: green for additions, red for deletions

**Day 4: Rebuild + Reboot**
- Button to rebuild current generation
- Button to rebuild + reboot into new generation
- Show build progress (nix build output)

**Day 5: Testing + Commit**
- Verify generation info displays correctly
- Test rebuild (creates new generation)
- Test reboot into new generation
- Commit: "Config app: generation viewer, diff, rebuild, reboot"

**Deliverable:** System configuration visible and manageable via GUI

---

#### Week 29: Activity Graph + Capability Chips Improvements

**Days 1–2: Enhanced Activity Graph**
- CPU usage per core (if multi-core)
- Memory detailed breakdown (used/available)
- Disk I/O (read/write bytes per second)
- Network bandwidth (upload/download)

**Days 3: Capability Chips in All Apps**
- Display focused app's capabilities in Status app
- Show what operations are allowed/denied
- Example: "net chip: Egress only · eth0"
- Interactive: click chip to see details

**Day 4: Dynamic Capability Updates**
- When app loses capability, gray out UI elements
- Example: app without 'fs' cap → file open button disabled
- Toast notification: "Denied: requires fs capability"

**Day 5: Testing + Commit**
- Verify graphs update smoothly
- Test capability restriction flows
- Check UI responds to capability changes
- Commit: "Activity graphs detailed, capability chips pervasive"

**Deliverable:** System transparency complete

---

#### Week 30: Final Bug Fixes + Documentation Completion

**Days 1–2: Bug Backlog**
- Review all issues found during testing
- Fix high-priority bugs (crashes, data loss, security)
- Lower-priority bugs can wait for v0.2

**Days 3: User Documentation**
- Write startup guide (how to boot, first steps)
- App documentation (what each app does, how to use)
- Keyboard shortcuts reference (formatted nice)
- Troubleshooting guide (common issues, solutions)

**Day 4: Release Preparation**
- Final performance testing
- Accessibility audit (keyboard, color contrast)
- Code cleanup (remove debug prints, unused code)

**Day 5: Final Commit + Release**
- Commit: "RustOS Deck v0.1: stable, feature-complete, documented"
- Tag: "v0.1-release"
- Push to GitHub

**Deliverable:** ✅ **Ship-ready Deck OS**

---

### PHASE 12: Optional Extensions (Weeks 31–40, if time permits)

#### Week 31: Advanced Editor Features
- Themes (color schemes for syntax highlighting)
- Multi-file projects (file tree in editor)
- Code completion (basic keyword matching)
- Go-to-line (Ctrl+G)

#### Week 32: Terminal Enhancements
- Terminal themes (different color schemes)
- Font size adjustment in terminal
- Copy/paste with mouse (select to copy, middle-click to paste)
- URL detection (click to open link)

#### Week 33: File Manager Enhancements
- Drag-and-drop (move files between panes)
- Trash/recycle bin (safe delete)
- File permissions viewer (chmod GUI)
- Bookmarks (quick access to common folders)

#### Week 34: SSH + Remote Development
- Remote file editing via SFTP
- Remote build/compile via SSH
- Remote debugging

#### Week 35: Advanced Search
- Full-text indexing (for fast search)
- Fuzzy search
- Search history

#### Week 36: Audio Support
- Simple audio player (if QEMU supports it)
- Volume control
- Playlist support

#### Week 37: System Customization
- Color scheme editor (tweak Cellwork tokens)
- Window decoration options
- Font selection (if multiple fonts available)
- Background customization

#### Week 38: Advanced Debugging
- Memory profiler GUI
- CPU profiler integration
- Disassembler improvements
- Watch variables

#### Week 39: Version Control Integration
- Git status viewer
- Commit UI
- Diff viewer (git diff rendered nicely)
- Branch switcher

#### Week 40: Polish + Final Touches
- Animations and transitions
- Splash screen on startup
- About screen
- Feedback mechanism (report bugs from UI)
- Easter eggs :)

---

## 🛠️ Technology Stack Summary

| Component | Technology | Notes |
|-----------|-----------|-------|
| **Kernel** | Rust + x86-64 asm | M0–M7 + SMP stage 3 |
| **Display** | VirtIO-GPU 2D | QEMU framebuffer |
| **Rendering** | Custom software rasterizer | Rust, no deps |
| **Font** | DejaVu Sans Mono bitmaps | Cell-based grid |
| **GUI** | Immediate-mode widgets | Custom Rust implementation |
| **Design** | Cellwork (dark + light) | Nix snowflake blues |
| **Build** | Nix flake + cargo | Reproducible |
| **Testing** | QEMU `-smp 2 / -smp 4` | Multi-core validation |

---

## ✅ Success Criteria (Checkpoints)

| Week | Milestone | Proof |
|------|-----------|-------|
| **3** | SMP stage 3 complete | Full `-smp 2 / -smp 4` test suite passes |
| **5** | Pixels on screen | Colored text visible in Cellwork colors |
| **7** | Input + windows | Can click + type, windows tile |
| **9** | GUI toolkit | Can build multi-widget UIs |
| **11** | Deck shell + Terminal | Desktop working, can run shell |
| **14** | Core apps | Terminal, Files, Status, Editor, Config all working |
| **17** | System visibility | Logs, network, performance all visible |
| **21** | Web browser | Can browse local HTML docs |
| **24** | Keyboard shortcuts | GUI fully navigable without mouse |
| **27** | Stability | 8-hour soak test passed |
| **30** | Ship v0.1 | Stable, documented, feature-complete |

---

## 🚨 Risk Mitigations

**Risk:** SMP stage 3 is complex; slips to week 4+
- **Mitigation:** Break into small daily tasks, test after each piece, commit frequently

**Risk:** VirtIO-GPU driver issues
- **Mitigation:** Test with simple pixel writes before full driver, use QEMU monitor fallback for debugging

**Risk:** Performance in QEMU is poor
- **Mitigation:** Dirty rect updates, glyph caching, target 30 FPS (not 60)

**Risk:** 40 weeks is too long (burnout)
- **Mitigation:** Weekly commits give sense of progress, celebrate milestones

**Risk:** Scope creep (too many features)
- **Mitigation:** Weeks 31–40 are "optional extensions"; weeks 1–30 are firm scope

---

## 📊 Confidence Level

**High confidence in:**
- ✅ SMP stage 3 (framework exists, just need per-CPU storage + LAPIC)
- ✅ VirtIO-GPU (simple 2D mode, well-documented)
- ✅ GUI toolkit (immediate-mode is simpler than retained-mode)
- ✅ Core apps (each is straightforward once toolkit is working)

**Medium confidence in:**
- ⚠️ Total timeline (40 weeks assumes no major surprises; bugs could add 1–2 weeks)
- ⚠️ Web browser (minimal HTML renderer is achievable but tricky)
- ⚠️ Performance (QEMU rendering is inherently slow)

**Low confidence in:**
- ❌ Optional extensions weeks 31–40 (do if energy permits, but weeks 1–30 are priority)

---

## 🎯 Next Steps

1. **Review this plan** — ask questions, suggest changes
2. **Approve scope** — confirm we're building all 40 weeks worth of features
3. **Approve timeline** — confirm 35–40 weeks continuous work is acceptable
4. **Start Week 1** — begin SMP stage 3 immediately (Monday?)
5. **Weekly checkpoints** — Friday: commit + demo, assess progress, adjust if needed

---

**You are about to embark on building a truly unique, branded operating system.**

**The goal:** When someone boots Deck for the first time, they see something that is unmistakably **RustOS** — not a Linux clone, but a coherent vision of how transparency, least privilege, and honesty can be central to an OS's design and aesthetic.

**Let's build it.**

---

Generated: 2026-12-13
Plan Version: 1.0
Status: Ready for approval and execution