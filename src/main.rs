#![no_std]
#![no_main]

mod matrix;
mod scheduler;
mod systick;

use core::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use cortex_m as _;
use cortex_m_rt::{entry, exception};
use matrix::LedMatrix;
use panic_halt as _;
use rtt_target::{rprintln, rtt_init_print};
use scheduler::{Scheduler, Task};

use crate::scheduler::TaskContext;

const BLOCKING_MODE: bool = false;
const WORK_UNITS: u32 = 120;
const CYCLER_PER_UNIT: u32 = 500_000;

static DISPLAY: LedMatrix = LedMatrix::new();
static HEART: [[u8; 5]; 5] = [
    [0, 1, 0, 1, 0],
    [1, 1, 1, 1, 1],
    [1, 1, 1, 1, 1],
    [0, 1, 1, 1, 0],
    [0, 0, 1, 0, 0],
];
static CROSS: [[u8; 5]; 5] = [
    [0, 0, 1, 0, 0],
    [0, 0, 1, 0, 0],
    [1, 1, 1, 1, 1],
    [0, 0, 1, 0, 0],
    [0, 0, 1, 0, 0],
];

#[no_mangle]
static TICKS_MS: AtomicU32 = AtomicU32::new(0);
#[no_mangle]
static NEXT_ROW: AtomicUsize = AtomicUsize::new(0);
#[no_mangle]
static SHOW_HEART: AtomicBool = AtomicBool::new(true);
#[no_mangle]
static WORK_UNITS_DONE: AtomicU32 = AtomicU32::new(0);
#[no_mangle]
static WORK_STARTED_MS: AtomicU32 = AtomicU32::new(0);

#[inline(never)]
fn clock_ms() -> u32 {
    TICKS_MS.load(Ordering::Relaxed)
}

fn work_unit() {
    cortex_m::asm::delay(CYCLER_PER_UNIT);
}

#[inline(never)]
fn animate_task(ctx: TaskContext) {
    SHOW_HEART.fetch_xor(true, Ordering::Relaxed);
    if ctx.lateness_ms >= 50 {
        rprintln!(
            "animate_task lateness_ms={} ms, now_ms={}",
            ctx.lateness_ms,
            ctx.now_ms
        );
    }
}

fn report_task(ctx: TaskContext) {
    let completed = WORK_UNITS_DONE.load(Ordering::Relaxed);
    rprintln!(
        "report_task lateness_ms={} ms, now_ms={}, completed={}/{}",
        ctx.lateness_ms,
        ctx.now_ms,
        completed,
        WORK_UNITS,
    );
}

fn work_task(ctx: TaskContext) {
    let completed = WORK_UNITS_DONE.load(Ordering::Relaxed);
    if completed >= WORK_UNITS {
        return;
    }

    if completed == 0 {
        WORK_STARTED_MS.store(ctx.now_ms, Ordering::Relaxed);
        rprintln!("work_task start now_ms={}", ctx.now_ms);
    }

    let units_this_call = if BLOCKING_MODE {
        WORK_UNITS - completed
    } else {
        1
    };

    for _ in 0..units_this_call {
        work_unit();
    }

    let total = completed + units_this_call;
    WORK_UNITS_DONE.store(total, Ordering::Relaxed);

    if total == WORK_UNITS {
        let elapsed_ms = clock_ms().wrapping_sub(WORK_STARTED_MS.load(Ordering::Relaxed));
        rprintln!(
            "work_task done now_ms={}, elapsed_ms={}",
            ctx.now_ms,
            elapsed_ms
        );
    }
}

#[entry]
fn main() -> ! {
    rtt_init_print!();
    rprintln!("MiniOS Robotics: kernel start");
    rprintln!(
        "Mode: {}",
        if BLOCKING_MODE { "blocking" } else { "chunks" }
    );

    DISPLAY.init();
    let work_period = if BLOCKING_MODE { 1_000 } else { 10 };

    let mut scheduler = Scheduler::new([
        Task::new(work_period, work_task),
        Task::new(250, animate_task),
        Task::new(1_000, report_task),
    ]);
    systick::init();

    loop {
        scheduler.run_ready(clock_ms);
        cortex_m::asm::wfi();
    }
}

#[exception]
fn SysTick() {
    let row = NEXT_ROW.load(Ordering::Relaxed);
    NEXT_ROW.store((row + 1) % 5, Ordering::Relaxed);

    if SHOW_HEART.load(Ordering::Relaxed) {
        DISPLAY.drive_row(row, &HEART[row]);
    } else {
        DISPLAY.drive_row(row, &CROSS[row]);
    }

    TICKS_MS.fetch_add(1, Ordering::Relaxed);
}
