//! GIC-400 (Generic Interrupt Controller) Driver
//! BCM2711 has GIC-400 v2

use core::ptr::{read_volatile, write_volatile};

// GIC-400 base addresses for BCM2711
const GIC_BASE: usize = 0xFF840000;
const GICD_BASE: usize = GIC_BASE + 0x1000; // Distributor
const GICC_BASE: usize = GIC_BASE + 0x2000; // CPU Interface

// Distributor registers
const GICD_CTLR: *mut u32 = (GICD_BASE + 0x000) as *mut u32;
const GICD_TYPER: *mut u32 = (GICD_BASE + 0x004) as *mut u32;
const GICD_ISENABLER: *mut u32 = (GICD_BASE + 0x100) as *mut u32;
const GICD_IPRIORITYR: *mut u8 = (GICD_BASE + 0x400) as *mut u8;
const GICD_ITARGETSR: *mut u8 = (GICD_BASE + 0x800) as *mut u8;
const GICD_ICFGR: *mut u32 = (GICD_BASE + 0xC00) as *mut u32;

// CPU Interface registers
const GICC_CTLR: *mut u32 = (GICC_BASE + 0x000) as *mut u32;
const GICC_PMR: *mut u32 = (GICC_BASE + 0x004) as *mut u32;
const GICC_IAR: *mut u32 = (GICC_BASE + 0x00C) as *mut u32;
const GICC_EOIR: *mut u32 = (GICC_BASE + 0x010) as *mut u32;

pub unsafe fn init() {
    // 1. Disable distributor
    write_volatile(GICD_CTLR, 0);

    // 2. Get number of interrupt lines
    let typer = read_volatile(GICD_TYPER);
    let num_lines = ((typer & 0x1F) + 1) * 32;

    // 3. Disable all interrupts
    for i in 0..(num_lines / 32) {
        write_volatile(GICD_ISENABLER.add(i as usize), 0xFFFFFFFF);
    }

    // 4. Set all interrupts to lowest priority
    for i in 0..num_lines {
        write_volatile(GICD_IPRIORITYR.add(i as usize), 0xFF);
    }

    // 5. Target all interrupts to CPU 0
    for i in 0..num_lines {
        write_volatile(GICD_ITARGETSR.add(i as usize), 0x01);
    }

    // 6. Configure all interrupts as level-sensitive
    for i in 0..(num_lines / 16) {
        write_volatile(GICD_ICFGR.add(i as usize), 0);
    }

    // 7. Enable distributor
    write_volatile(GICD_CTLR, 1);

    // 8. Set priority mask to allow all interrupts
    write_volatile(GICC_PMR, 0xFF);

    // 9. Enable CPU interface
    write_volatile(GICC_CTLR, 1);
}

pub fn enable_interrupt(irq: u32) {
    unsafe {
        let reg = GICD_ISENABLER.add((irq / 32) as usize);
        let bit = irq % 32;
        write_volatile(reg, 1 << bit);
    }
}

pub fn acknowledge_interrupt() -> u32 {
    unsafe { read_volatile(GICC_IAR) & 0x3FF }
}

pub fn end_of_interrupt(irq: u32) {
    unsafe {
        write_volatile(GICC_EOIR, irq);
    }
}
