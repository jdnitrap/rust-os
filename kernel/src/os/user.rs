#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;
use alloc::string::String;
use alloc::vec::Vec;

// Ring-3 processes: ELF64 loader, private address spaces, int 0x80 syscalls.

core::arch::global_asm!(r#"
.section .text
.code64
.global syscall_entry
syscall_entry:                   # int 0x80: rax=nr rdi=a1 rsi=a2 rdx=a3 r8=a4 ; result in rax
    push rcx
    push rdx
    push rsi
    push rdi
    push r8
    push r9
    push r10
    push r11
    mov rcx, rdx
    mov rdx, rsi
    mov rsi, rdi
    mov rdi, rax
    sub rsp, 8
    call syscall_dispatch
    add rsp, 8
    pop r11
    pop r10
    pop r9
    pop r8
    pop rdi
    pop rsi
    pop rdx
    pop rcx
    iretq
"#);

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
}

/// Run an ELF image from memory as a new process.
pub fn exec(name: &'static str, data: &'static [u8], cmdline: &str) -> usize {
    exec_with(name, data, cmdline, default_fds())
}

pub fn exec_with(name: &'static str, data: &'static [u8], cmdline: &str, fds: Vec<Option<Fd>>) -> usize {
    let args = alloc::boxed::Box::new(ExecArgs { data, cmdline: String::from(cmdline), fds });
    spawn_arg(name, user_entry, alloc::boxed::Box::into_raw(args) as u64)
}

fn rd16(d: &[u8], o: usize) -> u64 { u16::from_le_bytes([d[o], d[o + 1]]) as u64 }
fn rd32(d: &[u8], o: usize) -> u64 { u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]]) as u64 }
fn rd64(d: &[u8], o: usize) -> u64 {
    let mut b = [0u8; 8];
    b.copy_from_slice(&d[o..o + 8]);
    u64::from_le_bytes(b)
}

fn map_user_page(root: u64, frames: &mut Vec<u64>, vpage: u64, writable: bool) -> Option<u64> {
    // reuse a page already mapped by an earlier segment
    if let Some(&(_, f)) = unsafe { LOAD_PAGES.iter().find(|&&(v, _)| v == vpage) } {
        if writable { map_page_in(root, vpage, f, F_USER_RW); }
        return Some(f);
    }
    let f = alloc_frame()?;
    unsafe { core::ptr::write_bytes(f as *mut u8, 0, 4096) };
    frames.push(f);
    if !map_page_in(root, vpage, f, if writable { F_USER_RW } else { F_USER_RO }) { return None; }
    unsafe { LOAD_PAGES.push((vpage, f)) };
    Some(f)
}

static mut LOAD_PAGES: Vec<(u64, u64)> = Vec::new(); // only touched with IRQs off during load

