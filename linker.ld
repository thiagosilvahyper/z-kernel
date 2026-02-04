/* Z-Kernel 3.0 Linker Script for AArch64 (Raspberry Pi 4) */

ENTRY(_start)

SECTIONS
{
    /* Kernel loads at 0x80000 on Raspberry Pi 4 */
    . = 0x80000;

    __kernel_start = .;

    /* Boot code */
    .text.boot : {
        KEEP(*(.text.boot))
    }

    /* Code */
    .text : {
        *(.text*)
    }

    /* Read-only data */
    .rodata : {
        *(.rodata*)
    }

    /* Data */
    .data : {
        *(.data*)
    }

    /* BSS (uninitialized data) */
    .bss (NOLOAD) : {
        __bss_start = .;
        *(.bss*)
        *(COMMON)
        __bss_end = .;
    }

    __kernel_end = .;

    /* Discard unnecessary sections */
    /DISCARD/ : {
        *(.comment)
        *(.gnu*)
        *(.note*)
        *(.eh_frame*)
    }
}
