// Simple cooperative scheduler

// Custom type, pointer to a function that takes system time in millis
pub type TaskFn = fn(u32);

pub struct Task {
    period_ms: u32,
    last_run_ms: u32,
    handler: TaskFn,
}

impl Task {
    pub const fn new(period_ms: u32, handler: TaskFn) -> Self {
        Self {
            period_ms,
            last_run_ms: 0,
            handler,
        }
    }
}

pub struct Scheduler<const N: usize> {
    tasks: [Task; N],
}

impl<const N: usize> Scheduler<N> {
    pub const fn new(tasks: [Task; N]) -> Self {
        Self { tasks }
    }

    #[inline(never)]
    pub fn run_ready(&mut self, now_ms: u32) {
        for task in &mut self.tasks {
            if is_due(now_ms, task.last_run_ms, task.period_ms) {
                task.last_run_ms = now_ms;
                (task.handler)(now_ms);
            }
        }
    }
}

#[inline(never)]
pub fn is_due(now_ms: u32, last_run_ms: u32, period_ms: u32) -> bool {
    now_ms.wrapping_sub(last_run_ms) >= period_ms
}