fn load_elf(root: u64, d: &[u8], frames: &mut Vec<u64>) -> Result<u64, &'static str> {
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
        let mut page = vaddr & !0xfff;
        while page < vaddr + memsz {
            let f = map_user_page(root, frames, page, writable).ok_or("out of memory")?;
            // copy the file bytes that fall on this page
            let lo = core::cmp::max(page, vaddr);
            let hi = core::cmp::min(page + 4096, vaddr + filesz as u64);
            if hi > lo {
                unsafe {
                    core::ptr::copy_nonoverlapping(
                        d.as_ptr().add(off + (lo - vaddr) as usize),
                        (f + (lo - page)) as *mut u8,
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

extern "C" fn user_entry() {
    unsafe {
        irq_save(); // interrupts stay off until iretq loads IF=1
        let tasks = &mut *core::ptr::addr_of_mut!(TASKS);
        let me = CURRENT;
        let args = alloc::boxed::Box::from_raw(tasks[me].arg as *mut ExecArgs);
        let root = match new_address_space() { Some(r) => r, None => { com1_write_string("exec: out of memory\n"); task_exit(); return; } };
        tasks[me].cr3 = root;
        write_cr3(root);
        let mut frames: Vec<u64> = Vec::new();
        let entry = match load_elf(root, args.data, &mut frames) {
            Ok(e) => e,
            Err(msg) => {
                com1_write_string("exec: ");
                com1_write_string(msg);
                com1_write_string("\n");
                tasks[me].uframes = frames;
                task_exit();
                return;
            }
        };
        for i in 1..=STACK_PAGES {
            let f = alloc_frame().expect("stack frame");
            core::ptr::write_bytes(f as *mut u8, 0, 4096);
            frames.push(f);
            map_page_in(root, STACK_TOP - i * 4096, f, F_USER_RW);
        }
        tasks[me].uframes = frames;
        tasks[me].cmdline = args.cmdline.clone();
        let mut args = args;
        tasks[me].fds = core::mem::take(&mut args.fds);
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
        for f in t.uframes.drain(..) { free_frame(f); }
        free_address_space(t.cr3);
        t.cr3 = 0;
    }
}

fn user_range_ok(ptr: u64, len: u64) -> bool {
    if len == 0 { return true; }
    let end = match ptr.checked_add(len) { Some(e) => e, None => return false };
    let mut page = ptr & !0xfff;
    while page < end {
        if !is_user(page) { return false; }
        page += 4096;
    }
    true
}

fn user_str(ptr: u64, len: u64) -> Option<&'static str> {
    if len > 128 || !user_range_ok(ptr, len) { return None; }
    let b = unsafe { core::slice::from_raw_parts(ptr as *const u8, len as usize) };
    core::str::from_utf8(b).ok()
}

#[no_mangle]
pub extern "C" fn syscall_dispatch(nr: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u64 {
    unsafe { (&mut *core::ptr::addr_of_mut!(TASKS))[CURRENT].in_kernel = true; }
    let r = syscall_inner(nr, a1, a2, a3, a4, a5);
    unsafe {
        if (&*core::ptr::addr_of!(TASKS))[CURRENT].killed {
            task_exit(); // never returns
        }
        (&mut *core::ptr::addr_of_mut!(TASKS))[CURRENT].in_kernel = false;
    }
    r
}

fn syscall_inner(nr: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u64 {
    match nr {
        1 => {
            if a2 > 1024 || !user_range_ok(a1, a2) {
                com1_write_string("[syscall] write: bad pointer rejected\n");
                return u64::MAX;
            }
            let f = irq_save();
            for i in 0..a2 {
                com1_write_byte(unsafe { *((a1 + i) as *const u8) });
            }
            irq_restore(f);
            a2
        }
        2 => {
            task_exit();
            0
        }
        3 => { sleep_ticks(a1); 0 }
        4 => ticks(),
        5 => { yield_now(); 0 }
        6 => {
            // readfile(name_ptr, name_len, buf_ptr, buf_len) -> file size
            let name = match user_str(a1, a2) { Some(n) => n, None => return u64::MAX };
            if a4 > 1 << 20 || !user_range_ok(a3, a4) { return u64::MAX; }
            match vfs_read_all(name) {
                Some(d) => {
                    let n = core::cmp::min(d.len() as u64, a4) as usize;
                    unsafe { core::ptr::copy_nonoverlapping(d.as_ptr(), a3 as *mut u8, n); }
                    d.len() as u64
                }
                None => u64::MAX,
            }
        }
        7 => {
            // getarg(buf, cap) -> length of command-line argument
            if !user_range_ok(a1, a2) { return u64::MAX; }
            let tasks = unsafe { &*core::ptr::addr_of!(TASKS) };
            let c = tasks[unsafe { CURRENT }].cmdline.as_bytes();
            let n = core::cmp::min(c.len() as u64, a2) as usize;
            unsafe { core::ptr::copy_nonoverlapping(c.as_ptr(), a1 as *mut u8, n); }
            n as u64
        }
        8 => unsafe { CURRENT as u64 },
        9 => sys_sbrk(a1),
        10 => {
            // spawn(name_ptr, name_len, arg_ptr, arg_len) -> pid
            let name = match user_str(a1, a2) { Some(n) => n, None => return u64::MAX };
            let arg = match user_str(a3, a4) { Some(n) => n, None => return u64::MAX };
            let path = alloc::format!("bin/{}", name);
            match fs_find(&path) {
                Some(d) => {
                    let n: &'static str = alloc::boxed::Box::leak(String::from(name).into_boxed_str());
                    exec(n, d, arg) as u64
                }
                None => u64::MAX,
            }
        }
        11 => if wait_pid(a1 as usize) { 0 } else { u64::MAX },
        15 => {
            // kill(pid)
            let me = unsafe { CURRENT };
            if a1 as usize == me || a1 == 0 { return u64::MAX; }
            let f = irq_save();
            let r = kill_task(a1 as usize);
            irq_restore(f);
            if r { 0 } else { u64::MAX }
        }
        16 => {
            // taskinfo(index, buf, cap) -> length of "pid name state" line; MAX past the end
            if a3 > 128 || !user_range_ok(a2, a3) { return u64::MAX; }
            let f = irq_save();
            let tasks = unsafe { &*core::ptr::addr_of!(TASKS) };
            let r = match tasks.get(a1 as usize) {
                Some(t) => {
                    let st = match t.state { T_READY => "run", T_SLEEP => "sleep", _ => "dead" };
                    let line = alloc::format!("{} {} {}", a1, t.name, st);
                    let k = core::cmp::min(line.len() as u64, a3) as usize;
                    unsafe { core::ptr::copy_nonoverlapping(line.as_ptr(), a2 as *mut u8, k); }
                    k as u64
                }
                None => u64::MAX,
            };
            irq_restore(f);
            r
        }
        12 => loop {
            if let Some(c) = console_getc() { return c as u64; }
            if cur_killed() { return u64::MAX; }
            sleep_ticks(1);
        },
        14 => {
            // spawn2(name_ptr, name_len, arg_ptr, arg_len, stdio) ; stdio = stdin_fd | stdout_fd << 16 (0xffff = inherit)
            let name = match user_str(a1, a2) { Some(n) => n, None => return u64::MAX };
            let arg = match user_str(a3, a4) { Some(n) => n, None => return u64::MAX };
            let path = alloc::format!("bin/{}", name);
            let d = match fs_find(&path) { Some(d) => d, None => return u64::MAX };
            let mut fds: Vec<Option<Fd>> = Vec::new();
            let inh = |want: u64, def: usize| -> Option<Fd> {
                let idx = if want == 0xffff { def } else { want as usize };
                let tasks = unsafe { &*core::ptr::addr_of!(TASKS) };
                tasks[unsafe { CURRENT }].fds.get(idx).and_then(|x| x.clone())
            };
            fds.push(inh(a5 & 0xffff, 0));
            fds.push(inh((a5 >> 16) & 0xffff, 1));
            fds.push(Some(Fd::Console));
            let n: &'static str = alloc::boxed::Box::leak(String::from(name).into_boxed_str());
            exec_with(n, d, arg, fds) as u64
        }
        20 => {
            // open(path_ptr, path_len, flags) -> fd
            let name = match user_str(a1, a2) { Some(n) => n, None => return u64::MAX };
            let fd = match vfs_open(name, a3) { Some(f) => f, None => return u64::MAX };
            let tasks = unsafe { &mut *core::ptr::addr_of_mut!(TASKS) };
            let t = &mut tasks[unsafe { CURRENT }];
            match t.fds.iter().position(|x| x.is_none()) {
                Some(i) => { t.fds[i] = Some(fd); i as u64 }
                None => { t.fds.push(Some(fd)); (t.fds.len() - 1) as u64 }
            }
        }
        21 => {
            let tasks = unsafe { &mut *core::ptr::addr_of_mut!(TASKS) };
            let t = &mut tasks[unsafe { CURRENT }];
            match t.fds.get_mut(a1 as usize) {
                Some(slot) if slot.is_some() => { let old = slot.take(); drop(old); 0 }
                _ => u64::MAX,
            }
        }
        22 | 23 => {
            // read/write(fd, buf_ptr, len). The Fd is moved out while blocking so the task table isn't borrowed.
            if a3 > 1 << 20 || !user_range_ok(a2, a3) { return u64::MAX; }
            let me = unsafe { CURRENT };
            let mut fd = {
                let f = irq_save();
                let tasks = unsafe { &mut *core::ptr::addr_of_mut!(TASKS) };
                let r = tasks[me].fds.get_mut(a1 as usize).and_then(|s| s.take());
                irq_restore(f);
                match r { Some(fd) => fd, None => return u64::MAX }
            };
            let r = if nr == 22 {
                let buf = unsafe { core::slice::from_raw_parts_mut(a2 as *mut u8, a3 as usize) };
                fd_read(&mut fd, buf)
            } else {
                let buf = unsafe { core::slice::from_raw_parts(a2 as *const u8, a3 as usize) };
                fd_write(&mut fd, buf)
            };
            let f = irq_save();
            let tasks = unsafe { &mut *core::ptr::addr_of_mut!(TASKS) };
            tasks[me].fds[a1 as usize] = Some(fd);
            irq_restore(f);
            match r { Some(n) => n as u64, None => u64::MAX }
        }
        24 => {
            // pipe(fds_ptr: [u32; 2]) -> 0
            if !user_range_ok(a1, 8) { return u64::MAX; }
            let id = pipe_new();
            let tasks = unsafe { &mut *core::ptr::addr_of_mut!(TASKS) };
            let t = &mut tasks[unsafe { CURRENT }];
            let mut put = |fd: Fd| -> u32 {
                match t.fds.iter().position(|x| x.is_none()) {
                    Some(i) => { t.fds[i] = Some(fd); i as u32 }
                    None => { t.fds.push(Some(fd)); (t.fds.len() - 1) as u32 }
                }
            };
            let r = put(Fd::PipeR(id));
            let w = put(Fd::PipeW(id));
            unsafe { *(a1 as *mut u32) = r; *((a1 + 4) as *mut u32) = w; }
            0
        }
        17 => match disk_sync() { Ok(n) => n as u64, Err(_) => u64::MAX },
        26 => {
            let name = match user_str(a1, a2) { Some(n) => n, None => return u64::MAX };
            if vfs_unlink(name) { 0 } else { u64::MAX }
        }
        13 => {
            // readdir(index, buf, cap) -> name length, or MAX past the end
            if a3 > 256 || !user_range_ok(a2, a3) { return u64::MAX; }
            let list = vfs_list();
            let mut res = u64::MAX;
            if let Some((n, _)) = list.get(a1 as usize) {
                let k = core::cmp::min(n.len() as u64, a3) as usize;
                unsafe { core::ptr::copy_nonoverlapping(n.as_ptr(), a2 as *mut u8, k); }
                res = k as u64;
            }
            res
        }
        _ => u64::MAX,
    }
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
            core::ptr::write_bytes(f as *mut u8, 0, 4096);
            t.uframes.push(f);
            if !map_page_in(t.cr3, page, f, F_USER_RW) { return u64::MAX; }
            page += 4096;
        }
        t.brk = new;
        old
    }
}
