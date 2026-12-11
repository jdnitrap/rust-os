ENTRY(_start)

PHDRS
{
    text    PT_LOAD    FLAGS((1 << 0) | (1 << 2)) ; /* execute + read */
    rodata  PT_LOAD    FLAGS((1 << 2)) ;            /* read only */
    data    PT_LOAD    FLAGS((1 << 1) | (1 << 2)) ; /* write + read */
}

SECTIONS
{
    . = 0xffffffff80000000;

    .multiboot : AT(ADDR(.multiboot) - 0xffffffff80000000)
    {
        *(.multiboot)
    } :text

    .text ALIGN(0x1000) : AT(ADDR(.text) - 0xffffffff80000000)
    {
        *(.text .text.*)
    } :text

    .rodata ALIGN(0x1000) : AT(ADDR(.rodata) - 0xffffffff80000000)
    {
        *(.rodata .rodata.*)
    } :rodata

    .data ALIGN(0x1000) : AT(ADDR(.data) - 0xffffffff80000000)
    {
        *(.data .data.*)
    } :data

    .bss ALIGN(0x1000) (NOLOAD) :
    {
        *(COMMON)
        *(.bss .bss.*)
    } :data

    /DISCARD/ :
    {
        *(.note .note.*)
        *(.eh_frame)
        *(.eh_frame_hdr)
    }
}
