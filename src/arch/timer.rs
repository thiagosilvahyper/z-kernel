//! ARM Generic Timer Driver

use core::arch::asm;

const TIMER_FREQ: u64 = 54_000_000; // 54 MHz on BCM2711

pub unsafe fn init() {
    // Enable timer
    enable_timer();
}

pub fn enable_timer() {
    unsafe {
        asm!(
            "msr cntp_ctl_el0, {val}",
            val = in(reg) 1u64 // Enable bit
        );
    }
}

pub fn disable_timer() {
    unsafe {
        asm!(
            "msr cntp_ctl_el0, {val}",
            val = in(reg) 0u64
        );
    }
}

pub fn set_timeout(ticks: u64) {
    unsafe {
        asm!(
            "msr cntp_tval_el0, {}",
            in(reg) ticks
        );
    }
}

pub fn get_counter() -> u64 {
    let count: u64;
    unsafe {
        asm!(
            "mrs {}, cntpct_el0",
            out(reg) count
        );
    }
    count
}

pub fn get_frequency() -> u64 {
    let freq: u64;
    unsafe {
        asm!(
            "mrs {}, cntfrq_el0",
            out(reg) freq
        );
    }
    freq
}

pub fn delay_us(us: u64) {
    let freq = get_frequency();
    let start = get_counter();
    let ticks = (us * freq) / 1_000_000;
    
    while (get_counter() - start) < ticks {
        core::hint::spin_loop();
    }
}

pub fn delay_ms(ms: u64) {
    delay_us(ms * 1000);
}
