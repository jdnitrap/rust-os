#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;
use alloc::string::String;
use alloc::vec::Vec;

// Package Manager application (Week 18: Package Distribution + Flatpak-like capability)
// Package registry with generation-aware and sandboxed app support

#[derive(Clone, Copy, Debug)]
pub enum PackageKind {
    Normal,      // System app: installed to /bin
    FlatpakLike, // Sandboxed app: confined under /state/apps
}

pub struct Package {
    pub name: String,
    pub version: String,
    pub description: String,
    pub kind: PackageKind,
    pub dependencies: Vec<String>,
    pub sandbox_path: Option<String>, // /state/apps/{name} for flatpak-like
    pub required_caps: Vec<&'static str>, // Capabilities needed
    pub size: u64,
    pub installed: bool,
}

pub struct PackageManager {
    pub window_id: Option<WindowId>,
    pub available_packages: Vec<Package>,
    pub installed_packages: Vec<String>,
    pub selected_index: usize,
    pub search_filter: String,
    pub show_installed_only: bool,
    pub install_progress: Option<String>,
}

impl PackageManager {
    pub fn new() -> Self {
        let mut pm = PackageManager {
            window_id: None,
            available_packages: Vec::new(),
            installed_packages: Vec::new(),
            selected_index: 0,
            search_filter: String::new(),
            show_installed_only: false,
            install_progress: None,
        };

        // Initialize package registry
        pm.init_registry();
        pm.load_installed();

        pm
    }

    fn init_registry(&mut self) {
        // System packages (Normal: installed to /bin)
        self.available_packages.push(Package {
            name: String::from("busybox"),
            version: String::from("1.35.0"),
            description: String::from("Swiss army knife of utilities (shell, utils)"),
            kind: PackageKind::Normal,
            dependencies: Vec::new(),
            sandbox_path: None,
            required_caps: Vec::new(),
            size: 512 * 1024,
            installed: false,
        });

        self.available_packages.push(Package {
            name: String::from("ncurses"),
            version: String::from("6.4"),
            description: String::from("Terminal control library"),
            kind: PackageKind::Normal,
            dependencies: Vec::new(),
            sandbox_path: None,
            required_caps: Vec::new(),
            size: 512 * 1024,
            installed: false,
        });

        self.available_packages.push(Package {
            name: String::from("git"),
            version: String::from("2.39.0"),
            description: String::from("Version control system"),
            kind: PackageKind::Normal,
            dependencies: alloc::vec![String::from("openssl"), String::from("zlib")],
            sandbox_path: None,
            required_caps: Vec::new(),
            size: 8192 * 1024,
            installed: false,
        });

        self.available_packages.push(Package {
            name: String::from("openssl"),
            version: String::from("3.1.0"),
            description: String::from("Cryptography library"),
            kind: PackageKind::Normal,
            dependencies: Vec::new(),
            sandbox_path: None,
            required_caps: Vec::new(),
            size: 4096 * 1024,
            installed: false,
        });

        self.available_packages.push(Package {
            name: String::from("zlib"),
            version: String::from("1.2.13"),
            description: String::from("Compression library"),
            kind: PackageKind::Normal,
            dependencies: Vec::new(),
            sandbox_path: None,
            required_caps: Vec::new(),
            size: 256 * 1024,
            installed: false,
        });

        // Flatpak-like sandboxed apps (confined under /state/apps)
        self.available_packages.push(Package {
            name: String::from("gedit-like"),
            version: String::from("1.0.0"),
            description: String::from("Text editor (sandboxed, Flatpak-like)"),
            kind: PackageKind::FlatpakLike,
            dependencies: Vec::new(),
            sandbox_path: Some(String::from("/state/apps/gedit-like")),
            required_caps: alloc::vec!["fs:ro:/etc", "fs:rw:/home"],
            size: 8192 * 1024,
            installed: false,
        });

        self.available_packages.push(Package {
            name: String::from("firefox-like"),
            version: String::from("2.0.0"),
            description: String::from("Web browser (sandboxed, Flatpak-like)"),
            kind: PackageKind::FlatpakLike,
            dependencies: Vec::new(),
            sandbox_path: Some(String::from("/state/apps/firefox-like")),
            required_caps: alloc::vec!["net:egress", "fs:ro:/etc", "fs:rw:/state/cache"],
            size: 32768 * 1024,
            installed: false,
        });

        self.available_packages.push(Package {
            name: String::from("vlc-like"),
            version: String::from("1.5.0"),
            description: String::from("Media player (sandboxed, Flatpak-like)"),
            kind: PackageKind::FlatpakLike,
            dependencies: Vec::new(),
            sandbox_path: Some(String::from("/state/apps/vlc-like")),
            required_caps: alloc::vec!["fs:ro:/home", "audio"],
            size: 24576 * 1024,
            installed: false,
        });
    }

