#![no_std]
#![no_main]

mod matrix;
mod systick;

use core::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use cortex_m as _;
use cortex_m_rt::{entry, exception};
use matrix::LedMatrix;
use panic_halt as _;
use rtt_target::{rprintln, rtt_init_print};

static DISPLAY: LedMatrix = LedMatrix::new();
const HEART: [[u8; 5]; 5] = [
    [0, 1, 0, 1, 0],
    [1, 1, 1, 1, 1],
    [1, 1, 1, 1, 1],
    [0, 1, 1, 1, 0],
    [0, 0, 1, 0, 0],
];

#[no_mangle]
static TICKS_MS: AtomicU32 = AtomicU32::new(0);
#[no_mangle]
static NEXT_ROW: AtomicUsize = AtomicUsize::new(0);

#[entry]
fn main() -> ! {
    rtt_init_print!();
    rprintln!("MiniOS Robotics: kernel start");
    DISPLAY.init();
    systick::init();

    let mut last_report = 0u32;

    loop {
        let now = TICKS_MS.load(Ordering::Relaxed);
        if now.wrapping_sub(last_report) >= 1_000 {
            last_report = now;
            rprintln!("MiniOS uptime: {} ms", now);
        }
        cortex_m::asm::wfi();
    }
}

#[exception]
fn SysTick() {
    let row = NEXT_ROW.load(Ordering::Relaxed);
    NEXT_ROW.store((row + 1) % 5, Ordering::Relaxed);

    DISPLAY.drive_row(row, &HEART[row]);
    TICKS_MS.fetch_add(1, Ordering::Relaxed);
}
