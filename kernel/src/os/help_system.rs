#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

pub struct HelpTopic {
    pub title: &'static str,
    pub id: &'static str,
    pub content: &'static str,
    pub related: &'static [&'static str],
}

pub struct HelpSystem {
    pub window_id: Option<WindowId>,
    pub current_topic_idx: usize,
    pub search_query: alloc::string::String,
    pub scroll_pos: usize,
    pub topics: &'static [HelpTopic],
}

impl HelpSystem {
    pub fn new() -> Self {
        HelpSystem {
            window_id: None,
            current_topic_idx: 0, // "welcome"
            search_query: alloc::string::String::new(),
            scroll_pos: 0,
            topics: &HELP_TOPICS,
        }
    }

    pub fn get_topic(&self, id: &str) -> Option<&'static HelpTopic> {
        self.topics.iter().find(|t| t.id == id)
    }

    pub fn get_current_topic(&self) -> Option<&'static HelpTopic> {
        self.topics.get(self.current_topic_idx)
    }

    pub fn navigate_to(&mut self, topic_id: &str) {
        if let Some(idx) = self.topics.iter().position(|t| t.id == topic_id) {
            self.current_topic_idx = idx;
            self.scroll_pos = 0;
        }
    }

    pub fn search(&mut self, query: &str) {
        self.search_query = alloc::string::String::from(query);
        self.scroll_pos = 0;
    }

    pub fn render_topic(&self, topic: &HelpTopic) -> alloc::string::String {
        let mut output = alloc::string::String::new();

        output.push_str("╔════════════════════════════════════════════════════╗\n");
        output.push_str("║ Help: ");
        output.push_str(topic.title);
        output.push_str(" ");
        for _ in 0..(48 - topic.title.len() - 6) {
            output.push_str(" ");
        }
        output.push_str("║\n");
        output.push_str("╚════════════════════════════════════════════════════╝\n");
        output.push_str("\n");

        output.push_str(topic.content);
        output.push_str("\n\n");

        if !topic.related.is_empty() {
            output.push_str("Related Topics:\n");
            for related_id in topic.related {
                if let Some(related) = self.get_topic(related_id) {
                    output.push_str(&alloc::format!("  > {}\n", related.title));
                }
            }
        }

        output
    }

    pub fn render(&self) -> alloc::string::String {
        if let Some(topic) = self.get_current_topic() {
            self.render_topic(topic)
        } else {
            alloc::string::String::from("Topic not found")
        }
    }
}

static HELP_SYSTEM: SpinLock<Option<HelpSystem>> = SpinLock::new(None);