    fn load_installed(&mut self) {
        // In production, would read from /state/packages/installed.txt
        // For now, busybox is assumed installed
        self.installed_packages.push(String::from("busybox"));

        // Update installed status in registry
        for pkg in self.available_packages.iter_mut() {
            pkg.installed = self.installed_packages.contains(&pkg.name);
        }
    }

    pub fn get_filtered_packages(&self) -> Vec<&Package> {
        self.available_packages
            .iter()
            .filter(|p| {
                let matches_search = p.name.contains(&self.search_filter)
                    || p.description.contains(&self.search_filter);
                let matches_filter = !self.show_installed_only || p.installed;
                matches_search && matches_filter
            })
            .collect()
    }

    pub fn install_package(&mut self, name: &str) -> bool {
        // Find package
        if let Some(pkg) = self.available_packages.iter_mut().find(|p| p.name == name) {
            if !pkg.installed {
                // In production:
                // 1. Check dependencies
                // 2. Download/extract package
                // 3. For Normal: install to /bin, potentially trigger generation rebuild
                //    For FlatpakLike: extract to /state/apps/{name}, set up sandbox confinement
                // 4. Update /state/packages/installed.txt

                let install_msg = match pkg.kind {
                    PackageKind::Normal => alloc::format!("Installing {} to /bin...", name),
                    PackageKind::FlatpakLike => alloc::format!("Installing {} (sandboxed) to /state/apps...", name),
                };
                self.install_progress = Some(install_msg);
                pkg.installed = true;
                self.installed_packages.push(String::from(name));
                self.install_progress = Some(alloc::format!("✓ {} installed", name));
                return true;
            }
        }
        false
    }

    pub fn uninstall_package(&mut self, name: &str) -> bool {
        if let Some(pkg) = self.available_packages.iter_mut().find(|p| p.name == name) {
            if pkg.installed {
                // In production:
                // 1. Check for dependents
                // 2. Remove files from /bin or /state/apps/{name}
                // 3. Update /state/packages/installed.txt
                // 4. Potentially trigger generation rebuild for Normal packages

                self.install_progress = Some(alloc::format!("Uninstalling {}...", name));
                pkg.installed = false;
                self.installed_packages.retain(|n| n != name);
                self.install_progress = Some(alloc::format!("✓ {} uninstalled", name));
                return true;
            }
        }
        false
    }

