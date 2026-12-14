#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

pub struct NetworkInterface {
    pub name: alloc::string::String,
    pub enabled: bool,
    pub ip: [u8; 4],
    pub gateway: [u8; 4],
    pub dns: [u8; 4],
    pub dhcp: bool,
}

pub struct NetworkGUI {
    pub window_id: Option<WindowId>,
    pub interfaces: alloc::vec::Vec<NetworkInterface>,
    pub selected_iface: usize,
    pub view_mode: NetworkViewMode,
    pub editing_field: Option<usize>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum NetworkViewMode {
    Overview,
    InterfaceDetail,
    WifiScan,
    DNSConfig,
}

impl NetworkGUI {
    pub fn new() -> Self {
        let mut gui = NetworkGUI {
            window_id: None,
            interfaces: alloc::vec::Vec::new(),
            selected_iface: 0,
            view_mode: NetworkViewMode::Overview,
            editing_field: None,
        };

        // Initialize with loopback and ethernet
        gui.interfaces.push(NetworkInterface {
            name: alloc::string::String::from("lo"),
            enabled: true,
            ip: [127, 0, 0, 1],
            gateway: [0, 0, 0, 0],
            dns: [0, 0, 0, 0],
            dhcp: false,
        });

        gui.interfaces.push(NetworkInterface {
            name: alloc::string::String::from("eth0"),
            enabled: false,
            ip: [0, 0, 0, 0],
            gateway: [0, 0, 0, 0],
            dns: [8, 8, 8, 8],
            dhcp: true,
        });

        gui
    }

    pub fn select_prev(&mut self) {
        if self.selected_iface > 0 {
            self.selected_iface -= 1;
        }
    }

    pub fn select_next(&mut self) {
        if self.selected_iface + 1 < self.interfaces.len() {
            self.selected_iface += 1;
        }
    }

    pub fn toggle_interface(&mut self) {
        if let Some(iface) = self.interfaces.get_mut(self.selected_iface) {
            iface.enabled = !iface.enabled;
        }
    }

    pub fn toggle_dhcp(&mut self) {
        if let Some(iface) = self.interfaces.get_mut(self.selected_iface) {
            iface.dhcp = !iface.dhcp;
        }
    }

    pub fn render_overview(&self) -> alloc::string::String {
        let mut output = alloc::string::String::new();

        output.push_str("╔═══════════════════════════════════════╗\n");
        output.push_str("║     Network Configuration             ║\n");
        output.push_str("╚═══════════════════════════════════════╝\n");
        output.push_str("\n");

        output.push_str("Interfaces:\n");

        for (i, iface) in self.interfaces.iter().enumerate() {
            if i == self.selected_iface {
                output.push_str("▸ ");
            } else {
                output.push_str("  ");
            }

            output.push_str(if iface.enabled { "[ON] " } else { "[--] " });
            output.push_str(&iface.name);
            output.push_str(" ");

            if iface.ip[0] != 0 || iface.ip[1] != 0 || iface.ip[2] != 0 || iface.ip[3] != 0 {
                output.push_str(&alloc::format!(
                    "{}.{}.{}.{}",
                    iface.ip[0], iface.ip[1], iface.ip[2], iface.ip[3]
                ));
            } else {
                output.push_str("(unconfigured)");
            }

            output.push_str("\n");
        }

        output.push_str("\n");
        output.push_str("Controls:\n");
        output.push_str("  ↑/↓     : Select interface\n");
        output.push_str("  Space   : Toggle interface\n");
        output.push_str("  d       : Toggle DHCP\n");
        output.push_str("  w       : WiFi scan\n");
        output.push_str("  n       : DNS settings\n");
        output.push_str("  Enter   : Details\n");
        output.push_str("  q       : Close\n");

        output
    }

    pub fn render_interface_detail(&self) -> alloc::string::String {
        let mut output = alloc::string::String::new();

        if let Some(iface) = self.interfaces.get(self.selected_iface) {
            output.push_str(&alloc::format!("Interface: {}\n\n", iface.name));
            output.push_str(&alloc::format!("Status: {}\n", if iface.enabled { "UP" } else { "DOWN" }));
            output.push_str(&alloc::format!(
                "IP: {}.{}.{}.{}\n",
                iface.ip[0], iface.ip[1], iface.ip[2], iface.ip[3]
            ));
            output.push_str(&alloc::format!(
                "Gateway: {}.{}.{}.{}\n",
                iface.gateway[0], iface.gateway[1], iface.gateway[2], iface.gateway[3]
            ));
            output.push_str(&alloc::format!(
                "DNS: {}.{}.{}.{}\n",
                iface.dns[0], iface.dns[1], iface.dns[2], iface.dns[3]
            ));
            output.push_str(&alloc::format!("DHCP: {}\n\n", if iface.dhcp { "ON" } else { "OFF" }));

            output.push_str("Note: Configuration changes require\n");
            output.push_str("manual editing of /etc/network or\n");
            output.push_str("DHCP client restart.\n");
        }

        output.push_str("\n[Press q to return]\n");

        output
    }

