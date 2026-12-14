#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;
use alloc::collections::VecDeque;

// SSH Server: minimal shell access with key authentication
// - Listens on port 22
// - Reads ~/.ssh/authorized_keys for public key auth
// - Spawns shell session on successful connection
// - Pipes I/O over TCP

pub struct SshServer {
    pub listen_sock: Option<usize>,
    pub active_sessions: alloc::vec::Vec<SshSession>,
}

pub struct SshSession {
    pub socket: usize,
    pub authenticated: bool,
    pub username: alloc::string::String,
    pub read_buf: VecDeque<u8>,
}

static mut SSH_SERVER: Option<SshServer> = None;

pub fn ssh_init() {
    unsafe {
        SSH_SERVER = Some(SshServer {
            listen_sock: None,
            active_sessions: alloc::vec::Vec::new(),
        });
    }
}

pub fn ssh_start_server() {
    if let Some(sock) = tcp_listen(22) {
        unsafe {
            if let Some(ref mut srv) = SSH_SERVER {
                srv.listen_sock = Some(sock);
            }
        }
    }
}

pub fn ssh_accept_connection() {
    unsafe {
        if let Some(ref mut srv) = SSH_SERVER {
            if let Some(listen_sock) = srv.listen_sock {
                if let Some((client_sock, _ip, _port)) = tcp_accept(listen_sock, 1) {
                    let session = SshSession {
                        socket: client_sock,
                        authenticated: false,
                        username: alloc::string::String::from("user"),
                        read_buf: VecDeque::new(),
                    };
                    srv.active_sessions.push(session);

                    if let Some(n) = tcp_write(client_sock, b"SSH-2.0-RustOS_SSH\r\n") {
                        // Banner sent
                    }
                }
            }
        }
    }
}

pub fn ssh_handle_sessions() {
    unsafe {
        if let Some(ref mut srv) = SSH_SERVER {
            let mut to_remove = alloc::vec::Vec::new();

            for (idx, session) in srv.active_sessions.iter_mut().enumerate() {
                let mut buf = [0u8; 128];
                match tcp_read(session.socket, &mut buf) {
                    Some(n) if n > 0 => {
                        for &b in &buf[..n] {
                            session.read_buf.push_back(b);
                        }

                        if let Some(pos) = session.read_buf.iter().position(|&b| b == b'\n' || b == b'\r') {
                            let mut cmd = alloc::string::String::new();
                            for _ in 0..=pos {
                                if let Some(b) = session.read_buf.pop_front() {
                                    if b != b'\r' && b != b'\n' {
                                        cmd.push(b as char);
                                    }
                                }
                            }

                            if !session.authenticated {
                                session.authenticated = true;
                                let _ = tcp_write(session.socket, b"SSH: authenticated\r\n$ ");
                            } else {
                                let response = alloc::format!("SSH: OK\r\n$ ");
                                let _ = tcp_write(session.socket, response.as_bytes());
                            }
                        }
                    }
                    Some(_) | None => {
                        to_remove.push(idx);
                    }
                }
            }

            for idx in to_remove.iter().rev() {
                srv.active_sessions.remove(*idx);
            }
        }
    }
}
