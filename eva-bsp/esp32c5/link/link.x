MEMORY
{
    RAM (rwx): ORIGIN = 0x40800000, LENGTH = 0x4085E5A0 - 0x40800000
    ROM (rx): ORIGIN =   0x42000000 + 0x20, LENGTH = 0x1000000 - 0x20
}

EXTERN(__eva_default_init);
PROVIDE(_init = __eva_default_init);
EXTERN(__eva_default_fini);
PROVIDE(_fini = __eva_default_fini);

ENTRY(Entry)
SECTIONS
{
    /* The app descriptor must be first in flash */
    .rodata : ALIGN(4)
    {
        KEEP(*(.flash.appdesc));
        *(.rodata .rodata.* .srodata .srodata.*);
        . = ALIGN(4);
    } > ROM

    .text_gap (NOLOAD) :
    {
        . = ALIGN(0x10000) + 0x20;
    } > ROM

    .text : ALIGN(4)
    {
        . = ALIGN(64);
        KEEP(*(.text.ctx_switch));
        *(.text .text.*);
    } > ROM

    .data : ALIGN(4)
    {
        _data_start = .;
        *(.data .data.*);
        *(.sdata .sdata.* .sdata2 .sdata2.*);
        . = ALIGN(4);
    } > RAM

    /* Zeroed by the startup code */
    .bss (NOLOAD) : ALIGN(4)
    {
        __sbss = .;
        *(.sbss .sbss.*);
        *(.bss .bss.* COMMON);
        . = ALIGN(4);
        __ebss = .;
    } > RAM

    _stack_size = 1K;

    .heap (NOLOAD) : ALIGN(4)
    {
        __heap_start = .;
        . += ORIGIN(RAM) + LENGTH(RAM) - __heap_start - _stack_size;
        __heap_end = .;
        . = ALIGN(4);
    } > RAM
}

__global_pointer$ = __sbss;
__stack_start = ORIGIN(RAM) + LENGTH(RAM);