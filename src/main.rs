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

static DISPLAY: LedMatrix = LedMatrix::new();
const HEART: [[u8; 5]; 5] = [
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

#[inline(never)]
fn animate_task(_now_ms: u32) {
    SHOW_HEART.fetch_xor(true, Ordering::Relaxed);
}

fn report_task(now_ms: u32) {
    let name = if SHOW_HEART.load(Ordering::Relaxed) {
        "heart"
    } else {
        "cross"
    };
    rprintln!("MiniOS uptime: {} | {}", now_ms, name);
}

#[entry]
fn main() -> ! {
    rtt_init_print!();
    rprintln!("MiniOS Robotics: kernel start");

    DISPLAY.init();
    let mut scheduler =
        Scheduler::new([Task::new(500, animate_task), Task::new(1_500, report_task)]);
    systick::init();

    loop {
        let now = TICKS_MS.load(Ordering::Relaxed);
        scheduler.run_ready(now);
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
