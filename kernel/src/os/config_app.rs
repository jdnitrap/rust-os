#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

pub struct SystemConfig {
    pub generation: alloc::string::String,
    pub hostname: alloc::string::String,
    pub security_profile: alloc::string::String,
    pub theme: Theme,
    pub available_generations: alloc::vec::Vec<alloc::string::String>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Theme {
    Dark,
    Light,
}

impl SystemConfig {
    pub fn new() -> Self {
        SystemConfig {
            generation: alloc::string::String::from("gen-20261214"),
            hostname: alloc::string::String::from("rustos"),
            security_profile: alloc::string::String::from("compat"),
            theme: Theme::Dark,
            available_generations: alloc::vec![
                alloc::string::String::from("gen-20261214"),
                alloc::string::String::from("gen-20261213"),
                alloc::string::String::from("gen-20261212"),
            ],
        }
    }

    pub fn switch_generation(&mut self, gen: &str) -> bool {
        if self.available_generations.iter().any(|g| g == gen) {
            self.generation = alloc::string::String::from(gen);
            true
        } else {
            false
        }
    }

    pub fn toggle_theme(&mut self) {
        self.theme = if self.theme == Theme::Dark {
            Theme::Light
        } else {
            Theme::Dark
        };
    }

    pub fn set_security_profile(&mut self, profile: &str) {
        if profile == "strict" || profile == "compat" {
            self.security_profile = alloc::string::String::from(profile);
        }
    }

    pub fn render_config_ui(&self) -> alloc::string::String {
        let mut ui = alloc::string::String::new();

        ui.push_str("╔════════════════════════════════════════╗\n");
        ui.push_str("║     System Configuration               ║\n");
        ui.push_str("╚════════════════════════════════════════╝\n\n");

        ui.push_str(&alloc::format!("Current Generation: {}\n\n", self.generation));

        ui.push_str("Available Generations:\n");
        for (i, gen) in self.available_generations.iter().enumerate() {
            if gen == &self.generation {
                ui.push_str(&alloc::format!("  [*] {} (current)\n", gen));
            } else {
                ui.push_str(&alloc::format!("  [ ] {}\n", gen));
            }
        }

        ui.push_str("\n");
        ui.push_str(&alloc::format!("Hostname: {}\n", self.hostname));
        ui.push_str(&alloc::format!(
            "Security Profile: {}\n",
            self.security_profile
        ));
        ui.push_str(&alloc::format!(
            "Theme: {}\n\n",
            if self.theme == Theme::Dark { "Dark" } else { "Light" }
        ));

        ui.push_str("Controls:\n");
        ui.push_str("  g: Switch generation\n");
        ui.push_str("  t: Toggle theme\n");
        ui.push_str("  s: Set security profile\n");
        ui.push_str("  r: Reboot to generation\n");
        ui.push_str("  q: Close\n");

        ui
    }
}

static CONFIG_APP: SpinLock<Option<SystemConfig>> = SpinLock::new(None);

pub fn config_app_init() -> Option<WindowId> {
    let window_id = winmgr_create_window(
        alloc::string::String::from("Config"),
        200,
        200,
        600,
        400,
    )?;

    let mut cfg = CONFIG_APP.lock();
    *cfg = Some(SystemConfig::new());

    if let Some(ref mut c) = *cfg {
        // Window initialized
    }

    Some(window_id)
}

pub fn config_app_render() -> alloc::string::String {
    let cfg = CONFIG_APP.lock();
    cfg.as_ref()
        .map(|c| c.render_config_ui())
        .unwrap_or_default()
}

pub fn config_app_switch_generation(gen: &str) -> bool {
    let mut cfg = CONFIG_APP.lock();
    cfg.as_mut()
        .map(|c| c.switch_generation(gen))
        .unwrap_or(false)
}

pub fn config_app_toggle_theme() {
    let mut cfg = CONFIG_APP.lock();
    if let Some(ref mut c) = *cfg {
        c.toggle_theme();
    }
}

pub fn config_app_mut<F, R>(f: F) -> R
where
    F: FnOnce(&mut SystemConfig) -> R,
    R: Default,
{
    let mut cfg = CONFIG_APP.lock();
    cfg.as_mut().map_or(R::default(), f)
}

pub fn config_app_get<F, R>(f: F) -> R
where
    F: FnOnce(&SystemConfig) -> R,
    R: Default,
{
    let cfg = CONFIG_APP.lock();
    cfg.as_ref().map_or(R::default(), f)
}
