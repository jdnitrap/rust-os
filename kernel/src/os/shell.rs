#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

pub fn shell() -> ! {
    let mut buf = [0u8; 64];
    let mut len = 0usize;
    com1_write_string("> ");
    loop {
        match console_getc() {
            None => unsafe { core::arch::asm!("hlt", options(nostack)) }, // no nomem: IRQs mutate statics
            Some(b'\r') | Some(b'\n') => {
                com1_write_string("\n");
                run_command(&buf[..len]);
                len = 0;
                com1_write_string("> ");
            }
            Some(0x7f) | Some(8) => {
                if len > 0 {
                    len -= 1;
                    com1_write_string("\x08 \x08");
                }
            }
            Some(c) if c >= 0x20 && c < 0x7f && len < buf.len() => {
                buf[len] = c;
                len += 1;
                com1_write_byte(c);
            }
            Some(_) => {}
        }
    }
}

pub fn run_command(line: &[u8]) {
    let (cmd, arg): (&[u8], &[u8]) = match line.iter().position(|&c| c == b' ') {
        Some(i) => (&line[..i], &line[i + 1..]),
        None => (line, &[]),
    };
    let arg_s = core::str::from_utf8(arg).unwrap_or("").trim();
    match cmd {
        b"" => {}
        b"help" => com1_write_string("commands: help ticks uptime mem frame vec int3 div0 df spawn ps yield sleep ls mkdir cat rm run fg poweroff reboot smpstress mounts mount umount vmap idprobe status dmesg lspci caps ifconfig ping date random sync blkinfo blktest panic doublefree doubleframe ud2 stackov autosync events syncfail heaptest frametest wxtext wxrodata wxheap wxstack crash nullderef unmap halt"),
        b"mem" => {
            unsafe {
                for i in 0..NREGIONS {
                    com1_write_string("region ");
                    com1_write_hex(REGIONS[i].0);
                    com1_write_string("-");
                    com1_write_hex(REGIONS[i].1);
                    com1_write_string("\n");
                }
                com1_write_string("frames allocated=");
                com1_write_dec(FRAMES_ALLOCATED);
                com1_write_string(" frames left=");
                com1_write_dec(frames_free());
                com1_write_string("\nheap used B=");
                com1_write_dec(HEAP_USED as u64);
                com1_write_string(" free B=");
                com1_write_dec(heap_free_bytes() as u64);
                com1_write_string("\n");
            }
        }
        b"frame" => {
            if let Some(f) = alloc_frame() {
                com1_write_string("frame ");
                com1_write_hex(f);
                com1_write_string("\n");
                free_frame(f);
                let g = alloc_frame().unwrap();
                com1_write_string("reuse ");
                com1_write_hex(g);
                com1_write_string("\n");
                free_frame(g);
            } else {
                com1_write_string("out of frames\n");
            }
        }
        b"vec" => {
            let mut v: alloc::vec::Vec<u64> = alloc::vec::Vec::new();
            for i in 0..1000 { v.push(i * i); }
            let sum: u64 = v.iter().sum();
            let b = alloc::boxed::Box::new(42u64);
            com1_write_string("vec len=");
            com1_write_dec(v.len() as u64);
            com1_write_string(" sum=");
            com1_write_dec(sum);
            com1_write_string(" box=");
            com1_write_dec(*b);
            com1_write_string("\n");
        }
        b"ticks" | b"uptime" => {
            com1_write_string("ticks=");
            com1_write_hex(ticks());
            com1_write_string(" (");
            com1_write_hex(ticks() / 100);
            com1_write_string(" s)\n");
        }
        b"spawn" => {
            spawn("A", worker_a);
            spawn("B", worker_b);
            spawn("C", worker_c);
            com1_write_string("spawned A B C\n");
        }
        b"yield" => yield_now(),
        b"vmap" => {
            let local = 0u8;
            let heap = alloc::boxed::Box::new(0u64);
            kprintln!("kernel code   {:#018x}  (higher half, linked at 0xffffffff80000000 + physical)", vmap as usize);
            kprintln!("kernel stack  {:#018x}  (higher half)", &local as *const u8 as usize);
            kprintln!("kernel heap   {:#018x}  (direct map, 0xffff800000000000 + physical)", &*heap as *const u64 as usize);
            kprintln!("page tables   CR3={:#x}", current_root());
        }
        b"idprobe" => spawn("idprobe", idprobe_thread),
        b"smpstress" => {
            let (got, want, racy) = smp_stress();
            kprintln!("[SMP] stress on {} CPUs: locked counter {} (expected {}) {}; unlocked counter {} (lost {} updates)", cpus_online(), got, want, if got == want { "OK" } else { "MISMATCH" }, racy, want.saturating_sub(racy));
        }
        b"mounts" => kprint!("{}", mounts_string()),
        b"mount" => {
            let dev = arg.first().map_or(0, |c| (c.wrapping_sub(b'0')) as usize);
            let rw = arg.ends_with(b"rw");
            if dev == 0 || !blk_present_dev(dev) { kprintln!("usage: mount <disk 1..> [rw]   (no such data disk)"); }
            else { match fat_mount(dev, rw) { Ok(k) => kprintln!("mounted {} (disk {}) at /{} {}", k, dev, MOUNT_POINT, if rw { "read-write" } else { "read-only" }), Err(e) => kprintln!("mount: {}", e) } }
        }
        b"umount" => { if fatfiles_open() == 0 && fat_mounted() { fat_umount(); kprintln!("unmounted /{}", MOUNT_POINT); } else { kprintln!("umount: not mounted, or files are open for writing"); } }
        b"events" => events_dump(arg_s.trim().parse().unwrap_or(32)),
        b"autosync" => { AUTOSYNC_ON.store(arg_s.trim() != "off", core::sync::atomic::Ordering::Relaxed); kprintln!("autosync {}", if arg_s.trim() == "off" { "off" } else { "on" }); }
        b"syncfail" => {
            // test hook: write N payload sectors of a new snapshot, then cut "power" (no commit record, no flush)
            // `syncfail N`: write at most N payload sectors, cut power BEFORE the commit record.  `syncfail commit`: finish the sync, then cut power.
            let r = if arg_s.trim() == "commit" { disk_sync_ex(None) } else { disk_sync_ex(Some(arg_s.trim().parse().unwrap_or(1))) };
            match r { Ok(_) => kprintln!("syncfail: completed (nothing to interrupt)"), Err(e) => kprintln!("syncfail: {}", e) }
            kprintln!("[POWER] hard reset now");
            unsafe { outb(0x64, 0xFE); }
        }
        b"wxtext" => spawn("wxtext", wx_text_thread),
        b"wxrodata" => spawn("wxrodata", wx_rodata_thread),
        b"wxheap" => spawn("wxheap", wx_heap_thread),
        b"wxstack" => spawn("wxstack", wx_stack_thread),
        b"poweroff" | b"shutdown" => poweroff(),
        b"reboot" => reboot(),
        b"status" => kprint!("{}", status_string()),
        b"dmesg" => { let l = KLOG.snapshot(); let g = irq_save(); for &c in &l { com1_write_byte(c); } irq_restore(g); }
        b"caps" => kprintln!("profile: {}  default caps: {}", if is_strict() { "strict" } else { "compat" }, caps_string(default_caps())),
        b"ifconfig" => kprintln!("{}", netinfo_string()),
        b"ping" => {
            let mut ip = [0u8; 4];
            for (i, part) in arg_s.split('.').take(4).enumerate() { ip[i] = part.trim().parse().unwrap_or(0); }
            match ping(ip, 200) {
                Some(t) => kprintln!("reply from {}: time={} ms", arg_s, t * 10),
                None => kprintln!("ping {}: no reply", arg_s),
            }
        }
        b"lspci" => pci_dump(),
        b"date" => {
            let t = unix_time();
            let (y, mo, d, h, mi, se) = civil_from_unix(t);
            kprintln!("{} {:04}-{:02}-{:02} {:02}:{:02}:{:02} UTC", t, y, mo, d, h, mi, se);
        }
        b"random" => { kprintln!("{:016x}{:016x}", random_u64(), random_u64()); }
        b"doublefree" => unsafe {
            let l = core::alloc::Layout::new::<[u8; 64]>();
            let p = core::hint::black_box(alloc::alloc::alloc(l));
            core::ptr::write_volatile(p, 1);
            alloc::alloc::dealloc(p, l);
            kprintln!("freed once, freeing again...");
            alloc::alloc::dealloc(p, l);
        },
        b"doubleframe" => {
            let f = alloc_frame().unwrap();
            free_frame(f);
            kprintln!("freed once, freeing again...");
            free_frame(f);
        }
        b"sync" => match disk_sync() {
            Ok(n) => kprintln!("synced {} file(s) to disk", n),
            Err(e) => kprintln!("sync failed: {}", e),
        },
        b"blkinfo" => {
            if blk_present() { kprintln!("virtio-blk: {} sectors", blk_sectors()); } else { kprintln!("no block device"); }
        }
        b"blktest" => blktest(),
        b"panic" => panic!("test panic {}", 42),
        b"ud2" => unsafe { core::arch::asm!("ud2") },
        b"stackov" => spawn("overflow", overflow_thread),
        b"heaptest" => heaptest(),
        b"frametest" => frametest(),
        b"ls" => {
            let p = normalize("", arg_s);
            if !is_dir(&p) { kprintln!("ls: not a directory"); }
            for (n, d, sz) in list_dir(&p) {
                if d { kprintln!("{}/", n); } else { kprintln!("{}  {} bytes", n, sz); }
            }
        }
        b"mkdir" => { if !vfs_mkdir(&normalize("", arg_s)) { kprintln!("mkdir: failed"); } }
        b"cat" => match vfs_read_all(&normalize("", arg_s)) {
            Some(d) => { for &c in &d { com1_write_byte(c); } }
            None => com1_write_string("cat: no such file\n"),
        },
        b"rm" => {
            if !vfs_unlink(&normalize("", arg_s)) { com1_write_string("rm: no such tmpfs file\n"); }
        }
        b"fg" => {
            let (caps, arg_s) = split_caps(arg_s);
            let (prog, rest) = match arg_s.find(' ') { Some(i) => (&arg_s[..i], arg_s[i + 1..].trim()), None => (arg_s, "") };
            let path = alloc::format!("bin/{}", prog);
            match fs_find(&path) {
                Some(d) => {
                    let name: &'static str = intern(prog);
                    let pid = exec_with(name, d, rest, default_fds(), alloc::string::String::new(), caps);
                    wait_pid(pid);
                }
                None => com1_write_string("fg: no such program (try: ls)\n"),
            }
        }
        b"run" => {
            let (caps, arg_s) = split_caps(arg_s);
            let (prog, rest) = match arg_s.find(' ') { Some(i) => (&arg_s[..i], arg_s[i + 1..].trim()), None => (arg_s, "") };
            let path = alloc::format!("bin/{}", prog);
            match fs_find(&path) {
                Some(d) => {
                    let name: &'static str = intern(prog);
                    exec_with(name, d, rest, default_fds(), alloc::string::String::new(), caps);
                }
                None => com1_write_string("run: no such program (try: ls)
"),
            }
        }
        b"crash" => spawn("crash", crash_thread),
        b"nullderef" => unsafe {
            com1_write_string("reading address 0 in shell...\n");
            let v = core::ptr::read_volatile(0 as *const u8);
            com1_write_hex(v as u64);
        },
        b"unmap" => {
            let f = alloc_frame().unwrap();
            com1_write_string("unmapping frame ");
            com1_write_hex(f);
            com1_write_string(" present before=");
            com1_write_dec(is_present(p2v(f)) as u64);
            set_present(p2v(f), false);
            com1_write_string(" after=");
            com1_write_dec(is_present(p2v(f)) as u64);
            com1_write_string("\n");
            set_present(p2v(f), true);
            free_frame(f);
        },
        b"sleep" => {
            com1_write_string("sleeping 1s...\n");
            let t0 = ticks();
            sleep_ticks(100);
            com1_write_string("woke after ticks=");
            com1_write_dec(ticks() - t0);
            com1_write_string("\n");
        }
        b"tasks" | b"ps" => unsafe {
            let f = irq_save();
            let tasks = tasks();
            for (i, t) in tasks.iter().enumerate() {
                com1_write_dec(i as u64);
                com1_write_string(" ");
                com1_write_string(t.name);
                com1_write_string(match t.state { T_READY => " ready", T_DEAD => " dead", T_SLEEP => " sleeping", _ => " reaped" });
                if i == current() { com1_write_string(" (current)"); }
                com1_write_string("\n");
            }
            irq_restore(f);
        },
        b"df" => unsafe {
            core::arch::asm!("mov rsp, 0", "int3", options(noreturn))
        },
        b"int3" => unsafe { core::arch::asm!("int3") },
        b"div0" => unsafe {
            core::arch::asm!("xor ecx, ecx", "div ecx", out("eax") _, out("edx") _, out("ecx") _)
        },
        b"halt" => {
            com1_write_string("halting\n");
            loop {
                unsafe { core::arch::asm!("cli; hlt", options(nomem, nostack)) }
            }
        }
        _ => com1_write_string("unknown command (try: help)\n"),
    }
}



fn heaptest() {
    use alloc::vec::Vec;
    let before = heap_free_bytes();
    let mut seed = 12345u64;
    let mut v: Vec<Vec<u8>> = Vec::new();
    let mut ok = true;
    for i in 0..3000u64 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let r = (seed >> 33) as usize;
        if r % 3 != 0 || v.is_empty() {
            let len = 1 + r % 2000;
            v.push(alloc::vec![(i % 251) as u8; len]);
        } else {
            let b = v.swap_remove(r % v.len());
            let t = b[0];
            if b.iter().any(|&x| x != t) { ok = false; }
        }
    }
    for b in v.iter() {
        let t = b[0];
        if b.iter().any(|&x| x != t) { ok = false; }
    }
    let live = v.len();
    drop(v);
    let restored = heap_free_bytes() == before;
    kprintln!("heaptest: live_blocks={} integrity={} free_restored={}", live, ok as u8, restored as u8);
}