pub const HELP_TOPICS: [HelpTopic; 9] = [
    HelpTopic {
        title: "Welcome to RustOS",
        id: "welcome",
        content: "RustOS is a minimal, capability-based operating system built in Rust.\n\
                 This help system guides you through using the Deck GUI shell.\n\n\
                 Quick Start:\n\
                 1. Open the Terminal app to run commands\n\
                 2. Use the File Manager to browse files\n\
                 3. Try the Text Editor to create/edit files\n\
                 4. Check Settings for system configuration\n\n\
                 Press q to close, arrow keys to scroll, or use search.",
        related: &["quickstart", "apps", "keyboard"],
    },
    HelpTopic {
        title: "Getting Started",
        id: "quickstart",
        content: "First Steps in RustOS:\n\n\
                 1. LAUNCHING APPS\n\
                 • Click on app icons in the taskbar\n\
                 • Or use the app launcher (Ctrl+A)\n\n\
                 2. MANAGING FILES\n\
                 • Open File Manager to browse /home\n\
                 • Double-click to open files\n\
                 • Right-click for context menu (if supported)\n\n\
                 3. RUNNING COMMANDS\n\
                 • Open Terminal\n\
                 • Type commands and press Enter\n\
                 • Try: ls, echo hello, cat /etc/motd\n\n\
                 4. GETTING HELP\n\
                 • Press Ctrl+? in most apps for quick help\n\
                 • Use this Help app to browse topics",
        related: &["apps", "terminal", "keyboard"],
    },
    HelpTopic {
        title: "Available Applications",
        id: "apps",
        content: "Built-in Deck Applications:\n\n\
                 • Terminal: Shell and command-line interface\n\
                 • File Manager: Browse and manage files\n\
                 • Text Editor: Create and edit plain text files\n\
                 • Browser: View HTML documentation\n\
                 • Settings: Configure system settings\n\
                 • System Monitor: Real-time CPU/memory stats\n\
                 • Network Monitor: Bandwidth and connection info\n\
                 • Clipboard Manager: Copy/paste history\n\
                 • Screenshot Tool: Capture and save screenshots\n\n\
                 Each app has its own help accessible via Ctrl+?",
        related: &["terminal", "keyboard", "shortcuts"],
    },
    HelpTopic {
        title: "Terminal Usage",
        id: "terminal",
        content: "RustOS Terminal Guide:\n\n\
                 BASIC COMMANDS:\n\
                 • ls: List directory contents\n\
                 • cd: Change directory\n\
                 • cat: Display file contents\n\
                 • echo: Print text\n\
                 • mkdir: Create directory\n\
                 • rm: Remove file\n\
                 • cp: Copy file\n\
                 • mv: Move/rename file\n\n\
                 PIPING & REDIRECTION:\n\
                 • command | other: Pipe output\n\
                 • command > file: Redirect to file\n\
                 • command < file: Input from file\n\n\
                 TEXT PROCESSING:\n\
                 • grep: Search for patterns\n\
                 • sed: Stream editor\n\
                 • awk: Text processing",
        related: &["quickstart", "files"],
    },
    HelpTopic {
        title: "Keyboard Shortcuts",
        id: "keyboard",
        content: "Essential Keyboard Shortcuts:\n\n\
                 WINDOW MANAGER:\n\
                 • Ctrl+Alt+Q: Quit window\n\
                 • Ctrl+Alt+M: Maximize window\n\
                 • Alt+Tab: Switch windows\n\n\
                 SYSTEM:\n\
                 • Ctrl+?: Toggle this help\n\
                 • Ctrl+A: App launcher\n\
                 • Ctrl+Print: Take screenshot\n\n\
                 TEXT EDITOR:\n\
                 • Ctrl+S: Save\n\
                 • Ctrl+O: Open\n\
                 • Ctrl+X: Cut\n\
                 • Ctrl+C: Copy\n\
                 • Ctrl+V: Paste\n\n\
                 TERMINAL:\n\
                 • Ctrl+C: Send interrupt (SIGINT)\n\
                 • Ctrl+D: Send EOF\n\
                 • Up/Down: History navigation",
        related: &["apps", "terminal"],
    },
    HelpTopic {
        title: "Files & File Manager",
        id: "files",
        content: "Working with Files in RustOS:\n\n\
                 DIRECTORY STRUCTURE:\n\
                 • /bin: Executable programs\n\
                 • /etc: System configuration\n\
                 • /home: User files\n\
                 • /tmp: Temporary files\n\n\
                 FILE MANAGER:\n\
                 • Navigate using folder tree\n\
                 • Double-click to open files\n\
                 • Select multiple with Ctrl+click\n\
                 • Delete with Del key\n\n\
                 PERMISSIONS:\n\
                 • RO: Read-only file\n\
                 • RW: Read-write file\n\
                 • Files show badges in File Manager\n\n\
                 TIPS:\n\
                 • Use Terminal for batch operations\n\
                 • Use Editor for text files\n\
                 • Browser for .html files",
        related: &["terminal", "quickstart"],
    },
    HelpTopic {
        title: "System Configuration",
        id: "settings",
        content: "Configuring Your RustOS:\n\n\
                 SETTINGS MENU:\n\
                 • Theme: Light/Dark mode toggle\n\
                 • Network: IP/DNS configuration\n\
                 • Keyboard: Shortcut customization\n\
                 • Power: Shutdown/reboot options\n\n\
                 CONFIGURATION FILES:\n\
                 • /etc/hostname: System name\n\
                 • /etc/motd: Welcome message\n\
                 • /etc/generation: Current generation\n\n\
                 BOOT OPTIONS:\n\
                 • Boot menu shows available generations\n\
                 • Select at startup or rollback later\n\
                 • Each generation is immutable\n\n\
                 CAPABILITIES:\n\
                 • Apps run with minimal capabilities\n\
                 • Network, file system, power are gated\n\
                 • See 'Caps' indicator in top bar",
        related: &["keyboard", "apps"],
    },
    HelpTopic {
        title: "Troubleshooting",
        id: "troubleshoot",
        content: "Common Issues & Solutions:\n\n\
                 WINDOW NOT RESPONDING:\n\
                 • Use Alt+Tab to switch to another app\n\
                 • Try clicking in the window\n\
                 • If stuck, use Ctrl+Alt+Q to quit\n\n\
                 FILE NOT FOUND:\n\
                 • Use Terminal 'ls' to verify file exists\n\
                 • Check File Manager for location\n\
                 • Files are case-sensitive\n\n\
                 NETWORK ISSUES:\n\
                 • Check Network GUI for interface status\n\
                 • Try pinging a known host\n\
                 • Restart networking: check /etc/net\n\n\
                 PERMISSIONS:\n\
                 • Some files are read-only (RO badge)\n\
                 • Terminal may need capabilities\n\
                 • SSH requires specific setup\n\n\
                 For more help: Check boot logs or\n\
                 contact system administrator.",
        related: &["settings", "terminal", "apps"],
    },
    HelpTopic {
        title: "About RustOS",
        id: "about",
        content: "About This System:\n\n\
                 RustOS is a minimal operating system built in Rust,\n\
                 designed to be better than Linux on purpose:\n\n\
                 • Small, auditable kernel (~40 weeks to build)\n\
                 • Capability-based security model\n\
                 • NixOS-like generations (Nix-free guest)\n\
                 • Multi-core SMP support\n\
                 • Deck GUI environment\n\n\
                 KEY FEATURES:\n\
                 • No POSIX/Linux clone pretense\n\
                 • Freestanding design (no glibc)\n\
                 • Declarative system configuration\n\
                 • Atomic rollback between generations\n\
                 • Transparent capability display\n\n\
                 PHILOSOPHY:\n\
                 Build a usable daily-driver OS that is\n\
                 smaller, more secure, and more auditable\n\
                 than traditional Linux distributions.",
        related: &["welcome", "settings"],
    },
];

