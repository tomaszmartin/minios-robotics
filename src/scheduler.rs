// Simple cooperative scheduler

#[derive(Clone, Copy)]
pub struct TaskContext {
    // time before task started
    pub now_ms: u32,
    // delay in ms
    pub lateness_ms: u32,
}

// Custom type, pointer to a function that takes system time in millis
pub type TaskFn = fn(TaskContext);
pub type ClockFn = fn() -> u32;

pub struct Task {
    period_ms: u32,
    last_run_ms: u32,
    handler: TaskFn,
}

impl Task {
    pub const fn new(period_ms: u32, handler: TaskFn) -> Self {
        assert!(period_ms > 0);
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
    pub fn run_ready(&mut self, clock_ms: ClockFn) {
        for task in &mut self.tasks {
            let now_ms = clock_ms();
            let elapsed_ms = now_ms.wrapping_sub(task.last_run_ms);

            if elapsed_ms >= task.period_ms {
                let lateness_ms = elapsed_ms - task.period_ms;
                task.last_run_ms = now_ms;

                (task.handler)(TaskContext {
                    now_ms,
                    lateness_ms,
                })
            }
        }
    }
}
