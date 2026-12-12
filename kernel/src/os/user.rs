#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;
use alloc::string::String;
use alloc::vec::Vec;

// Ring-3 processes: ELF64 loader, private address spaces, int 0x80 syscalls.



const USER_MIN: u64 = 0x4000_0000;
const USER_MAX: u64 = 0x8000_0000;
const STACK_TOP: u64 = 0x7ff0_0000;
const STACK_PAGES: u64 = 8;
const USER_HEAP: u64 = 0x5000_0000;
const USER_HEAP_MAX: u64 = 16 << 20;

pub struct ExecArgs {
    pub data: &'static [u8],
    pub cmdline: String,
    pub fds: Vec<Option<Fd>>,
    pub cwd: String,
    pub caps: u32,
}

/// Run an ELF image from memory as a new process.
pub fn exec(name: &'static str, data: &'static [u8], cmdline: &str) -> usize {
    exec_with(name, data, cmdline, default_fds(), String::new(), default_caps())
}

pub fn exec_with(name: &'static str, data: &'static [u8], cmdline: &str, fds: Vec<Option<Fd>>, cwd: String, caps: u32) -> usize {
    let args = alloc::boxed::Box::new(ExecArgs { data, cmdline: String::from(cmdline), fds, cwd, caps });
    spawn_arg(name, user_entry, alloc::boxed::Box::into_raw(args) as u64)
}

fn rd16(d: &[u8], o: usize) -> u64 { u16::from_le_bytes([d[o], d[o + 1]]) as u64 }
fn rd32(d: &[u8], o: usize) -> u64 { u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]]) as u64 }
fn rd64(d: &[u8], o: usize) -> u64 {
    let mut b = [0u8; 8];
    b.copy_from_slice(&d[o..o + 8]);
    u64::from_le_bytes(b)
}

fn map_user_page(root: u64, maps: &mut Vec<UMap>, vpage: u64, writable: bool, exec: bool) -> Option<u64> {
    // reuse a page already mapped by an earlier segment
    if let Some(&(_, f)) = unsafe { LOAD_PAGES.iter().find(|&&(v, _)| v == vpage) } {
        if let Some(m) = maps.iter_mut().find(|m| m.va == vpage) {
            m.rw |= writable;
            m.exec |= exec;
            let fl = m.flags();
            map_page_in(root, vpage, f, fl);
        }
        return Some(f);
    }
    let f = alloc_frame()?;
    unsafe { core::ptr::write_bytes(pptr::<u8>(f), 0, 4096) };
    let um = UMap { va: vpage, frame: f, rw: writable, exec };
    maps.push(um);
    if !map_page_in(root, vpage, f, um.flags()) { return None; }
    unsafe { LOAD_PAGES.push((vpage, f)) };
    Some(f)
}

static mut LOAD_PAGES: Vec<(u64, u64)> = Vec::new(); // only touched with IRQs off during load

