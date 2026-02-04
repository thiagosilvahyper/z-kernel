//! Mini UART Driver for BCM2711 (Raspberry Pi 4)
//! 
//! Early console output for debugging

use core::ptr::{read_volatile, write_volatile};

// BCM2711 Mini UART registers (ARM peripherals base + 0x215000)
const MMIO_BASE: usize = 0xFE000000;
const AUX_BASE: usize = MMIO_BASE + 0x215000;

const AUX_ENABLES: *mut u32 = (AUX_BASE + 0x04) as *mut u32;
const AUX_MU_IO: *mut u32 = (AUX_BASE + 0x40) as *mut u32;
const AUX_MU_IER: *mut u32 = (AUX_BASE + 0x44) as *mut u32;
const AUX_MU_IIR: *mut u32 = (AUX_BASE + 0x48) as *mut u32;
const AUX_MU_LCR: *mut u32 = (AUX_BASE + 0x4C) as *mut u32;
const AUX_MU_MCR: *mut u32 = (AUX_BASE + 0x50) as *mut u32;
const AUX_MU_LSR: *mut u32 = (AUX_BASE + 0x54) as *mut u32;
const AUX_MU_CNTL: *mut u32 = (AUX_BASE + 0x60) as *mut u32;
const AUX_MU_BAUD: *mut u32 = (AUX_BASE + 0x68) as *mut u32;

// GPIO registers
const GPFSEL1: *mut u32 = (MMIO_BASE + 0x200004) as *mut u32;
const GPPUD: *mut u32 = (MMIO_BASE + 0x200094) as *mut u32;
const GPPUDCLK0: *mut u32 = (MMIO_BASE + 0x200098) as *mut u32;

pub fn init() {
    unsafe {
        // Enable mini UART
        write_volatile(AUX_ENABLES, 1);

        // Disable interrupts
        write_volatile(AUX_MU_IER, 0);
        
        // Disable TX/RX during configuration
        write_volatile(AUX_MU_CNTL, 0);
        
        // 8-bit mode
        write_volatile(AUX_MU_LCR, 3);
        
        // RTS line high
        write_volatile(AUX_MU_MCR, 0);
        
        // Clear FIFO
        write_volatile(AUX_MU_IIR, 0xC6);
        
        // Set baud rate to 115200
        // Baud = system_clock / (8 * (baud_reg + 1))
        // 250MHz / (8 * (270 + 1)) = 115207 baud
        write_volatile(AUX_MU_BAUD, 270);

        // Configure GPIO pins 14 and 15
        let mut ra = read_volatile(GPFSEL1);
        ra &= !((7 << 12) | (7 << 15)); // Clear bits for GPIO14 and GPIO15
        ra |= (2 << 12) | (2 << 15);     // ALT5 for both
        write_volatile(GPFSEL1, ra);

        // Disable pull-up/down
        write_volatile(GPPUD, 0);
        delay(150);
        
        // Clock the control signal into pins 14 and 15
        write_volatile(GPPUDCLK0, (1 << 14) | (1 << 15));
        delay(150);
        
        // Remove clock
        write_volatile(GPPUDCLK0, 0);

        // Enable TX/RX
        write_volatile(AUX_MU_CNTL, 3);
    }
}

pub fn putc(c: u8) {
    unsafe {
        // Wait for transmit FIFO to have space
        while (read_volatile(AUX_MU_LSR) & 0x20) == 0 {
            core::hint::spin_loop();
        }
        write_volatile(AUX_MU_IO, c as u32);
    }
}

pub fn puts(s: &str) {
    for byte in s.bytes() {
        if byte == b'\n' {
            putc(b'\r'); // CR before LF
        }
        putc(byte);
    }
}

pub fn getc() -> Option<u8> {
    unsafe {
        // Check if data available
        if (read_volatile(AUX_MU_LSR) & 0x01) != 0 {
            Some((read_volatile(AUX_MU_IO) & 0xFF) as u8)
        } else {
            None
        }
    }
}

pub fn put_hex(mut n: u64) {
    puts("0x");
    for i in (0..16).rev() {
        let digit = ((n >> (i * 4)) & 0xF) as u8;
        let c = if digit < 10 {
            b'0' + digit
        } else {
            b'A' + (digit - 10)
        };
        putc(c);
    }
}

fn delay(count: u32) {
    for _ in 0..count {
        unsafe {
            core::arch::asm!("nop");
        }
    }
}
