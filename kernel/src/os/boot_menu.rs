#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

pub struct Generation {
    pub name: alloc::string::String,
    pub description: alloc::string::String,
    pub is_default: bool,
}

pub struct BootMenu {
    pub generations: alloc::vec::Vec<Generation>,
    pub selected: usize,
    pub timeout_ticks: u64,
    pub started_at: u64,
}

impl BootMenu {
    pub fn new() -> Self {
        let mut menu = BootMenu {
            generations: alloc::vec::Vec::new(),
            selected: 0,
            timeout_ticks: 500, // ~5 seconds (100 ticks/sec)
            started_at: ticks(),
        };

        // Initialize with sample generations
        menu.generations.push(Generation {
            name: alloc::string::String::from("gen-20261214"),
            description: alloc::string::String::from("Latest (strict profile)"),
            is_default: true,
        });

        menu.generations.push(Generation {
            name: alloc::string::String::from("gen-20261213"),
            description: alloc::string::String::from("Previous (compat profile)"),
            is_default: false,
        });

        menu.generations.push(Generation {
            name: alloc::string::String::from("gen-20261212"),
            description: alloc::string::String::from("Two days ago"),
            is_default: false,
        });

        // Find default generation index
        for (i, gen) in menu.generations.iter().enumerate() {
            if gen.is_default {
                menu.selected = i;
                break;
            }
        }

        menu
    }

    pub fn select_prev(&mut self) {
        if self.selected > 0 {
            self.selected -= 1;
        }
    }

    pub fn select_next(&mut self) {
        if self.selected + 1 < self.generations.len() {
            self.selected += 1;
        }
    }

    pub fn is_timeout(&self) -> bool {
        (ticks() - self.started_at) > self.timeout_ticks
    }

    pub fn get_selected_generation(&self) -> Option<&Generation> {
        self.generations.get(self.selected)
    }

    pub fn render(&self) -> alloc::string::String {
        let mut output = alloc::string::String::new();

        // Header
        output.push_str("╔════════════════════════════════════════╗\n");
        output.push_str("║     RustOS Boot Menu                   ║\n");
        output.push_str("║     Select Generation                  ║\n");
        output.push_str("╚════════════════════════════════════════╝\n");
        output.push_str("\n");

        // Generations list
        for (i, gen) in self.generations.iter().enumerate() {
            if i == self.selected {
                output.push_str("▸ [*] ");
            } else {
                output.push_str("  [ ] ");
            }

            output.push_str(&gen.name);
            output.push_str(" - ");
            output.push_str(&gen.description);

            if gen.is_default {
                output.push_str(" (DEFAULT)");
            }

            output.push_str("\n");
        }

        output.push_str("\n");
        output.push_str("Controls:\n");
        output.push_str("  ↑/↓  : Select generation\n");
        output.push_str("  Enter: Boot selected\n");

        // Timeout info
        let elapsed = ticks() - self.started_at;
        let remaining = if elapsed < self.timeout_ticks {
            self.timeout_ticks - elapsed
        } else {
            0
        };
        let remaining_secs = remaining / 100; // 100 ticks per second

        output.push_str("\n");
        output.push_str(&alloc::format!(
            "Auto-boot in {} second(s)...\n",
            remaining_secs
        ));

        output
    }
}

static BOOT_MENU: SpinLock<Option<BootMenu>> = SpinLock::new(None);

pub fn boot_menu_init() {
    let mut menu = BOOT_MENU.lock();
    *menu = Some(BootMenu::new());
}

pub fn boot_menu_render() -> alloc::string::String {
    let menu = BOOT_MENU.lock();
    menu.as_ref()
        .map(|m| m.render())
        .unwrap_or_default()
}

pub fn boot_menu_handle_key(key: u8) {
    let mut menu = BOOT_MENU.lock();
    if let Some(ref mut m) = *menu {
        match key {
            0x26 | 0x48 => m.select_prev(), // Up arrow or 'H'
            0x28 | 0x50 => m.select_next(), // Down arrow or 'P'
            b'\n' => {
                // Boot selected generation
                if let Some(gen) = m.get_selected_generation() {
                    kprintln!("[BOOT] Selected generation: {}", gen.name);
                }
            }
            _ => {}
        }
    }
}

pub fn boot_menu_check_timeout() -> bool {
    let menu = BOOT_MENU.lock();
    menu.as_ref().map(|m| m.is_timeout()).unwrap_or(false)
}

pub fn boot_menu_get_selected() -> alloc::string::String {
    let menu = BOOT_MENU.lock();
    menu.as_ref()
        .and_then(|m| m.get_selected_generation())
        .map(|g| g.name.clone())
        .unwrap_or_else(|| alloc::string::String::from("gen-default"))
}