fn frametest() {
    use alloc::vec::Vec;
    let before = unsafe { FRAMES_ALLOCATED };
    let mut fr: Vec<u64> = Vec::new();
    for _ in 0..500 { match alloc_frame() { Some(f) => fr.push(f), None => break } }
    let n = fr.len();
    let mut ok = n == 500;
    for (i, &f) in fr.iter().enumerate() {
        if f % 4096 != 0 { ok = false; }
        unsafe { *pptr::<u64>(f) = 0xABCD_0000 + i as u64; }
    }
    for (i, &f) in fr.iter().enumerate() {
        if unsafe { *pptr::<u64>(f) } != 0xABCD_0000 + i as u64 { ok = false; }
    }
    let mut sorted = fr.clone();
    sorted.sort();
    sorted.dedup();
    let distinct = sorted.len() == n;
    for &f in fr.iter() { free_frame(f); }
    let counts = unsafe { FRAMES_ALLOCATED } == before;
    let g = alloc_frame().unwrap();
    let reuse = fr.contains(&g);
    free_frame(g);
    let (lo, hi) = (sorted.first().copied().unwrap_or(0), sorted.last().copied().unwrap_or(0));
    kprintln!("frametest: n={} aligned_and_intact={} distinct={} counts_restored={} reuse={} lowest={:#x} highest={:#x}", n, ok as u8, distinct as u8, counts as u8, reuse as u8, lo, hi);
}