    pub fn handle_input(&mut self, ch: u8) {
        match ch {
            b'j' | b's' => {
                let filtered = self.get_filtered_packages();
                if self.selected_index < filtered.len().saturating_sub(1) {
                    self.selected_index += 1;
                }
            }
            b'k' | b'w' => {
                if self.selected_index > 0 {
                    self.selected_index -= 1;
                }
            }
            b'i' => {
                let name = {
                    let filtered = self.get_filtered_packages();
                    filtered
                        .get(self.selected_index)
                        .map(|p| p.name.clone())
                };
                if let Some(name) = name {
                    self.install_package(name.as_str());
                }
            }
            b'u' => {
                let name = {
                    let filtered = self.get_filtered_packages();
                    filtered
                        .get(self.selected_index)
                        .map(|p| p.name.clone())
                };
                if let Some(name) = name {
                    self.uninstall_package(name.as_str());
                }
            }
            b'/' => {
                // Clear search
                self.search_filter.clear();
            }
            b'a' => {
                // Show all / installed only toggle
                self.show_installed_only = !self.show_installed_only;
                self.selected_index = 0;
            }
            ch if ch >= 32 && ch < 127 && self.search_filter.len() < 20 => {
                self.search_filter.push(ch as char);
            }
            b'\x08' => {
                // Backspace
                if !self.search_filter.is_empty() {
                    self.search_filter.pop();
                }
            }
            _ => {}
        }
    }

    pub fn format_size(bytes: u64) -> String {
        if bytes < 1024 {
            alloc::format!("{} B", bytes)
        } else if bytes < 1024 * 1024 {
            alloc::format!("{} KB", bytes / 1024)
        } else {
            alloc::format!("{} MB", bytes / (1024 * 1024))
        }
    }

    pub fn kind_label(kind: PackageKind) -> &'static str {
        match kind {
            PackageKind::Normal => "system",
            PackageKind::FlatpakLike => "flatpak-like",
        }
    }
}

static PKGMGR: SpinLock<Option<PackageManager>> = SpinLock::new(None);

pub fn pkgmgr_init() -> Option<WindowId> {
    let window_id = winmgr_create_window(
        alloc::string::String::from("Package Manager"),
        150,
        50,
        1000,
        600,
    )?;

    let mut m = PKGMGR.lock();
    *m = Some(PackageManager::new());

    if let Some(mgr) = m.as_mut() {
        mgr.window_id = Some(window_id);
    }

    Some(window_id)
}

pub fn pkgmgr_mut<F, R>(f: F) -> R
where
    F: FnOnce(&mut PackageManager) -> R,
    R: Default,
{
    let mut m = PKGMGR.lock();
    m.as_mut().map_or(R::default(), f)
}

pub fn pkgmgr_get<F, R>(f: F) -> R
where
    F: FnOnce(&PackageManager) -> R,
    R: Default,
{
    let m = PKGMGR.lock();
    m.as_ref().map_or(R::default(), f)
}