fn load_elf(root: u64, d: &[u8], frames: &mut Vec<UMap>) -> Result<u64, &'static str> {
    if d.len() < 64 || &d[0..4] != b"\x7fELF" || d[4] != 2 || d[5] != 1 { return Err("not an ELF64 LE file"); }
    if rd16(d, 18) != 0x3e { return Err("not x86_64"); }
    let entry = rd64(d, 24);
    let phoff = rd64(d, 32) as usize;
    let phentsize = rd16(d, 54) as usize;
    let phnum = rd16(d, 56) as usize;
    unsafe { LOAD_PAGES.clear(); }
    for i in 0..phnum {
        let ph = phoff + i * phentsize;
        if ph + 56 > d.len() { return Err("bad program header"); }
        if rd32(d, ph) != 1 { continue; } // PT_LOAD
        let flags = rd32(d, ph + 4);
        let off = rd64(d, ph + 8) as usize;
        let vaddr = rd64(d, ph + 16);
        let filesz = rd64(d, ph + 32) as usize;
        let memsz = rd64(d, ph + 40);
        if vaddr < USER_MIN || vaddr.checked_add(memsz).map_or(true, |e| e > USER_MAX - 0x20_0000) { return Err("segment outside user range"); }
        if off.checked_add(filesz).map_or(true, |e| e > d.len()) || filesz as u64 > memsz { return Err("segment outside file"); }
        let writable = flags & 2 != 0;
        let exec = flags & 1 != 0;
        let mut page = vaddr & !0xfff;
        while page < vaddr + memsz {
            let f = map_user_page(root, frames, page, writable, exec).ok_or("out of memory")?;
            // copy the file bytes that fall on this page
            let lo = core::cmp::max(page, vaddr);
            let hi = core::cmp::min(page + 4096, vaddr + filesz as u64);
            if hi > lo {
                unsafe {
                    core::ptr::copy_nonoverlapping(
                        d.as_ptr().add(off + (lo - vaddr) as usize),
                        pptr::<u8>(f + (lo - page)),
                        (hi - lo) as usize,
                    );
                }
            }
            page += 4096;
        }
    }
    if entry < USER_MIN || entry >= USER_MAX { return Err("bad entry point"); }
    Ok(entry)
}

fn setup_stack(root: u64, maps: &mut Vec<UMap>) -> bool {
    for i in 1..=STACK_PAGES {
        let f = match alloc_frame() { Some(f) => f, None => return false };
        unsafe { core::ptr::write_bytes(pptr::<u8>(f), 0, 4096) };
        let va = STACK_TOP - i * 4096;
        let um = UMap { va, frame: f, rw: true, exec: false };
        maps.push(um);
        if !map_page_in(root, va, f, um.flags()) { return false; }
    }
    true
}

extern "C" fn user_entry() {
    unsafe {
        irq_save(); // interrupts stay off until iretq loads IF=1
        let tasks = &mut *core::ptr::addr_of_mut!(TASKS);
        let me = CURRENT;
        let args = alloc::boxed::Box::from_raw(tasks[me].arg as *mut ExecArgs);
        let root = match new_address_space() { Some(r) => r, None => { com1_write_string("exec: out of memory\n"); task_exit(); return; } };
        tasks[me].cr3 = root;
        write_cr3(root);
        let mut frames: Vec<UMap> = Vec::new();
        let entry = match load_elf(root, args.data, &mut frames) {
            Ok(e) => e,
            Err(msg) => {
                com1_write_string("exec: ");
                com1_write_string(msg);
                com1_write_string("\n");
                tasks[me].umaps = frames;
                task_exit();
                return;
            }
        };
        if !setup_stack(root, &mut frames) {
            com1_write_string("exec: out of memory\n");
            tasks[me].umaps = frames;
            task_exit();
            return;
        }
        tasks[me].umaps = frames;
        tasks[me].cmdline = args.cmdline.clone();
        let mut args = args;
        tasks[me].fds = core::mem::take(&mut args.fds);
        tasks[me].cwd = core::mem::take(&mut args.cwd);
        tasks[me].caps = args.caps;
        drop(args);
        tasks[me].in_kernel = false;
        // enter ring 3 (IF=1 via rflags 0x202); rsp = top-8 so the entry sees an ABI-aligned stack
        core::arch::asm!(
            "push 0x1b",
            "push {sp}",
            "push 0x202",
            "push 0x23",
            "push {ip}",
            "iretq",
            sp = in(reg) STACK_TOP - 8,
            ip = in(reg) entry,
            options(noreturn)
        );
    }
}

/// Release a dead process's frames and page tables (called when the scheduler reaps it).
pub fn user_free(t: &mut Task) {
    if t.cr3 != 0 {
        for m in t.umaps.drain(..) { free_frame(m.frame); }
        free_address_space(t.cr3);
        t.cr3 = 0;
    }
}

fn user_str(ptr: u64, len: u64) -> Option<String> { user_string(ptr, len) }

