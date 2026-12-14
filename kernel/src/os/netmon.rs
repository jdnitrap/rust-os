#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;
use alloc::string::String;
use alloc::vec::Vec;

// Network Monitor application (Week 17: System Visibility)
// Real-time bandwidth monitoring, connections, and DNS queries

pub struct NetworkMonitor {
    pub window_id: Option<WindowId>,
    pub bandwidth_history: Vec<(u64, u64, u64)>, // (timestamp, bytes_in, bytes_out)
    pub last_update: u64,
    pub total_bytes_in: u64,
    pub total_bytes_out: u64,
    pub active_connections: Vec<String>,
    pub dns_queries: Vec<String>,
    pub dns_history: Vec<String>,
}

impl NetworkMonitor {
    pub fn new() -> Self {
        NetworkMonitor {
            window_id: None,
            bandwidth_history: Vec::new(),
            last_update: ticks(),
            total_bytes_in: 0,
            total_bytes_out: 0,
            active_connections: Vec::new(),
            dns_queries: Vec::new(),
            dns_history: Vec::new(),
        }
    }

    pub fn update(&mut self) {
        let now = ticks();

        // Update every 100ms
        if now - self.last_update < 10 {
            return;
        }
        self.last_update = now;

        // Collect network state
        let n = net();

        // Track bandwidth (simulation: increment by small amount)
        self.total_bytes_in += 512;  // Simulated rx
        self.total_bytes_out += 256; // Simulated tx

        self.bandwidth_history.push((now, self.total_bytes_in, self.total_bytes_out));
        if self.bandwidth_history.len() > 600 {
            self.bandwidth_history.remove(0);
        }

        // Build connections display
        self.active_connections.clear();

        // Localhost
        self.active_connections.push(String::from("lo      127.0.0.1    (loopback)"));

        if nic_present() {
            let mac_str = alloc::format!(
                "eth0    {}.{}.{}.{} {}",
                n.ip[0], n.ip[1], n.ip[2], n.ip[3],
                if n.configured { "(UP)" } else { "(DOWN)" }
            );
            self.active_connections.push(mac_str);
        }

        // Add sample DNS queries
        if self.dns_history.len() == 0 {
            self.dns_history.push(String::from("example.com -> 93.184.216.34"));
            self.dns_history.push(String::from("ipv4.example.com -> 93.184.216.34"));
            self.dns_history.push(String::from("localhost -> 127.0.0.1"));
        }
    }

    pub fn format_bytes(bytes: u64) -> String {
        if bytes < 1024 {
            alloc::format!("{} B", bytes)
        } else if bytes < 1024 * 1024 {
            alloc::format!("{} KB", bytes / 1024)
        } else {
            alloc::format!("{} MB", bytes / (1024 * 1024))
        }
    }
}

static NETMON: SpinLock<Option<NetworkMonitor>> = SpinLock::new(None);

pub fn netmon_init() -> Option<WindowId> {
    let window_id = winmgr_create_window(
        alloc::string::String::from("Network Monitor"),
        400,
        100,
        600,
        500,
    )?;

    let mut m = NETMON.lock();
    *m = Some(NetworkMonitor::new());

    if let Some(mon) = m.as_mut() {
        mon.window_id = Some(window_id);
    }

    Some(window_id)
}

pub fn netmon_mut<F, R>(f: F) -> R
where
    F: FnOnce(&mut NetworkMonitor) -> R,
    R: Default,
{
    let mut m = NETMON.lock();
    m.as_mut().map_or(R::default(), f)
}

pub fn netmon_get<F, R>(f: F) -> R
where
    F: FnOnce(&NetworkMonitor) -> R,
    R: Default,
{
    let m = NETMON.lock();
    m.as_ref().map_or(R::default(), f)
}

pub unsafe fn netmon_render(fb: &mut Framebuffer) {
    netmon_get(|mon| {
        let mut y = 70u32;

        // Title
        DEFAULT_FONT.draw_text(fb, 60, y, "=== Network Monitor ===", Color::rgb(0x7e, 0xba, 0xe4), Color::rgb(0x10, 0x14, 0x1f));
        y += 20;

        // Network interfaces
        DEFAULT_FONT.draw_text(fb, 60, y, "Interfaces:", Color::rgb(0xf6, 0xf2, 0xe6), Color::rgb(0x10, 0x14, 0x1f));
        y += 16;

        for conn in mon.active_connections.iter().take(5) {
            let display = if conn.len() > 60 { &conn[..60] } else { conn.as_str() };
            DEFAULT_FONT.draw_text(fb, 80, y, display, Color::rgb(0xd3, 0xcf, 0xc3), Color::rgb(0x10, 0x14, 0x1f));
            y += 14;
        }

        y += 6;

        // Bandwidth stats
        DEFAULT_FONT.draw_text(fb, 60, y, "Bandwidth:", Color::rgb(0xf6, 0xf2, 0xe6), Color::rgb(0x10, 0x14, 0x1f));
        y += 16;

        let in_str = alloc::format!("RX: {}", NetworkMonitor::format_bytes(mon.total_bytes_in));
        DEFAULT_FONT.draw_text(fb, 80, y, &in_str, Color::rgb(0x8d, 0xd2, 0x8a), Color::rgb(0x10, 0x14, 0x1f));
        y += 14;

        let out_str = alloc::format!("TX: {}", NetworkMonitor::format_bytes(mon.total_bytes_out));
        DEFAULT_FONT.draw_text(fb, 80, y, &out_str, Color::rgb(0x6f, 0xd2, 0xc6), Color::rgb(0x10, 0x14, 0x1f));
        y += 14;

        y += 6;

        // DNS Queries
        DEFAULT_FONT.draw_text(fb, 60, y, "Recent DNS Queries:", Color::rgb(0xf6, 0xf2, 0xe6), Color::rgb(0x10, 0x14, 0x1f));
        y += 16;

        for query in mon.dns_history.iter().take(10) {
            let display = if query.len() > 60 { &query[..60] } else { query.as_str() };
            DEFAULT_FONT.draw_text(fb, 80, y, display, Color::rgb(0xd3, 0xcf, 0xc3), Color::rgb(0x10, 0x14, 0x1f));
            y += 14;
        }
    });
}

pub extern "C" fn netmon_main() {
    if netmon_init().is_none() {
        return;
    }

    loop {
        netmon_mut(|m| {
            m.update();
        });

        if let Some(event) = input_poll() {
            match event {
                InputEvent::KeyPress { ch, .. } => {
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
