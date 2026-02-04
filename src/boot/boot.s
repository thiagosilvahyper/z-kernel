//! Z-Kernel 3.0 - Boot Assembly (AArch64)
//! 
//! Raspberry Pi 4 boot sequence

.section ".text.boot"

.global _start

// Entry point - called by firmware
_start:
    // Check which core we are
    mrs     x1, mpidr_el1
    and     x1, x1, #3          // Core ID in x1
    cbz     x1, core0_init      // Core 0 continues, others wait
    
    // Cores 1-3: park in WFI loop
core_park:
    wfi
    b       core_park

core0_init:
    // We are core 0 - do initialization

    // 1. Set stack pointer (grows downward)
    ldr     x1, =_start
    mov     sp, x1

    // 2. Clear BSS section (uninitialized data)
    ldr     x1, =__bss_start
    ldr     x2, =__bss_end
clear_bss:
    cmp     x1, x2
    b.ge    clear_bss_done
    str     xzr, [x1], #8       // Write 0, increment by 8
    b       clear_bss

clear_bss_done:

    // 3. Set up exception vector table
    ldr     x1, =exception_vector_table
    msr     vbar_el1, x1

    // 4. Disable all interrupts
    msr     daifset, #0xF

    // 5. Configure system control
    mrs     x1, sctlr_el1
    // Disable alignment checking
    bic     x1, x1, #(1 << 3)   // SA0
    bic     x1, x1, #(1 << 4)   // SA
    // Enable instruction cache
    orr     x1, x1, #(1 << 12)  // I
    msr     sctlr_el1, x1
    isb

    // 6. Jump to Rust _start function
    bl      _start

    // Never reached
    b       core_park

// Exception vector table (16 entries, 0x80 bytes each)
.balign 0x800
exception_vector_table:
    
    // Current EL with SP0
    .balign 0x80
    b       exception_handler_sync
    .balign 0x80
    b       exception_handler_irq
    .balign 0x80
    b       exception_handler_fiq
    .balign 0x80
    b       exception_handler_serror

    // Current EL with SPx
    .balign 0x80
    b       exception_handler_sync
    .balign 0x80
    b       exception_handler_irq
    .balign 0x80
    b       exception_handler_fiq
    .balign 0x80
    b       exception_handler_serror

    // Lower EL using AArch64
    .balign 0x80
    b       exception_handler_sync
    .balign 0x80
    b       exception_handler_irq
    .balign 0x80
    b       exception_handler_fiq
    .balign 0x80
    b       exception_handler_serror

    // Lower EL using AArch32
    .balign 0x80
    b       exception_handler_sync
    .balign 0x80
    b       exception_handler_irq
    .balign 0x80
    b       exception_handler_fiq
    .balign 0x80
    b       exception_handler_serror

// Exception handlers (placeholders)
exception_handler_sync:
    wfi
    b       exception_handler_sync

exception_handler_irq:
    wfi
    b       exception_handler_irq

exception_handler_fiq:
    wfi
    b       exception_handler_fiq

exception_handler_serror:
    wfi
    b       exception_handler_serror