fn blktest() {
    if !blk_present() { kprintln!("blktest: no block device"); return; }
    let last = blk_sectors() - 1;
    let mut ok = true;
    for &sec in &[1000u64, 1001, last] {
        if sec >= blk_sectors() { continue; }
        let mut w = [0u8; 512];
        for (i, b) in w.iter_mut().enumerate() { *b = ((i as u64 * 31 + sec) % 253) as u8; }
        let mut r = [0u8; 512];
        if !blk_write(sec, &w) || !blk_read(sec, &mut r) || r != w { ok = false; }
    }
    let mut r = [0u8; 512];
    let oob = blk_read(blk_sectors(), &mut r);
    kprintln!("blktest: rw_ok={} out_of_range_rejected={}", ok as u8, (!oob) as u8);
}

/// Optional leading "-c net,fs,..." on `fg`/`run`: returns (caps, rest of the command).
fn split_caps(arg: &str) -> (u32, &str) {
    if let Some(r) = arg.strip_prefix("-c ") {
        let r = r.trim_start();
        let (list, rest) = match r.find(' ') { Some(i) => (&r[..i], r[i + 1..].trim_start()), None => (r, "") };
        if let Some(m) = parse_caps(list) { return (m, rest); }
        kprintln!("unknown capability list '{}' (use net,fs,spawn,signal,sync,all,none)", list);
        return (0, rest);
    }
    (default_caps(), arg)
}