#[no_mangle]
pub extern "C" fn syscall_dispatch(f: &mut TrapFrame) {
    unsafe { (&mut *core::ptr::addr_of_mut!(TASKS))[CURRENT].in_kernel = true; }
    let (nr, a1, a2, a3, a4, a5) = (f.rax, f.rdi, f.rsi, f.rdx, f.r8, f.r9);
    let r = syscall_inner(f, nr, a1, a2, a3, a4, a5);
    f.rax = r;
    unsafe {
        if (&*core::ptr::addr_of!(TASKS))[CURRENT].killed {
            task_exit(); // never returns
        }
        deliver_signals(f);
        (&mut *core::ptr::addr_of_mut!(TASKS))[CURRENT].in_kernel = false;
    }
}

const ERR: u64 = u64::MAX;

/// Syscall table. User memory is only ever touched through `usermem` (copy_from_user / copy_to_user).
fn syscall_inner(f: &mut TrapFrame, nr: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u64 {
    if !cap_check(nr, a1, a3) { return ERR; }
    match nr {
        1 => {
            // write_console(ptr, len)
            match user_bytes(a1, a2, 1024) {
                Some(b) => { let g = irq_save(); for &c in &b { com1_write_byte(c); } irq_restore(g); a2 }
                None => { com1_write_string("[syscall] write: bad pointer rejected\n"); ERR }
            }
        }
        2 => {
            unsafe { (&mut *core::ptr::addr_of_mut!(TASKS))[CURRENT].exit_code = a1; }
            task_exit();
            0
        }
        3 => { sleep_ticks(a1); 0 }
        4 => ticks(),
        5 => { yield_now(); 0 }
        6 => {
            // readfile(name_ptr, name_len, buf_ptr, buf_len) -> file size
            let name = match user_str(a1, a2) { Some(n) => normalize(&cur_cwd(), &n), None => return ERR };
            if a4 > 1 << 20 || !user_check(a3, a4, true) { return ERR; }
            match vfs_read_all(&name) {
                Some(d) => {
                    let n = core::cmp::min(d.len() as u64, a4) as usize;
                    if !copy_to_user(a3, &d[..n]) { return ERR; }
                    d.len() as u64
                }
                None => ERR,
            }
        }
        7 => {
            // getarg(buf, cap) -> length of command-line argument
            if !user_check(a1, a2, true) { return ERR; }
            let c = unsafe { (&*core::ptr::addr_of!(TASKS))[CURRENT].cmdline.clone() };
            let n = core::cmp::min(c.len() as u64, a2) as usize;
            if copy_to_user(a1, &c.as_bytes()[..n]) { n as u64 } else { ERR }
        }
        8 => unsafe { CURRENT as u64 },
        9 => sys_sbrk(a1),
        10 => {
            // spawn(name_ptr, name_len, arg_ptr, arg_len) -> pid
            let name = match user_str(a1, a2) { Some(n) => n, None => return ERR };
            let arg = match user_str(a3, a4) { Some(n) => n, None => return ERR };
            match fs_find(&alloc::format!("bin/{}", name)) {
                Some(d) => {
                    let n: &'static str = intern(&name);
                    exec_with(n, d, &arg, default_fds(), cur_cwd(), cur_caps()) as u64
                }
                None => ERR,
            }
        }
        11 => wait_code(a1 as usize).unwrap_or(ERR),
        12 => loop {
            if let Some(c) = console_getc() { return c as u64; }
            if cur_interrupted() { return ERR; }
            sleep_ticks(1);
        },
        13 => {
            // readdir(index, buf, cap) -> name length, or ERR past the end
            if a3 > 256 || !user_check(a2, a3, true) { return ERR; }
            match vfs_list().get(a1 as usize) {
                Some((n, _)) => {
                    let k = core::cmp::min(n.len() as u64, a3) as usize;
                    if copy_to_user(a2, &n.as_bytes()[..k]) { k as u64 } else { ERR }
                }
                None => ERR,
            }
        }
        14 => {
            // spawn2(name_ptr, name_len, arg_ptr, arg_len, stdio) ; stdio = stdin_fd | stdout_fd << 16 (0xffff = inherit)
            let name = match user_str(a1, a2) { Some(n) => n, None => return ERR };
            let arg = match user_str(a3, a4) { Some(n) => n, None => return ERR };
            let d = match fs_find(&alloc::format!("bin/{}", name)) { Some(d) => d, None => return ERR };
            let inh = |want: u64, def: usize| -> Option<Fd> {
                let idx = if want == 0xffff { def } else { want as usize };
                let tasks = unsafe { &*core::ptr::addr_of!(TASKS) };
                tasks[unsafe { CURRENT }].fds.get(idx).and_then(|x| x.clone())
            };
            let mut fds: Vec<Option<Fd>> = Vec::new();
            fds.push(inh(a5 & 0xffff, 0));
            fds.push(inh((a5 >> 16) & 0xffff, 1));
            fds.push(Some(Fd::Console));
            let n: &'static str = intern(&name);
            exec_with(n, d, &arg, fds, cur_cwd(), cur_caps()) as u64
        }
        15 => {
            // kill(pid, sig): sig 0 means SIGKILL (compat); signals to self are allowed except SIGKILL
            let me = unsafe { CURRENT };
            let sig = if a2 == 0 { SIGKILL } else { a2 as u32 };
            if a1 == 0 || (a1 as usize == me && sig == SIGKILL) { return ERR; }
            let g = irq_save();
            let r = send_signal(a1 as usize, sig);
            irq_restore(g);
            if r { 0 } else { ERR }
        }
        16 => {
            // taskinfo(index, buf, cap) -> length of "pid name state" line; ERR past the end
            if a3 > 128 || !user_check(a2, a3, true) { return ERR; }
            let g = irq_save();
            let tasks = unsafe { &*core::ptr::addr_of!(TASKS) };
            let line = tasks.get(a1 as usize).map(|t| {
                let st = match t.state { T_READY => "run", T_SLEEP => "sleep", _ => "dead" };
                alloc::format!("{} {} {}", a1, t.name, st)
            });
            irq_restore(g);
            match line {
                Some(l) => { let k = core::cmp::min(l.len() as u64, a3) as usize; if copy_to_user(a2, &l.as_bytes()[..k]) { k as u64 } else { ERR } }
                None => ERR,
            }
        }
        17 => match disk_sync() { Ok(n) => n as u64, Err(_) => ERR },
        18 => sys_fork(f),
        19 => sys_exec(f, a1, a2, a3, a4),
        20 => {
            // open(path_ptr, path_len, flags) -> fd
            let name = match user_str(a1, a2) { Some(n) => normalize(&cur_cwd(), &n), None => return ERR };
            let fd = match vfs_open(&name, a3) { Some(f) => f, None => return ERR };
            let t = unsafe { &mut (&mut *core::ptr::addr_of_mut!(TASKS))[CURRENT] };
            match t.fds.iter().position(|x| x.is_none()) {
                Some(i) => { t.fds[i] = Some(fd); i as u64 }
                None => { t.fds.push(Some(fd)); (t.fds.len() - 1) as u64 }
            }
        }
        21 => {
            let t = unsafe { &mut (&mut *core::ptr::addr_of_mut!(TASKS))[CURRENT] };
            match t.fds.get_mut(a1 as usize) {
                Some(slot) if slot.is_some() => { let old = slot.take(); drop(old); 0 }
                _ => ERR,
            }
        }
        22 | 23 => sys_rw(nr == 22, a1, a2, a3),
        24 => {
            // pipe(fds_ptr: [u32; 2]) -> 0
            if !user_check(a1, 8, true) { return ERR; }
            let id = pipe_new();
            let t = unsafe { &mut (&mut *core::ptr::addr_of_mut!(TASKS))[CURRENT] };
            let mut put = |fd: Fd| -> u32 {
                match t.fds.iter().position(|x| x.is_none()) {
                    Some(i) => { t.fds[i] = Some(fd); i as u32 }
                    None => { t.fds.push(Some(fd)); (t.fds.len() - 1) as u32 }
                }
            };
            let r = put(Fd::PipeR(id));
            let w = put(Fd::PipeW(id));
            user_write_u32(a1, r);
            user_write_u32(a1 + 4, w);
            0
        }
        58 => {
            // setcaps(mask): intersect with the current set (caps can only shrink) -> new set
            let t = unsafe { &mut (&mut *core::ptr::addr_of_mut!(TASKS))[CURRENT] };
            t.caps &= a1 as u32;
            t.caps as u64
        }
        59 => cur_caps() as u64,
        50 => {
            // netinfo(buf, cap) -> length of "mac=.. ip=.. mask=.. gw=.. dns=.. up|down"
            let line = netinfo_string();
            let n = core::cmp::min(line.len() as u64, a2) as usize;
            if user_check(a1, a2, true) && copy_to_user(a1, &line.as_bytes()[..n]) { n as u64 } else { ERR }
        }
        51 => {
            // udp_socket(port) -> fd   (port 0 = ephemeral)
            let id = match udp_open(a1 as u16) { Some(i) => i, None => return ERR };
            let t = unsafe { &mut (&mut *core::ptr::addr_of_mut!(TASKS))[CURRENT] };
            let fd = Fd::Udp(id);
            match t.fds.iter().position(|x| x.is_none()) {
                Some(i) => { t.fds[i] = Some(fd); i as u64 }
                None => { t.fds.push(Some(fd)); (t.fds.len() - 1) as u64 }
            }
        }
        52 => {
            // sendto(fd, dst_ip(be u32), dst_port, buf, len)
            let id = match sock_id(a1) { Some(i) => i, None => return ERR };
            let data = match user_bytes(a4, a5, 1400) { Some(d) => d, None => return ERR };
            if udp_sendto(id, u32_to_ip(a2 as u32), a3 as u16, &data) { a5 } else { ERR }
        }
        53 => {
            // recvfrom(fd, buf, cap, timeout_ticks, src_ptr -> [ip be u32, port u32]) -> len
            let id = match sock_id(a1) { Some(i) => i, None => return ERR };
            if a3 > 2048 || !user_check(a2, a3, true) || (a5 != 0 && !user_check(a5, 8, true)) { return ERR; }
            match udp_recvfrom(id, a4) {
                Some((ip, port, data)) => {
                    let n = core::cmp::min(data.len() as u64, a3) as usize;
                    if !copy_to_user(a2, &data[..n]) { return ERR; }
                    if a5 != 0 { user_write_u32(a5, ip_to_u32(ip)); user_write_u32(a5 + 4, port as u32); }
                    n as u64
                }
                None => ERR,
            }
        }
        54 => {
            // ping(ip be u32, timeout_ticks) -> rtt in ticks
            match ping(u32_to_ip(a1 as u32), a2) { Some(t) => t, None => ERR }
        }
        55 => {
            // tcp_connect(ip be u32, port) -> fd
            let id = match tcp_connect(u32_to_ip(a1 as u32), a2 as u16) { Some(i) => i, None => return ERR };
            install_fd(Fd::Tcp(id))
        }
        56 => {
            // tcp_listen(port) -> fd
            let id = match tcp_listen(a1 as u16) { Some(i) => i, None => return ERR };
            install_fd(Fd::Tcp(id))
        }
        57 => {
            // tcp_accept(listen_fd, timeout_ticks, peer_ptr -> [ip be u32, port u32]) -> fd
            let lid = match sock_tcp_id(a1) { Some(i) => i, None => return ERR };
            if a3 != 0 && !user_check(a3, 8, true) { return ERR; }
            match tcp_accept(lid, a2) {
                Some((id, ip, port)) => {
                    if a3 != 0 { user_write_u32(a3, ip_to_u32(ip)); user_write_u32(a3 + 4, port as u32); }
                    install_fd(Fd::Tcp(id))
                }
                None => ERR,
            }
        }
        26 => {
            let name = match user_str(a1, a2) { Some(n) => normalize(&cur_cwd(), &n), None => return ERR };
            if vfs_unlink(&name) { 0 } else { ERR }
        }
        27 | 28 | 31 => {
            // mkdir / chdir / rmdir (path_ptr, path_len)
            let path = match user_str(a1, a2) { Some(n) => normalize(&cur_cwd(), &n), None => return ERR };
            let ok = match nr {
                27 => vfs_mkdir(&path),
                31 => vfs_rmdir(&path),
                _ => {
                    if is_dir(&path) {
                        unsafe { (&mut *core::ptr::addr_of_mut!(TASKS))[CURRENT].cwd = path; }
                        true
                    } else { false }
                }
            };
            if ok { 0 } else { ERR }
        }
        29 => {
            // getcwd(buf, cap) -> length (absolute, leading '/')
            if !user_check(a1, a2, true) { return ERR; }
            let cwd = alloc::format!("/{}", cur_cwd());
            let n = core::cmp::min(cwd.len() as u64, a2) as usize;
            if copy_to_user(a1, &cwd.as_bytes()[..n]) { n as u64 } else { ERR }
        }
        30 => {
            // readdir2(path_ptr, path_len, index, buf, cap) -> len of "d|f size name"; ERR at end / not a dir
            let path = match user_str(a1, a2) { Some(n) => normalize(&cur_cwd(), &n), None => return ERR };
            if a5 > 256 || !user_check(a4, a5, true) || !is_dir(&path) { return ERR; }
            match list_dir(&path).get(a3 as usize) {
                Some((name, d, sz)) => {
                    let line = alloc::format!("{} {} {}", if *d { 'd' } else { 'f' }, sz, name);
                    let n = core::cmp::min(line.len() as u64, a5) as usize;
                    if copy_to_user(a4, &line.as_bytes()[..n]) { n as u64 } else { ERR }
                }
                None => ERR,
            }
        }
        32 => sys_signal(a1, a2, a3),
        33 => sys_sigreturn(f),
        40 => {
            // getrandom(buf, len) -> len
            if a2 > 4096 || !user_check(a1, a2, true) { return ERR; }
            let mut b = alloc::vec![0u8; a2 as usize];
            fill_random(&mut b);
            if copy_to_user(a1, &b) { a2 } else { ERR }
        }
        41 => unix_time(),
        60 => {
            // klog(buf, cap, skip) -> bytes copied: the retained kernel log from byte `skip` (needs the `log` capability)
            let log = KLOG.snapshot();
            let skip = core::cmp::min(a3 as usize, log.len());
            let n = core::cmp::min(log.len() - skip, a2 as usize);
            if !user_check(a1, a2, true) || !copy_to_user(a1, &log[skip..skip + n]) { return ERR; }
            n as u64
        }
        62 => poweroff(),
        63 => reboot(),
        61 => {
            // sysinfo(buf, cap) -> length of the status text (same as the kernel shell `status`)
            let s = status_string();
            let n = core::cmp::min(s.len() as u64, a2) as usize;
            if user_check(a1, a2, true) && copy_to_user(a1, &s.as_bytes()[..n]) { n as u64 } else { ERR }
        }
        _ => ERR,
    }
}

/// read(fd, buf, len) / write(fd, buf, len) through a kernel bounce buffer (never holds user references while blocking).
fn sys_rw(is_read: bool, fdn: u64, buf: u64, len: u64) -> u64 {
    if len > 1 << 20 || !user_check(buf, len, is_read) { return ERR; }
    let me = unsafe { CURRENT };
    let need = unsafe { (&*core::ptr::addr_of!(TASKS))[me].fds.get(fdn as usize).and_then(|x| x.as_ref()).map_or(0, |f| fd_cap_need(f, is_read)) };
    if !cap_require(need, if is_read { 22 } else { 23 }) { return ERR; }
    // The Fd is moved out while blocking so the task table is not borrowed across a sleep.
    let mut fd = {
        let g = irq_save();
        let tasks = unsafe { &mut *core::ptr::addr_of_mut!(TASKS) };
        let r = tasks[me].fds.get_mut(fdn as usize).and_then(|s| s.take());
        irq_restore(g);
        match r { Some(fd) => fd, None => return ERR }
    };
    let result: Option<usize> = if is_read {
        let mut bounce = alloc::vec![0u8; core::cmp::min(len, 4096) as usize];
        match fd_read(&mut fd, &mut bounce) {
            Some(n) => if copy_to_user(buf, &bounce[..n]) { Some(n) } else { None },
            None => None,
        }
    } else {
        let mut done = 0u64;
        let mut ok = true;
        while done < len {
            let chunk = core::cmp::min(4096, len - done);
            let mut bounce = alloc::vec![0u8; chunk as usize];
            if !copy_from_user(buf + done, &mut bounce) { ok = false; break; }
            match fd_write(&mut fd, &bounce) { Some(n) => done += n as u64, None => { ok = false; break; } }
        }
        if ok || done > 0 { Some(done as usize) } else { None }
    };
    let g = irq_save();
    let tasks = unsafe { &mut *core::ptr::addr_of_mut!(TASKS) };
    tasks[me].fds[fdn as usize] = Some(fd);
    irq_restore(g);
    match result { Some(n) => n as u64, None => ERR }
}

fn sys_sbrk(n: u64) -> u64 {
    unsafe {
        let tasks = &mut *core::ptr::addr_of_mut!(TASKS);
        let t = &mut tasks[CURRENT];
        if t.brk == 0 { t.brk = USER_HEAP; }
        let old = t.brk;
        if n == 0 { return old; }
        let new = match old.checked_add(n) { Some(v) if v <= USER_HEAP + USER_HEAP_MAX => v, _ => return u64::MAX };
        let mut page = (old + 0xfff) & !0xfff;
        let end = (new + 0xfff) & !0xfff;
        while page < end {
            let f = match alloc_frame() { Some(f) => f, None => return u64::MAX };
            core::ptr::write_bytes(pptr::<u8>(f), 0, 4096);
            let um = UMap { va: page, frame: f, rw: true, exec: false };
            t.umaps.push(um);
            if !map_page_in(t.cr3, page, f, um.flags()) { return u64::MAX; }
            page += 4096;
        }
        t.brk = new;
        old
    }
}

extern "C" fn fork_child_entry() {
    unsafe {
        irq_save();
        let tasks = &mut *core::ptr::addr_of_mut!(TASKS);
        let me = CURRENT;
        let b = alloc::boxed::Box::from_raw(tasks[me].arg as *mut TrapFrame);
        let local = *b;
        drop(b);
        tasks[me].in_kernel = false;
        fork_return(&local as *const TrapFrame);
    }
}

/// fork(): duplicate the calling user process. Child returns 0, parent returns the child pid.
fn sys_fork(f: &TrapFrame) -> u64 {
    unsafe {
        let me = CURRENT;
        let tasks = &mut *core::ptr::addr_of_mut!(TASKS);
        if tasks[me].cr3 == 0 { return u64::MAX; }
        let root = match new_address_space() { Some(r) => r, None => return u64::MAX };
        // copy every user page into fresh frames
        let mut maps: Vec<UMap> = Vec::new();
        let parent_maps: Vec<UMap> = tasks[me].umaps.clone();
        let mut ok = true;
        for m in parent_maps.iter() {
            let nf = match alloc_frame() { Some(x) => x, None => { ok = false; break; } };
            core::ptr::copy_nonoverlapping(pptr::<u8>(m.frame) as *const u8, pptr::<u8>(nf), 4096);
            let um = UMap { va: m.va, frame: nf, rw: m.rw, exec: m.exec };
            maps.push(um);
            if !map_page_in(root, m.va, nf, um.flags()) { ok = false; break; }
        }
        if !ok {
            for m in maps.drain(..) { free_frame(m.frame); }
            free_address_space(root);
            return u64::MAX;
        }
        let mut cf = *f;
        cf.rax = 0;
        let arg = alloc::boxed::Box::into_raw(alloc::boxed::Box::new(cf)) as u64;
        let name = tasks[me].name;
        let pid = spawn_arg(name, fork_child_entry, arg);
        let tasks = &mut *core::ptr::addr_of_mut!(TASKS);
        let fds: Vec<Option<Fd>> = tasks[me].fds.iter().map(|x| x.clone()).collect();
        let (brk, cwd, cmd, handlers, restorer) = (tasks[me].brk, tasks[me].cwd.clone(), tasks[me].cmdline.clone(), tasks[me].handlers, tasks[me].restorer);
        let pcaps = tasks[me].caps;
        let c = &mut tasks[pid];
        c.cr3 = root;
        c.umaps = maps;
        c.fds = fds;
        c.brk = brk;
        c.cwd = cwd;
        c.cmdline = cmd;
        c.handlers = handlers;
        c.restorer = restorer;
        c.parent = me;
        c.caps = pcaps;
        pid as u64
    }
}

/// exec(path, args): replace the calling process image. Returns only on failure.
fn sys_exec(f: &mut TrapFrame, a1: u64, a2: u64, a3: u64, a4: u64) -> u64 {
    let name = match user_str(a1, a2) { Some(n) => String::from(n), None => return u64::MAX };
    let args = match user_str(a3, a4) { Some(n) => String::from(n), None => return u64::MAX };
    let path = alloc::format!("bin/{}", name);
    let data = match fs_find(&path) { Some(d) => d, None => return u64::MAX };
    unsafe {
        let tasks = &mut *core::ptr::addr_of_mut!(TASKS);
        let me = CURRENT;
        let root = match new_address_space() { Some(r) => r, None => return u64::MAX };
        let mut maps: Vec<UMap> = Vec::new();
        let entry = match load_elf(root, data, &mut maps) {
            Ok(e) if setup_stack(root, &mut maps) => e,
            _ => {
                for m in maps.drain(..) { free_frame(m.frame); }
                free_address_space(root);
                return u64::MAX;
            }
        };
        let old_root = tasks[me].cr3;
        let old_maps = core::mem::take(&mut tasks[me].umaps);
        tasks[me].cr3 = root;
        tasks[me].umaps = maps;
        tasks[me].brk = 0;
        tasks[me].handlers = [0; 32];
        tasks[me].restorer = 0;
        tasks[me].cmdline = args;
        tasks[me].name = intern(&name);   // audit logs and ps show the program now running
        tasks[me].denied_logged = 0;
        write_cr3(root);
        for m in old_maps { free_frame(m.frame); }
        free_address_space(old_root);
        *f = TrapFrame::default();
        f.rip = entry;
        f.rsp = STACK_TOP - 8;
        f.rflags = 0x202;
        f.cs = 0x23;
        f.ss = 0x1b;
        0
    }
}

fn sock_id(fd: u64) -> Option<usize> {
    let t = unsafe { &(&*core::ptr::addr_of!(TASKS))[CURRENT] };
    match t.fds.get(fd as usize) { Some(Some(Fd::Udp(id))) => Some(*id), _ => None }
}

fn install_fd(fd: Fd) -> u64 {
    let t = unsafe { &mut (&mut *core::ptr::addr_of_mut!(TASKS))[CURRENT] };
    match t.fds.iter().position(|x| x.is_none()) {
        Some(i) => { t.fds[i] = Some(fd); i as u64 }
        None => { t.fds.push(Some(fd)); (t.fds.len() - 1) as u64 }
    }
}

fn sock_tcp_id(fd: u64) -> Option<usize> {
    let t = unsafe { &(&*core::ptr::addr_of!(TASKS))[CURRENT] };
    match t.fds.get(fd as usize) { Some(Some(Fd::Tcp(id))) => Some(*id), _ => None }
}

pub fn cur_caps() -> u32 { unsafe { (&*core::ptr::addr_of!(TASKS))[CURRENT].caps } }
