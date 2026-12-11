use spin::Mutex;
use lazy_static::lazy_static;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskState {
    Ready,
    Running,
    Blocked,
    Dead,
}

pub struct Task {
    id: u32,
    state: TaskState,
}

pub struct TaskManager {
    tasks: [Option<Task>; 16],
    task_count: usize,
}

impl TaskManager {
    fn new() -> Self {
        TaskManager {
            tasks: Default::default(),
            task_count: 0,
        }
    }
}

lazy_static! {
    static ref TASK_MANAGER: Mutex<TaskManager> = Mutex::new(TaskManager::new());
}

pub fn init() {
    let _ = TASK_MANAGER.lock();
    println!("Task manager initialized");
}

pub fn on_timer_tick() {
    // Scheduler invoked by timer
}

pub fn spawn(state: TaskState) -> Option<u32> {
    None
}

pub fn yield_task() {
    // Yield to next task
}
