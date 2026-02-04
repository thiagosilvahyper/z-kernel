//! Architecture-specific code for AArch64

pub mod gic;
pub mod timer;
pub mod bcm2711;

pub fn init() {
    unsafe {
        gic::init();
        timer::init();
    }
}
