//! MMU (Memory Management Unit) Initialization for AArch64
//! 
//! Sets up virtual memory with identity mapping

use core::ptr::write_volatile;

// Translation table entries
const TABLE_SIZE: usize = 512;
const PAGE_SIZE: usize = 4096;

// Attribute indices for MAIR_EL1
const MAIR_DEVICE_nGnRnE: u64 = 0x00;
const MAIR_NORMAL_NC: u64 = 0x44;
const MAIR_NORMAL: u64 = 0xFF;

// Page table entry flags
const PTE_VALID: u64 = 1 << 0;
const PTE_TABLE: u64 = 1 << 1;
const PTE_BLOCK: u64 = 0 << 1;
const PTE_AF: u64 = 1 << 10; // Access flag
const PTE_SH_INNER: u64 = 3 << 8;
const PTE_SH_OUTER: u64 = 2 << 8;

// Memory attributes
const MAIR_IDX_DEVICE: u64 = 0;
const MAIR_IDX_NORMAL: u64 = 1;

#[repr(C, align(4096))]
struct PageTable {
    entries: [u64; TABLE_SIZE],
}

// Page tables (4KB each, 512 entries)
static mut L1_TABLE: PageTable = PageTable { entries: [0; TABLE_SIZE] };
static mut L2_TABLE_RAM: PageTable = PageTable { entries: [0; TABLE_SIZE] };
static mut L2_TABLE_DEV: PageTable = PageTable { entries: [0; TABLE_SIZE] };

pub unsafe fn init() {
    // 1. Configure MAIR_EL1 (Memory Attribute Indirection Register)
    let mair_value = (MAIR_DEVICE_nGnRnE << 0)
        | (MAIR_NORMAL << 8)
        | (MAIR_NORMAL_NC << 16);
    
    core::arch::asm!(
        "msr mair_el1, {}",
        in(reg) mair_value
    );

    // 2. Configure TCR_EL1 (Translation Control Register)
    let tcr_value: u64 = (16 << 0)      // T0SZ = 16 (48-bit VA)
        | (0 << 6)                      // Reserved
        | (0b00 << 8)                   // IRGN0 = Normal, Inner Non-cacheable
        | (0b00 << 10)                  // ORGN0 = Normal, Outer Non-cacheable
        | (0b11 << 12)                  // SH0 = Inner Shareable
        | (0b00 << 14)                  // TG0 = 4KB granule
        | (0b101 << 32);                // IPS = 48-bit physical address
    
    core::arch::asm!(
        "msr tcr_el1, {}",
        in(reg) tcr_value
    );

    // 3. Create page tables
    setup_l1_table();
    setup_l2_table_ram();
    setup_l2_table_dev();

    // 4. Set TTBR0_EL1 (Translation Table Base Register)
    let ttbr0 = &L1_TABLE as *const _ as u64;
    core::arch::asm!(
        "msr ttbr0_el1, {}",
        in(reg) ttbr0
    );

    // 5. ISB (Instruction Synchronization Barrier)
    core::arch::asm!("isb");

    // 6. Enable MMU in SCTLR_EL1
    let mut sctlr: u64;
    core::arch::asm!(
        "mrs {}, sctlr_el1",
        out(reg) sctlr
    );
    
    sctlr |= (1 << 0)   // M - Enable MMU
        | (1 << 2)      // C - Enable data cache
        | (1 << 12);    // I - Enable instruction cache
    
    core::arch::asm!(
        "msr sctlr_el1, {}",
        in(reg) sctlr
    );

    // 7. Final ISB
    core::arch::asm!("isb");
}

unsafe fn setup_l1_table() {
    // Entry 0: RAM (0x0000_0000 - 0x3FFF_FFFF) -> L2 table
    L1_TABLE.entries[0] = (&L2_TABLE_RAM as *const _ as u64)
        | PTE_VALID
        | PTE_TABLE;

    // Entry 3: Peripherals (0xC000_0000 - 0xFFFF_FFFF) -> L2 table
    L1_TABLE.entries[3] = (&L2_TABLE_DEV as *const _ as u64)
        | PTE_VALID
        | PTE_TABLE;
}

unsafe fn setup_l2_table_ram() {
    // Identity map RAM: 0x0 - 0x40000000 (1GB)
    // Using 2MB blocks (512 entries * 2MB = 1GB)
    let block_size = 2 * 1024 * 1024; // 2MB
    
    for i in 0..512 {
        let addr = (i * block_size) as u64;
        L2_TABLE_RAM.entries[i] = addr
            | PTE_VALID
            | PTE_AF
            | PTE_SH_INNER
            | ((MAIR_IDX_NORMAL) << 2)
            | (0 << 1); // Block entry
    }
}

unsafe fn setup_l2_table_dev() {
    // Identity map peripherals: 0xFE000000 - 0xFF000000
    // BCM2711 peripherals base at 0xFE000000
    let base_addr = 0xFE000000u64;
    let block_size = 2 * 1024 * 1024; // 2MB
    
    // Calculate starting index in L2 table
    // 0xFE000000 = 0x3F8 * 2MB (within 1GB region starting at 0xC0000000)
    let start_idx = ((base_addr & 0x3FFFFFFF) / block_size as u64) as usize;
    
    for i in 0..16 {
        let addr = base_addr + (i * block_size) as u64;
        L2_TABLE_DEV.entries[start_idx + i] = addr
            | PTE_VALID
            | PTE_AF
            | ((MAIR_IDX_DEVICE) << 2)
            | (0 << 1); // Block entry
    }
}

pub fn is_enabled() -> bool {
    let sctlr: u64;
    unsafe {
        core::arch::asm!(
            "mrs {}, sctlr_el1",
            out(reg) sctlr
        );
    }
    (sctlr & 1) != 0
}
