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
    priority: u8,
}

pub struct TaskManager {
    tasks: [Option<Task>; 16],
    current_task: usize,
    task_count: usize,
}

impl TaskManager {
    fn new() -> Self {
        TaskManager {
            tasks: Default::default(),
            current_task: 0,
            task_count: 0,
        }
    }

    fn spawn(&mut self, priority: u8) -> Option<u32> {
        if self.task_count >= 16 {
            return None;
        }

        let id = self.task_count as u32;
        self.tasks[self.task_count] = Some(Task {
            id,
            state: TaskState::Ready,
            priority,
        });
        self.task_count += 1;
        Some(id)
    }
}

lazy_static! {
    static ref TASK_MANAGER: Mutex<TaskManager> = Mutex::new(TaskManager::new());
}

pub fn init() {
    println!("Task manager initialized");
}

pub fn on_timer_tick() {
    // Simple cooperative scheduling
}

pub fn spawn_task(priority: u8) -> Option<u32> {
    TASK_MANAGER.lock().spawn(priority)
}

pub fn yield_task() {
    // Yield execution to next task
}
