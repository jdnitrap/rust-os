#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

// ---------------- scheduler: kernel threads, round-robin, timer preemption ----------------
core::arch::global_asm!(r#"
.section .text
.code64
.global switch_to
switch_to:                       # rdi = &mut old_rsp, rsi = new_rsp
    push rbx
    push rbp
    push r12
    push r13
    push r14
    push r15
    mov [rdi], rsp
    mov rsp, rsi
    pop r15
    pop r14
    pop r13
    pop r12
    pop rbp
    pop rbx
    ret

.global task_trampoline
task_trampoline:                 # r12 = entry fn
    sti
    call r12
    call task_exit
3:  hlt
    jmp 3b
"#);

extern "C" {
    pub fn switch_to(old: *mut u64, new: u64);
    pub fn task_trampoline();
}

pub const T_READY: u8 = 0;
pub const T_DEAD: u8 = 1;
pub const T_REAPED: u8 = 2;
pub const T_SLEEP: u8 = 3;

pub struct Task {
    pub rsp: u64,
    pub state: u8,
    pub name: &'static str,
    pub stack: alloc::vec::Vec<u8>,
    pub wake: u64,
    pub ktop: u64,
    pub arg: u64,
    pub cr3: u64,
    pub brk: u64,
    pub caps: u32,
    pub denied_logged: u32,
    pub death_tick: u64,
    pub collected: bool, // a parent has wait()ed for the exit status
    pub cwd: alloc::string::String,
    pub guard: u64,
    pub in_kernel: bool,
    pub killed: bool,
    pub fds: alloc::vec::Vec<Option<Fd>>,
    pub exit_code: u64,
    pub parent: usize,
    pub pending: u32,
    pub handlers: [u64; 32],
    pub restorer: u64,
    pub cmdline: alloc::string::String,
}

pub static mut TASKS: alloc::vec::Vec<Task> = alloc::vec::Vec::new();

/// Per-CPU current task index. Each CPU has its own CURRENT.
static CURRENT_PER_CPU: [core::sync::atomic::AtomicUsize; super::smp::MAX_CPUS] = [const { core::sync::atomic::AtomicUsize::new(0) }; super::smp::MAX_CPUS];

/// Lock for scheduler critical section (protects TASKS mutations when multiple CPUs schedule).
static SCHED_LOCK: SpinLock<()> = SpinLock::new(());

/// The task table: THE place `TASKS` is dereferenced. Single CPU: callers hold IRQs off or are the scheduler itself (SMP plan: this
/// becomes a lock guard — docs/SMP-INVENTORY.md).
pub fn tasks() -> &'static mut alloc::vec::Vec<Task> { unsafe { &mut *core::ptr::addr_of_mut!(TASKS) } }
/// Index of the running task on this CPU.
pub fn current() -> usize { CURRENT_PER_CPU[super::smp::cpu_id()].load(core::sync::atomic::Ordering::Relaxed) }
/// Set the current task index on this CPU.
fn set_current(task_id: usize) { CURRENT_PER_CPU[super::smp::cpu_id()].store(task_id, core::sync::atomic::Ordering::Relaxed); }
/// The running task on this CPU.
pub fn cur_task() -> &'static mut Task { let c = current(); &mut tasks()[c] }
pub const SIGINT: u32 = 2;
pub const SIGKILL: u32 = 9;
pub const SIGUSR1: u32 = 10;
pub const SIGTERM: u32 = 15;
pub const SIGCHLD: u32 = 17;
const STACK_SIZE: usize = 16 * 1024;
const GUARD: usize = 4096;

pub fn sched_init() {
    unsafe {
        KERNEL_CR3.store(current_root(), core::sync::atomic::Ordering::Relaxed);
        let f = irq_save();
        (*core::ptr::addr_of_mut!(TASKS)).push(Task { rsp: 0, state: T_READY, name: "shell", stack: alloc::vec::Vec::new(), wake: 0, ktop: 0, arg: 0, cr3: 0, brk: 0, caps: 0xffff_ffff, denied_logged: 0, death_tick: 0, collected: false, cwd: alloc::string::String::new(), guard: 0, in_kernel: true, killed: false, fds: alloc::vec::Vec::new(), exit_code: 0, parent: 0, pending: 0, handlers: [0; 32], restorer: 0, cmdline: alloc::string::String::new() });
        irq_restore(f);
    }
}

pub fn spawn(name: &'static str, entry: extern "C" fn()) { spawn_arg(name, entry, 0); }

pub fn spawn_arg(name: &'static str, entry: extern "C" fn(), arg: u64) -> usize {
    unsafe {
        let f = irq_save();
        // [pad][guard page (unmapped)][STACK_SIZE usable] -- overflow hits the guard instead of the heap
        let mut stack = alloc::vec![0u8; STACK_SIZE + 2 * GUARD];
        let base = stack.as_mut_ptr() as u64;
        let guard = (base + 0xfff) & !0xfff;
        let top = (base + (STACK_SIZE + 2 * GUARD) as u64) & !15;
        set_present(guard, false);
        let rsp = top - 72;
        let w = rsp as *mut u64;
        for i in 0..6 { *w.add(i) = 0; }
        *w.add(3) = entry as u64;                         // r12 (pop order: r15 r14 r13 r12 rbp rbx)
        *w.add(6) = task_trampoline as u64;               // return address
        let new_task = Task { rsp, state: T_READY, name, stack, wake: 0, guard, ktop: top, arg,  cr3: 0, brk: 0, caps: 0xffff_ffff, denied_logged: 0, death_tick: 0, collected: false, cwd: alloc::string::String::new(), in_kernel: true, killed: false, fds: alloc::vec::Vec::new(), exit_code: 0, parent: current(), pending: 0, handlers: [0; 32], restorer: 0, cmdline: alloc::string::String::new() };
        let parent_for_event = current();
        let pid = {
            let _guard = SCHED_LOCK.lock();  // Protect TASKS mutation
            // Reuse a fully reaped slot once nobody can still be waiting for it (zombie semantics):
            // its status was collected by wait(), its parent is gone, or it died more than 30 s ago.
            let tasks = tasks();
            let now = ticks();
            let mut slot = None;
            for i in 1..tasks.len() {
                let t = &tasks[i];
                if t.state != T_REAPED { continue; }
                let p = t.parent;
                let parent_gone = p >= tasks.len() || p == i || matches!(tasks[p].state, T_DEAD | T_REAPED);
                if t.collected || parent_gone || now.wrapping_sub(t.death_tick) > 3000 { slot = Some(i); break; }
            }
            match slot {
                Some(i) => { tasks[i] = new_task; i }
                None => { tasks.push(new_task); tasks.len() - 1 }
            }
        };
        event(EV_SPAWN, pid as u64, parent_for_event as u64);
        irq_restore(f);
        pid
    }
}

/// Must be called with interrupts disabled.
pub fn schedule() {
    unsafe {
        // Hold lock only for TASKS mutations, not for context switch
        let (old_rsp, new_rsp, next_ktop, next_cr3) = {
            let _guard = SCHED_LOCK.lock();  // Protect TASKS access
            let tasks = tasks();
            let n = tasks.len();
            let cur = current();
            let now = ticks();

            // Wake sleeping tasks
            for i in 0..n {
                if tasks[i].state == T_SLEEP && tasks[i].wake <= now {
                    tasks[i].state = T_READY;
                }
                if i != cur && tasks[i].state == T_DEAD {
                    user_free(&mut tasks[i]);
                    if tasks[i].guard != 0 { set_present(tasks[i].guard, true); tasks[i].guard = 0; }
                    tasks[i].stack = alloc::vec::Vec::new();
                    tasks[i].state = T_REAPED;
                }
            }

            if n < 2 { return; }

            // Find next READY task
            let mut next = cur;
            loop {
                next = (next + 1) % n;
                if tasks[next].state == T_READY { break; }
                if next == cur { return; }
            }
            if next == cur { return; }

            // Update CURRENT and get switch data
            set_current(next);
            let old = &mut tasks[cur].rsp as *mut u64 as u64;
            let new = tasks[next].rsp;
            (old, new, tasks[next].ktop, tasks[next].cr3)
        };  // Lock released here

        // Context switch without holding lock
        let old_ptr = old_rsp as *mut u64;
        if next_ktop != 0 { TSS.rsp[0] = next_ktop; set_syscall_kstack(next_ktop); }
        let target = if next_cr3 != 0 { next_cr3 } else { KERNEL_CR3.load(core::sync::atomic::Ordering::Relaxed) };
        if target != current_root() { write_cr3(target); }
        switch_to(old_ptr, new_rsp);
    }
}

pub fn yield_now() {
    let f = irq_save();
    schedule();
    irq_restore(f);
}

#[no_mangle]
pub extern "C" fn task_exit() {
    unsafe {
        let f = irq_save();
        mark_dead(current(), None);
        irq_restore(f);
    }
    loop {
        yield_now();
        // nothing else runnable (e.g. exiting from a syscall with IF=0): idle until a tick
        // so sleepers can wake instead of spinning with interrupts disabled
        unsafe { core::arch::asm!("sti", "hlt", "cli", options(nostack)) };
    }
}

/// Block the calling thread for `n` timer ticks (10 ms each).
pub fn sleep_ticks(n: u64) {
    unsafe {
        let f = irq_save();
        {
            let t = &mut cur_task();
            t.wake = ticks() + n;
            t.state = T_SLEEP;
        }
        loop {
            schedule();
            if cur_task().state == T_READY { break; }
            // nothing runnable: idle until the next interrupt
            core::arch::asm!("sti", "hlt", "cli", options(nostack));
        }
        irq_restore(f);
    }
}


pub fn worker(tag: &str, n: u64) {
    for i in 0..n {
        com1_write_string(tag);
        com1_write_string(" step ");
        com1_write_dec(i);
        com1_write_string("\n");
        sleep_ticks(20); // 200 ms, blocked (not spinning)
    }
}
pub extern "C" fn worker_a() { worker("  [A]", 5); }
pub extern "C" fn worker_b() { worker("  [B]", 5); }
pub extern "C" fn worker_c() { worker("  [C]", 5); }


pub extern "C" fn crash_thread() {
    com1_write_string("crash thread: dereferencing null\n");
    unsafe { core::ptr::write_volatile(0 as *mut u8, 1) };
    com1_write_string("unreachable\n");
}

/// Block until thread `pid` has exited. Returns false for an invalid pid.
pub fn wait_pid(pid: usize) -> bool { wait_code(pid).is_some() }

/// Block until `pid` has exited; returns its exit status and marks it collected (its slot becomes reusable).
pub fn wait_code(pid: usize) -> Option<u64> {
    loop {
        let r = {
            let f = irq_save();
            let t = { tasks() };
            let r = match t.get_mut(pid) {
                None => Some(None),
                Some(x) if x.state == T_DEAD || x.state == T_REAPED => { x.collected = true; Some(Some(x.exit_code)) }
                Some(_) => None,
            };
            irq_restore(f);
            r
        };
        if let Some(x) = r { return x; }
        if cur_interrupted() { return None; }
        sleep_ticks(1);
    }
}


/// Kill user process `i`. If it is inside the kernel (syscall) it is flagged and exits at the next
/// safe point; otherwise it is terminated immediately. Caller has IRQs off.
pub fn kill_task(i: usize) -> bool {
    unsafe {
        let tasks = tasks();
        if i >= tasks.len() { return false; }
        let t = &mut tasks[i];
        if t.cr3 == 0 || t.state == T_DEAD || t.state == T_REAPED { return false; }
        if t.in_kernel {
            t.killed = true;
            t.exit_code = 128 + 9;
            if t.state == T_SLEEP { t.state = T_READY; }
        } else {
            mark_dead(i, Some(128 + 9));
            if i == current() { RESCHED.store(true, core::sync::atomic::Ordering::Relaxed); }
        }
        true
    }
}

/// Ctrl-C: kill every live user process except shells ("sh"). Runs in IRQ context.
pub fn ctrl_c() {
    {
        com1_write_string("^C\n");
        let n = tasks().len();
        for i in 0..n {
            let skip = tasks()[i].name == "sh";
            if !skip { send_signal(i, SIGINT); }
        }
        RESCHED.store(true, core::sync::atomic::Ordering::Relaxed);
    }
}

pub fn cur_cwd() -> alloc::string::String {
    cur_task().cwd.clone()
}

/// Mark task `i` dead: record the exit code (keeps an already-set one if `code` is None), close its fds,
/// and raise SIGCHLD in its parent. Caller has IRQs off.
pub fn mark_dead(i: usize, code: Option<u64>) {
    {
        let tasks = tasks();
        if tasks[i].state == T_DEAD || tasks[i].state == T_REAPED { return; }
        tasks[i].state = T_DEAD;
        tasks[i].death_tick = ticks();
        event(EV_EXIT, i as u64, code.unwrap_or(tasks[i].exit_code));
        if let Some(c) = code { tasks[i].exit_code = c; }
        let parent = tasks[i].parent;
        if parent != i && parent < tasks.len() && tasks[parent].state != T_DEAD && tasks[parent].state != T_REAPED {
            tasks[parent].pending |= 1 << SIGCHLD;
        }
        // orphans: children of a dying task are adopted by the user-space init if it is alive, otherwise by task 0 (the kernel shell)
        let heir = (1..tasks.len()).find(|&k| k != i && tasks[k].name == "init" && tasks[k].cr3 != 0 && tasks[k].state != T_DEAD && tasks[k].state != T_REAPED).unwrap_or(0);
        for k in 0..tasks.len() {
            if k != i && tasks[k].parent == i && tasks[k].state != T_REAPED { tasks[k].parent = heir; if heir != k { event(EV_SPAWN, k as u64, heir as u64); } }
        }
        close_all_fds(i);
    }
}

#[inline(never)]
#[allow(unconditional_recursion)]
fn recurse(n: u64) -> u64 {
    let buf = [n as u8; 512];
    core::hint::black_box(&buf);
    recurse(n + 1) + buf[0] as u64
}
pub extern "C" fn overflow_thread() {
    kprintln!("overflow thread: recursing until the guard page");
    let r = recurse(0);
    kprintln!("unreachable {}", r);
}

/// Program names live for the whole run; interning keeps repeated spawns from leaking a string each time.
pub fn intern(name: &str) -> &'static str {
    static mut NAMES: alloc::vec::Vec<&'static str> = alloc::vec::Vec::new();
    let f = irq_save();
    let names = unsafe { &mut *core::ptr::addr_of_mut!(NAMES) };
    let r = match names.iter().find(|n| **n == name) {
        Some(n) => *n,
        None => { let n: &'static str = alloc::boxed::Box::leak(alloc::string::String::from(name).into_boxed_str()); names.push(n); n }
    };
    irq_restore(f);
    r
}

/// Live (ready or sleeping) user processes — the quantity MAX_PROCS bounds.
pub fn live_user_procs() -> usize {
    let f = irq_save();
    let n = { tasks().iter().filter(|t| t.cr3 != 0 && (t.state == T_READY || t.state == T_SLEEP)).count() };
    irq_restore(f);
    n
}