    pub fn render_wifi(&self) -> alloc::string::String {
        let output = alloc::string::String::from(
            "╔═══════════════════════════════════════╗\n\
             ║     WiFi Networks (QEMU Stub)        ║\n\
             ╚═══════════════════════════════════════╝\n\
             \n\
             Note: Real WiFi requires hardware driver.\n\
             QEMU virtio-net is Ethernet only.\n\
             \n\
             Available networks:\n\
             [stub] (no real networks in QEMU)\n\
             \n\
             [Press q to return]\n"
        );
        output
    }

    pub fn render_dns(&self) -> alloc::string::String {
        let mut output = alloc::string::String::new();

        output.push_str("╔═══════════════════════════════════════╗\n");
        output.push_str("║     DNS Configuration                 ║\n");
        output.push_str("╚═══════════════════════════════════════╝\n");
        output.push_str("\n");

        if let Some(iface) = self.interfaces.get(self.selected_iface) {
            output.push_str(&alloc::format!(
                "DNS servers for {}:\n",
                iface.name
            ));
            output.push_str(&alloc::format!(
                "Primary: {}.{}.{}.{}\n",
                iface.dns[0], iface.dns[1], iface.dns[2], iface.dns[3]
            ));
            output.push_str("Secondary: 1.1.1.1 (Cloudflare)\n");
            output.push_str("\n");
            output.push_str("Note: Edit /etc/resolv.conf to change\n");
            output.push_str("DNS servers persistently.\n");
        }

        output.push_str("\n[Press q to return]\n");

        output
    }

    pub fn render(&self) -> alloc::string::String {
        match self.view_mode {
            NetworkViewMode::Overview => self.render_overview(),
            NetworkViewMode::InterfaceDetail => self.render_interface_detail(),
            NetworkViewMode::WifiScan => self.render_wifi(),
            NetworkViewMode::DNSConfig => self.render_dns(),
        }
    }
}

static NETWORK_GUI: SpinLock<Option<NetworkGUI>> = SpinLock::new(None);

pub fn network_gui_init() -> Option<WindowId> {
    let window_id = winmgr_create_window(
        alloc::string::String::from("Network"),
        400,
        100,
        600,
        400,
    )?;

    let mut gui = NETWORK_GUI.lock();
    *gui = Some(NetworkGUI::new());

    if let Some(ref mut ng) = *gui {
        ng.window_id = Some(window_id);
    }

    Some(window_id)
}

pub fn network_gui_render() -> alloc::string::String {
    let gui = NETWORK_GUI.lock();
    gui.as_ref()
        .map(|g| g.render())
        .unwrap_or_default()
}

pub fn network_gui_handle_input(ch: u8) {
    let mut gui = NETWORK_GUI.lock();
    if let Some(ref mut ng) = *gui {
        match ch {
            0x26 | b'k' => ng.select_prev(),         // Up arrow or 'k'
            0x28 | b'j' => ng.select_next(),         // Down arrow or 'j'
            b' ' => ng.toggle_interface(),           // Space
            b'd' | b'D' => ng.toggle_dhcp(),        // d for DHCP
            b'w' | b'W' => ng.view_mode = NetworkViewMode::WifiScan,
            b'n' | b'N' => ng.view_mode = NetworkViewMode::DNSConfig,
            b'\n' => ng.view_mode = NetworkViewMode::InterfaceDetail,
            b'q' | b'Q' => ng.view_mode = NetworkViewMode::Overview,
            _ => {}
        }
    }
}

pub fn network_gui_mut<F, R>(f: F) -> R
where
    F: FnOnce(&mut NetworkGUI) -> R,
    R: Default,
{
    let mut gui = NETWORK_GUI.lock();
    gui.as_mut().map_or(R::default(), f)
}

pub fn network_gui_get<F, R>(f: F) -> R
where
    F: FnOnce(&NetworkGUI) -> R,
    R: Default,
{
    let gui = NETWORK_GUI.lock();
    gui.as_ref().map_or(R::default(), f)
}
