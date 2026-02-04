//! Z-Kernel 3.0 - Main Entry Point
//! 
//! World's first AI-Native Kernel with Hybrid ML+Deterministic Scheduling

#![no_std]
#![no_main]
#![feature(naked_functions)]
#![feature(asm_const)]

extern crate alloc;

use core::panic::PanicInfo;

mod allocator;
mod boot;
mod arch;
mod kernel;

/// Entry point - called by boot.s after initial setup
#[no_mangle]
pub unsafe extern "C" fn _start() -> ! {
    // 1. Initialize UART for debug output
    boot::uart::init();
    boot::uart::puts("Z-Kernel 3.0 - AI-Native Kernel\n");
    boot::uart::puts("HYPEROKBIT Project (c) 2026\n");
    boot::uart::puts("================================\n\n");

    // 2. Configure MMU and enable paging
    boot::uart::puts("[1/5] Initializing MMU...\n");
    boot::mmu::init();
    boot::uart::puts("      MMU enabled with 48-bit VA\n");

    // 3. Initialize heap allocator
    boot::uart::puts("[2/5] Initializing heap allocator...\n");
    allocator::init_heap();
    boot::uart::puts("      Heap: 4 MB allocated\n");

    // 4. Initialize GIC (Generic Interrupt Controller)
    boot::uart::puts("[3/5] Initializing GIC-400...\n");
    arch::gic::init();
    boot::uart::puts("      GIC configured\n");

    // 5. Initialize kernel subsystems
    boot::uart::puts("[4/5] Initializing kernel subsystems...\n");
    kernel::init();
    boot::uart::puts("      AI Scheduler: Ready\n");
    boot::uart::puts("      Fiber Scheduler: Ready\n");
    boot::uart::puts("      IPC Manager: Ready\n");

    // 6. Start kernel main loop
    boot::uart::puts("[5/5] Starting kernel...\n\n");
    kernel_main();
}

fn kernel_main() -> ! {
    use crate::kernel::{ai_scheduler, fibers, scheduler, ipc};
    use alloc::vec::Vec;

    boot::uart::puts("=== Z-Kernel 3.0 Running ===\n\n");

    // Get scheduler instances
    let ai_sched = ai_scheduler::get_scheduler();
    let fiber_sched = fibers::get_scheduler();
    
    // Create hybrid scheduler
    let mut hybrid = scheduler::HybridScheduler::new(ai_sched, fiber_sched);

    // Test: Create IPC channel between cores
    let ipc_mgr = ipc::get_manager();
    match ipc_mgr.create_channel(0, 1) {
        Ok(channel_id) => {
            boot::uart::puts("IPC channel created: ID = ");
            boot::uart::put_hex(channel_id as u64);
            boot::uart::puts("\n");
        }
        Err(e) => {
            boot::uart::puts("IPC channel creation failed: ");
            boot::uart::puts(e);
            boot::uart::puts("\n");
        }
    }

    // Test: Spawn fiber
    match fiber_sched.spawn(test_fiber, 10) {
        Ok(fiber_id) => {
            boot::uart::puts("Fiber spawned: ID = ");
            boot::uart::put_hex(fiber_id as u64);
            boot::uart::puts("\n");
        }
        Err(e) => {
            boot::uart::puts("Fiber spawn failed: ");
            boot::uart::puts(e);
            boot::uart::puts("\n");
        }
    }

    // Test: AI prediction
    let metrics = ai_sched.collect_metrics();
    let prediction = ai_sched.predict(metrics);
    boot::uart::puts("AI prediction confidence: ");
    boot::uart::put_hex((prediction.confidence * 100.0) as u64);
    boot::uart::puts("%\n\n");

    // Main scheduler loop
    