// ---- kernel W^X proofs: each thread tries something the page tables forbid and must be killed by a page fault ----
pub extern "C" fn wx_text_thread() {
    kprintln!("[wx] writing to kernel text...");
    unsafe { core::ptr::write_volatile(wx_text_thread as usize as *mut u8, 0x90) };
    kprintln!("[wx] HOLE: kernel text is writable");
}
pub extern "C" fn wx_rodata_thread() {
    kprintln!("[wx] writing to kernel rodata...");
    unsafe { core::ptr::write_volatile(core::ptr::addr_of!(isr_table) as *mut u64, 0) };
    kprintln!("[wx] HOLE: kernel rodata is writable");
}
pub extern "C" fn wx_heap_thread() {
    kprintln!("[wx] executing from the kernel heap...");
    let v = alloc::vec![0xC3u8; 16]; // ret
    let f: extern "C" fn() = unsafe { core::mem::transmute(v.as_ptr()) };
    f();
    kprintln!("[wx] HOLE: the heap is executable");
}
pub extern "C" fn wx_stack_thread() {
    kprintln!("[wx] executing from a kernel stack...");
    let mut b = [0xC3u8; 16];
    let f: extern "C" fn() = unsafe { core::mem::transmute(core::hint::black_box(b.as_mut_ptr())) };
    f();
    kprintln!("[wx] HOLE: kernel stacks are executable");
}

fn vmap() {}

/// The boot identity map is gone: a kernel access through a low physical address must fault.
pub extern "C" fn idprobe_thread() {
    kprintln!("[idprobe] reading the kernel image through its old identity address 0x100000...");
    let v = unsafe { core::ptr::read_volatile(0x10_0000 as *const u8) };
    kprintln!("[idprobe] HOLE: the low identity map still exists (read {:#x})", v);
}
