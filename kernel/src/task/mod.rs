use spin::Mutex;
use lazy_static::lazy_static;
use core::mem;
use crate::println;

/// Task execution state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum TaskState {
    Ready = 0,
    Running = 1,
    Blocked = 2,
    Dead = 3,
}

/// Saved CPU context (registers) for a task
#[derive(Debug, Clone, Copy)]
pub struct Context {
    pub rax: u64,
    pub rbx: u64,
    pub rcx: u64,
    pub rdx: u64,
    pub rsi: u64,
    pub rdi: u64,
    pub rbp: u64,
    pub r8: u64,
    pub r9: u64,
    pub r10: u64,
    pub r11: u64,
    pub r12: u64,
    pub r13: u64,
    pub r14: u64,
    pub r15: u64,
    pub rip: u64,
    pub rsp: u64,
}

impl Default for Context {
    fn default() -> Self {
        Context {
            rax: 0, rbx: 0, rcx: 0, rdx: 0,
            rsi: 0, rdi: 0, rbp: 0,
            r8: 0, r9: 0, r10: 0, r11: 0,
            r12: 0, r13: 0, r14: 0, r15: 0,
            rip: 0, rsp: 0,
        }
    }
}

/// A kernel task / process
pub struct Task {
    pub id: u32,
    pub state: TaskState,
    pub context: Context,
    pub priority: u8,
    pub ticks: u64,
}

impl Task {
    fn new(id: u32, entry_point: u64, stack_top: u64) -> Self {
        let mut ctx = Context::default();
        ctx.rip = entry_point;
        ctx.rsp = stack_top;

        Task {
            id,
            state: TaskState::Ready,
            context: ctx,
            priority: 0,
            ticks: 0,
        }
    }
}

/// Cooperative task scheduler
pub struct TaskManager {
    tasks: [Option<Task>; 16],
    task_count: u32,
    current_task_id: u32,
    total_ticks: u64,
}

impl TaskManager {
    fn new() -> Self {
        TaskManager {
            tasks: Default::default(),
            task_count: 0,
            current_task_id: 0,
            total_ticks: 0,
        }
    }

    /// Create a new task
    fn spawn(&mut self, entry_point: u64) -> Option<u32> {
        if self.task_count >= 16 {
            return None;
        }

        let id = self.task_count;

        // Allocate stack for task (2 pages = 8KB per task)
        let stack_top = 0xFFFF_8000_0000 - (id as u64 * 0x2000);

        let task = Task::new(id, entry_point, stack_top);

        if (id as usize) < self.tasks.len() {
            self.tasks[id as usize] = Some(task);
            self.task_count += 1;
            Some(id)
        } else {
            None
        }
    }

    /// Round-robin scheduling: get next ready task
    fn schedule(&mut self) -> Option<&'static mut Task> {
        // Find next ready task (simple round-robin)
        let mut attempts = 0;
        loop {
            if attempts >= 16 {
                return None;
            }

            self.current_task_id = (self.current_task_id + 1) % self.task_count;
            attempts += 1;

            if let Some(task) = &mut self.tasks[self.current_task_id as usize] {
                if task.state == TaskState::Ready || task.state == TaskState::Running {
                    task.state = TaskState::Running;
                    // SAFETY: We're returning a mutable reference to a task we control
                    // The task is pinned in the manager and won't move
                    return Some(unsafe {
                        mem::transmute(&mut self.tasks[self.current_task_id as usize] as *mut _)
                    });
                }
            }
        }
    }

    fn on_timer(&mut self) {
        self.total_ticks += 1;

        // Switch task every ~10 ticks (100ms at 10kHz timer)
        if self.total_ticks % 10 == 0 {
            if let Some(task) = &mut self.tasks[self.current_task_id as usize] {
                task.state = TaskState::Ready;
            }
        }
    }

    fn task_count(&self) -> u32 {
        self.task_count
    }
}

lazy_static! {
    static ref TASK_MANAGER: Mutex<TaskManager> = Mutex::new(TaskManager::new());
}

pub fn init() {
    println!("[M5] Task scheduler initialized");
    println!("     Cooperative multitasking ready");
}

/// Called by timer interrupt to advance scheduler
pub fn on_timer_tick() {
    if let Some(mut mgr) = TASK_MANAGER.try_lock() {
        mgr.on_timer();
    }
}

/// Spawn a new kernel task
pub fn spawn_task(entry_point: u64) -> Option<u32> {
    if let Some(mut mgr) = TASK_MANAGER.try_lock() {
        mgr.spawn(entry_point)
    } else {
        None
    }
}

/// Yield execution to next task
pub fn yield_task() {
    if let Some(mut mgr) = TASK_MANAGER.try_lock() {
        // Mark current task as ready for scheduling
        // (In real preemptive kernel, this would trigger context switch)
    }
}

/// Get current task count
pub fn task_count() -> u32 {
    if let Some(mgr) = TASK_MANAGER.try_lock() {
        mgr.task_count()
    } else {
        0
    }
}
