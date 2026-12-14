#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

#[derive(Clone, Copy, PartialEq)]
pub enum ShortcutAction {
    NextWindow,
    PrevWindow,
    CloseWindow,
    NewTerminal,
    QuitApp,
    ShowHelp,
    ToggleTheme,
    ShowLauncher,
    LockScreen,
    TakeScreenshot,
    CyclePane,
    SwitchPane1,
    SwitchPane2,
    SwitchPane3,
}

pub struct Shortcut {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub key: u8,
    pub action: ShortcutAction,
}

pub struct ShortcutManager {
    pub shortcuts: alloc::vec::Vec<Shortcut>,
}

impl ShortcutManager {
    pub fn new() -> Self {
        let mut manager = ShortcutManager {
            shortcuts: alloc::vec::Vec::new(),
        };
        manager.load_defaults();
        manager
    }

    fn load_defaults(&mut self) {
        self.shortcuts.clear();

        // Window management
        self.add_shortcut(true, false, false, 9, ShortcutAction::NextWindow); // Tab
        self.add_shortcut(true, false, true, 9, ShortcutAction::PrevWindow);  // Shift+Tab
        self.add_shortcut(true, false, false, 'q' as u8, ShortcutAction::QuitApp);
        self.add_shortcut(true, false, false, 'w' as u8, ShortcutAction::CloseWindow);
        self.add_shortcut(true, false, false, 'n' as u8, ShortcutAction::NewTerminal);

        // System
        self.add_shortcut(true, false, false, '?' as u8, ShortcutAction::ShowHelp);
        self.add_shortcut(true, false, false, 'a' as u8, ShortcutAction::ShowLauncher);
        self.add_shortcut(false, true, false, 0x2d, ShortcutAction::TakeScreenshot); // Print
        self.add_shortcut(true, true, false, 'l' as u8, ShortcutAction::LockScreen);

        // Pane switching
        self.add_shortcut(false, true, false, '1' as u8, ShortcutAction::SwitchPane1);
        self.add_shortcut(false, true, false, '2' as u8, ShortcutAction::SwitchPane2);
        self.add_shortcut(false, true, false, '3' as u8, ShortcutAction::SwitchPane3);
    }

    fn add_shortcut(&mut self, ctrl: bool, alt: bool, shift: bool, key: u8, action: ShortcutAction) {
        self.shortcuts.push(Shortcut {
            ctrl,
            alt,
            shift,
            key,
            action,
        });
    }

    pub fn find_action(&self, ctrl: bool, alt: bool, shift: bool, key: u8) -> Option<ShortcutAction> {
        self.shortcuts
            .iter()
            .find(|s| s.ctrl == ctrl && s.alt == alt && s.shift == shift && s.key == key)
            .map(|s| s.action)
    }

    pub fn get_help_text(&self) -> alloc::string::String {
        let mut text = alloc::string::String::from(
            "Keyboard Shortcuts:\n\n\
             WINDOW MANAGER:\n\
             • Ctrl+Tab     : Next window\n\
             • Ctrl+Shift+Tab: Previous window\n\
             • Ctrl+Q       : Quit application\n\
             • Ctrl+W       : Close window\n\
             • Ctrl+N       : New terminal\n\n\
             SYSTEM:\n\
             • Ctrl+?       : Show help\n\
             • Ctrl+A       : App launcher\n\
             • Ctrl+Alt+L   : Lock screen\n\
             • Ctrl+Print   : Take screenshot\n\n\
             PANES:\n\
             • Alt+1/2/3    : Switch to pane 1/2/3\n\n\
             TEXT EDITOR:\n\
             • Ctrl+S       : Save file\n\
             • Ctrl+Z       : Undo\n\
             • Ctrl+F       : Find\n"
        );
        text
    }
}

static SHORTCUT_MANAGER: SpinLock<Option<ShortcutManager>> = SpinLock::new(None);

pub fn shortcuts_init() {
    let mut mgr = SHORTCUT_MANAGER.lock();
    *mgr = Some(ShortcutManager::new());
}

pub fn shortcuts_find_action(ctrl: bool, alt: bool, shift: bool, key: u8) -> Option<ShortcutAction> {
    let mgr = SHORTCUT_MANAGER.lock();
    mgr.as_ref()
        .and_then(|m| m.find_action(ctrl, alt, shift, key))
}

pub fn shortcuts_get_help() -> alloc::string::String {
    let mgr = SHORTCUT_MANAGER.lock();
    mgr.as_ref()
        .map(|m| m.get_help_text())
        .unwrap_or_default()
}

pub fn shortcuts_mut<F, R>(f: F) -> R
where
    F: FnOnce(&mut ShortcutManager) -> R,
    R: Default,
{
    let mut mgr = SHORTCUT_MANAGER.lock();
    mgr.as_mut().map_or(R::default(), f)
}

pub fn execute_shortcut_action(action: ShortcutAction) {
    match action {
        ShortcutAction::NextWindow => {
            kprintln!("[INPUT] Alt+Tab: next window");
            // Would call winmgr to switch windows
        }
        ShortcutAction::PrevWindow => {
            kprintln!("[INPUT] Alt+Shift+Tab: previous window");
        }
        ShortcutAction::CloseWindow => {
            kprintln!("[INPUT] Ctrl+W: close window");
        }
        ShortcutAction::NewTerminal => {
            kprintln!("[INPUT] Ctrl+N: new terminal");
            // Would spawn terminal app
        }
        ShortcutAction::QuitApp => {
            kprintln!("[INPUT] Ctrl+Q: quit application");
        }
        ShortcutAction::ShowHelp => {
            kprintln!("[INPUT] Ctrl+?: show help");
            // Would show help window
        }
        ShortcutAction::ToggleTheme => {
            kprintln!("[INPUT] Theme toggle");
        }
        ShortcutAction::ShowLauncher => {
            kprintln!("[INPUT] Ctrl+A: app launcher");
        }
        ShortcutAction::LockScreen => {
            kprintln!("[INPUT] Ctrl+Alt+L: lock screen");
        }
        ShortcutAction::TakeScreenshot => {
            kprintln!("[INPUT] Ctrl+Print: screenshot");
        }
        ShortcutAction::CyclePane => {
            kprintln!("[INPUT] Cycle pane");
        }
        ShortcutAction::SwitchPane1 => {
            kprintln!("[INPUT] Alt+1: switch to pane 1");
        }
        ShortcutAction::SwitchPane2 => {
            kprintln!("[INPUT] Alt+2: switch to pane 2");
        }
        ShortcutAction::SwitchPane3 => {
            kprintln!("[INPUT] Alt+3: switch to pane 3");
        }
    }
}
