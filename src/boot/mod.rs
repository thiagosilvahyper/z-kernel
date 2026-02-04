//! Boot module - Hardware initialization

pub mod uart;
pub mod mmu;

pub fn init() {
    unsafe {
        uart::init();
        mmu::init();
    }
}
