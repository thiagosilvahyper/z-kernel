//! BCM2711 (Raspberry Pi 4) Peripheral Definitions

pub const PERIPHERAL_BASE: usize = 0xFE000000;

// GPIO
pub const GPIO_BASE: usize = PERIPHERAL_BASE + 0x200000;
pub const GPFSEL0: usize = GPIO_BASE + 0x00;
pub const GPFSEL1: usize = GPIO_BASE + 0x04;
pub const GPSET0: usize = GPIO_BASE + 0x1C;
pub const GPCLR0: usize = GPIO_BASE + 0x28;
pub const GPLEV0: usize = GPIO_BASE + 0x34;

// UART
pub const UART0_BASE: usize = PERIPHERAL_BASE + 0x201000;
pub const UART1_BASE: usize = PERIPHERAL_BASE + 0x215000; // Mini UART

// SPI
pub const SPI0_BASE: usize = PERIPHERAL_BASE + 0x204000;

// I2C
pub const I2C0_BASE: usize = PERIPHERAL_BASE + 0x205000;
pub const I2C1_BASE: usize = PERIPHERAL_BASE + 0x804000;

// PWM
pub const PWM_BASE: usize = PERIPHERAL_BASE + 0x20C000;

// Clock Manager
pub const CM_BASE: usize = PERIPHERAL_BASE + 0x101000;
pub const CM_GP0CTL: usize = CM_BASE + 0x70;
pub const CM_GP0DIV: usize = CM_BASE + 0x74;
pub const CM_PASSWORD: u32 = 0x5A000000;

// Watchdog
pub const PM_BASE: usize = PERIPHERAL_BASE + 0x100000;
pub const PM_RSTC: usize = PM_BASE + 0x1C;
pub const PM_WDOG: usize = PM_BASE + 0x24;

// System Timer
pub const SYSTIMER_BASE: usize = PERIPHERAL_BASE + 0x003000;
pub const SYSTIMER_CS: usize = SYSTIMER_BASE + 0x00;
pub const SYSTIMER_CLO: usize = SYSTIMER_BASE + 0x04;
pub const SYSTIMER_CHI: usize = SYSTIMER_BASE + 0x08;

// IRQ Numbers
pub const IRQ_TIMER0: u32 = 96;
pub const IRQ_TIMER1: u32 = 97;
pub const IRQ_TIMER2: u32 = 98;
pub const IRQ_TIMER3: u32 = 99;
pub const IRQ_UART: u32 = 121;
pub const IRQ_GPIO0: u32 = 145;
pub const IRQ_GPIO1: u32 = 146;
pub const IRQ_GPIO2: u32 = 147;
pub const IRQ_GPIO3: u32 = 148;

// Clock frequencies
pub const CORE_FREQ: u32 = 500_000_000; // 500 MHz
pub const UART_FREQ: u32 = 48_000_000;  // 48 MHz
