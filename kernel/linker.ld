ENTRY(_start)

PHDRS
{
    text    PT_LOAD    FLAGS((1 << 0) | (1 << 2)) ; /* execute + read */
    rodata  PT_LOAD    FLAGS((1 << 2)) ;            /* read only */
    data    PT_LOAD    FLAGS((1 << 1) | (1 << 2)) ; /* write + read */
}

SECTIONS
{
    . = 1M;

    .multiboot :
    {
        *(.multiboot)
    } :text

    .text ALIGN(0x1000) :
    {
        *(.text .text.*)
    } :text
    _text_end = .;

    .rodata ALIGN(0x1000) :
    {
        *(.rodata .rodata.*)
    } :rodata
    _rodata_end = .;

    .data ALIGN(0x1000) :
    {
        *(.data .data.*)
    } :data

    .bss ALIGN(0x1000) (NOLOAD) :
    {
        *(COMMON)
        *(.bss .bss.*)
    } :data

    _kernel_end = .;

    /DISCARD/ :
    {
        *(.note .note.*)
        *(.eh_frame)
        *(.eh_frame_hdr)
    }
}
