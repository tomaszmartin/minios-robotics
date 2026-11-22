use core::ptr::write_volatile;

// SysTick related registers
// Controls timer (Control and Status Register)
const SYST_CSR: *mut u32 = 0xE000_E010 as *mut u32;
// Value from which timer starts (Reload Value Register)
// it will count down to 0 from this value
const SYST_RVR: *mut u32 = 0xE000_E014 as *mut u32;
// Current timer value (Current Value Register)
const SYST_CVR: *mut u32 = 0xE000_E018 as *mut u32;

// Bits for SYST_CSR (Control and Status Register)
// Turn on the timer
const ENABLE: u32 = 1 << 0;
// Turn on system interrupt
const TICKINT: u32 = 1 << 1;
// Use processor clock (0 mean external clock)
const CLKSOURCE: u32 = 1 << 2;

const CPU_HZ: u32 = 64_000_000; // 64 MHz processor
const TICK_HZ: u32 = 1_000;

pub fn init() {
    let reload = CPU_HZ / TICK_HZ - 1;

    unsafe {
        // Stop timer
        write_volatile(SYST_CSR, 0);
        // Count down to zero from `reload`
        write_volatile(SYST_RVR, reload);
        // Set current value
        write_volatile(SYST_CVR, 0);

        // Start the timer
        // After this every after every `reload` cycles
        // processor will invoke SysTick function
        write_volatile(SYST_CSR, ENABLE | TICKINT | CLKSOURCE);
    }
}
