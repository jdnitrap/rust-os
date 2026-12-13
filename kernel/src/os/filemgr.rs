#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

#[derive(Clone)]
pub struct FileEntry {
    pub name: alloc::string::String,
    pub is_dir: bool,
    pub size: u64,
}

pub struct FileManager {
    pub window_id: Option<WindowId>,
    pub current_path: alloc::string::String,
    pub entries: alloc::vec::Vec<FileEntry>,
    pub selected: usize,
}

impl FileManager {
    pub fn new() -> Self {
        FileManager {
            window_id: None,
            current_path: alloc::string::String::from("/"),
            entries: alloc::vec::Vec::new(),
            selected: 0,
        }
    }

    pub fn load_directory(&mut self, path: &str) -> bool {
        self.entries.clear();
        self.current_path = alloc::string::String::from(path);

        if path != "/" {
            self.entries.push(FileEntry {
                name: alloc::string::String::from(".."),
                is_dir: true,
                size: 0,
            });
        }

        match vfs_list_dir(path) {
            Ok(entries) => {
                self.entries.extend(entries);
                self.selected = 0;
                true
            }
            Err(_) => false,
        }
    }

    pub fn navigate(&mut self, name: &str) {
        let new_path = if name == ".." && self.current_path != "/" {
            if let Some(last_slash) = self.current_path.rfind('/') {
                if last_slash == 0 {
                    alloc::string::String::from("/")
                } else {
                    self.current_path.clone()[..last_slash].into()
                }
            } else {
                return;
            }
        } else {
            let mut path = self.current_path.clone();
            if path != "/" {
                path.push('/');
            }
            path.push_str(name);
            path
        };

        self.load_directory(&new_path);
    }

    pub fn selected_entry(&self) -> Option<&FileEntry> {
        self.entries.get(self.selected)
    }

    pub fn select_prev(&mut self) {
        if self.selected > 0 {
            self.selected -= 1;
        }
    }

    pub fn select_next(&mut self) {
        if self.selected + 1 < self.entries.len() {
            self.selected += 1;
        }
    }
}

static FILE_MGR: SpinLock<Option<FileManager>> = SpinLock::new(None);

pub fn filemgr_init() -> Option<WindowId> {
    let window_id = winmgr_create_window(
        alloc::string::String::from("File Manager"),
        50,
        50,
        600,
        400,
    )?;

    let mut mgr = FILE_MGR.lock();
    *mgr = Some(FileManager::new());

    if let Some(fm) = mgr.as_mut() {
        fm.window_id = Some(window_id);
        fm.load_directory("/");
    }

    Some(window_id)
}

pub fn filemgr_mut<F, R>(f: F) -> R
where
    F: FnOnce(&mut FileManager) -> R,
    R: Default,
{
    let mut mgr = FILE_MGR.lock();
    mgr.as_mut().map_or(R::default(), f)
}

pub fn filemgr_get<F, R>(f: F) -> R
where
    F: FnOnce(&FileManager) -> R,
    R: Default,
{
    let mgr = FILE_MGR.lock();
    mgr.as_ref().map_or(R::default(), f)
}

pub unsafe fn filemgr_render(fb: &mut Framebuffer) {
    filemgr_get(|fm| {
        let mut y = 100u32;

        let path_text = alloc::format!("Path: {}", fm.current_path);
        DEFAULT_FONT.draw_text(fb, 60, y, &path_text, Color::BLACK, Color::rgb(0xf0, 0xf0, 0xf0));
        y += 20;

        for (idx, entry) in fm.entries.iter().enumerate() {
            let prefix = if entry.is_dir { "[D] " } else { "[F] " };
            let text = alloc::format!("{}{}", prefix, entry.name);

            let (fg, bg) = if idx == fm.selected {
                (Color::WHITE, Color::rgb(0x20, 0x60, 0xc0))
            } else {
                (Color::BLACK, Color::rgb(0xf0, 0xf0, 0xf0))
            };

            DEFAULT_FONT.draw_text(fb, 60, y, &text, fg, bg);
            y += 12;

            if y > fb.height { break; }
        }
    });
}

pub extern "C" fn filemgr_main() {
    if filemgr_init().is_none() {
        return;
    }

    loop {
        if let Some(event) = input_poll() {
            match event {
                InputEvent::KeyPress { ch, .. } => {
                    match ch {
                        b'k' | b'\x1b' => filemgr_mut(|fm| fm.select_prev()),
                        b'j' | b' ' => filemgr_mut(|fm| fm.select_next()),
                        b'\n' => {
                            if let Some(entry) = filemgr_get(|fm| fm.selected_entry().cloned()) {
                                filemgr_mut(|fm| fm.navigate(&entry.name));
                            }
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }

        sleep_ticks(1);
    }
}

fn vfs_list_dir(path: &str) -> Result<alloc::vec::Vec<FileEntry>, ()> {
    let mut entries = alloc::vec::Vec::new();

    if path == "/" {
        entries.push(FileEntry { name: "bin".into(), is_dir: true, size: 0 });
        entries.push(FileEntry { name: "etc".into(), is_dir: true, size: 0 });
        entries.push(FileEntry { name: "home".into(), is_dir: true, size: 0 });
        entries.push(FileEntry { name: "system.conf".into(), is_dir: false, size: 1024 });
    } else if path.contains("bin") {
        entries.push(FileEntry { name: "ls".into(), is_dir: false, size: 2048 });
        entries.push(FileEntry { name: "cat".into(), is_dir: false, size: 1536 });
        entries.push(FileEntry { name: "shell".into(), is_dir: false, size: 4096 });
    } else if path.contains("home") {
        entries.push(FileEntry { name: "user".into(), is_dir: true, size: 0 });
        entries.push(FileEntry { name: "readme.txt".into(), is_dir: false, size: 512 });
    }

    Ok(entries)
}