pub fn help_system_init() -> Option<WindowId> {
    let window_id = winmgr_create_window(
        alloc::string::String::from("Help"),
        100,
        100,
        700,
        500,
    )?;

    let mut hs = HELP_SYSTEM.lock();
    *hs = Some(HelpSystem::new());

    if let Some(ref mut h) = *hs {
        h.window_id = Some(window_id);
    }

    Some(window_id)
}

pub fn help_system_render() -> alloc::string::String {
    let hs = HELP_SYSTEM.lock();
    hs.as_ref()
        .map(|h| h.render())
        .unwrap_or_default()
}

pub fn help_system_navigate(topic_id: &str) {
    let mut hs = HELP_SYSTEM.lock();
    if let Some(ref mut h) = *hs {
        h.navigate_to(topic_id);
    }
}

pub fn help_system_handle_input(ch: u8) {
    let mut hs = HELP_SYSTEM.lock();
    if let Some(ref mut h) = *hs {
        match ch {
            b'/' => {
                // Start search (would need input handling)
            }
            b'q' | b'Q' => {
                // Close help (handled by window manager)
            }
            0x26 => h.scroll_pos = h.scroll_pos.saturating_sub(1), // Up
            0x28 => h.scroll_pos += 1,                              // Down
            _ => {}
        }
    }
}

pub fn help_system_mut<F, R>(f: F) -> R
where
    F: FnOnce(&mut HelpSystem) -> R,
    R: Default,
{
    let mut hs = HELP_SYSTEM.lock();
    hs.as_mut().map_or(R::default(), f)
}

pub fn help_system_get<F, R>(f: F) -> R
where
    F: FnOnce(&HelpSystem) -> R,
    R: Default,
{
    let hs = HELP_SYSTEM.lock();
    hs.as_ref().map_or(R::default(), f)
}
