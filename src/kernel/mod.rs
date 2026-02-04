//! Z-Kernel 3.0 - Core Kernel Subsystems

pub mod ai_scheduler;
pub mod multikernel;
pub mod exo_libos;
pub mod capabilities;
pub mod fibers;
pub mod scheduler;
pub mod ipc;

pub fn init() {
    unsafe {
        ai_scheduler::init();
        fibers::init();
        ipc::init();
        multikernel::init();
        exo_libos::init();
        capabilities::init();
    }
}