pub unsafe fn pkgmgr_render(fb: &mut Framebuffer) {
    pkgmgr_get(|mgr| {
        let mut y = 70u32;

        // Title with mode
        let mode_str = if mgr.show_installed_only { "(Installed)" } else { "(All)" };
        let title = alloc::format!("=== Package Manager {} ===", mode_str);
        DEFAULT_FONT.draw_text(fb, 60, y, &title, Color::rgb(0x7e, 0xba, 0xe4), Color::rgb(0x10, 0x14, 0x1f));
        y += 20;

        // Instructions
        DEFAULT_FONT.draw_text(fb, 60, y, "k/w:up j/s:down i:install u:uninstall a:all/installed /:clear",
                              Color::rgb(0xf0, 0xb9, 0x50), Color::rgb(0x10, 0x14, 0x1f));
        y += 16;

        // Search box
        let search_str = alloc::format!("Search: {}", mgr.search_filter);
        DEFAULT_FONT.draw_text(fb, 60, y, &search_str, Color::rgb(0xd3, 0xcf, 0xc3), Color::rgb(0x10, 0x14, 0x1f));
        y += 16;

        // Separator
        fb.h_line(60, y, 1000, Color::rgb(0x52, 0x77, 0xc3));
        y += 10;

        // Package list header
        DEFAULT_FONT.draw_text(fb, 60, y, "Package              Kind         Size      Sandbox/Caps",
                              Color::rgb(0xf6, 0xf2, 0xe6), Color::rgb(0x10, 0x14, 0x1f));
        y += 16;

        // Package entries
        let filtered = mgr.get_filtered_packages();
        for (i, pkg) in filtered.iter().take(28).enumerate() {
            let status = if pkg.installed { "✓" } else { "○" };
            let status_color = if pkg.installed {
                Color::rgb(0x8d, 0xd2, 0x8a) // Green
            } else {
                Color::rgb(0xd3, 0xcf, 0xc3) // Gray
            };

            let kind_str = PackageManager::kind_label(pkg.kind);
            let focus_marker = if i == mgr.selected_index { "→" } else { " " };

            let line = alloc::format!("{} {} {:<20} {:<12} {:<9}",
                focus_marker, status, pkg.name, kind_str,
                PackageManager::format_size(pkg.size));

            let display = if line.len() > 115 { &line[..115] } else { line.as_str() };

            let color = if i == mgr.selected_index {
                Color::rgb(0x7e, 0xba, 0xe4) // Highlight
            } else {
                Color::rgb(0xd3, 0xcf, 0xc3)
            };

            DEFAULT_FONT.draw_text(fb, 60, y, display, color, Color::rgb(0x10, 0x14, 0x1f));
            y += 14;
        }

        y += 10;

        // Status message
        if let Some(msg) = &mgr.install_progress {
            DEFAULT_FONT.draw_text(fb, 60, y, msg, Color::rgb(0x6f, 0xd2, 0xc6), Color::rgb(0x10, 0x14, 0x1f));
            y += 14;
        }

        // Show selected package details
        if mgr.selected_index < filtered.len() {
            let pkg = filtered[mgr.selected_index];
            fb.h_line(60, y, 1000, Color::rgb(0x52, 0x77, 0xc3));
            y += 10;

            let desc_line = alloc::format!("Description: {}", pkg.description);
            let display = if desc_line.len() > 115 { &desc_line[..115] } else { desc_line.as_str() };
            DEFAULT_FONT.draw_text(fb, 60, y, display, Color::rgb(0xd3, 0xcf, 0xc3), Color::rgb(0x10, 0x14, 0x1f));
            y += 14;

            // Show sandbox/caps info for flatpak-like apps
            if let PackageKind::FlatpakLike = pkg.kind {
                if let Some(path) = &pkg.sandbox_path {
                    let sandbox_line = alloc::format!("Sandbox: {} (confined, strict profile)", path);
                    let display = if sandbox_line.len() > 115 { &sandbox_line[..115] } else { sandbox_line.as_str() };
                    DEFAULT_FONT.draw_text(fb, 60, y, display, Color::rgb(0xb9, 0xa0, 0xf5), Color::rgb(0x10, 0x14, 0x1f));
                    y += 14;
                }

                if !pkg.required_caps.is_empty() {
                    let caps_str = alloc::format!("Capabilities: {}",
                        if pkg.required_caps.len() > 3 {
                            alloc::format!("{} + {} more", pkg.required_caps[0], pkg.required_caps.len() - 1)
                        } else {
                            pkg.required_caps.join(", ")
                        });
                    let display = if caps_str.len() > 115 { &caps_str[..115] } else { caps_str.as_str() };
                    DEFAULT_FONT.draw_text(fb, 60, y, display, Color::rgb(0x6f, 0xd2, 0xc6), Color::rgb(0x10, 0x14, 0x1f));
                }
            }
        }
    });
}

pub extern "C" fn pkgmgr_main() {
    if pkgmgr_init().is_none() {
        return;
    }

    loop {
        if let Some(event) = input_poll() {
            match event {
                InputEvent::KeyPress { ch, .. } => {
                    pkgmgr_mut(|m| {
                        m.handle_input(ch);
                    });
                    if ch == b'q' || ch == 27 {
                        break;
                    }
                }
                _ => {}
            }
        }
        sleep_ticks(1);
    }
}
