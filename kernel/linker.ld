ENTRY(_start)

/* Higher-half kernel: everything except the boot stub is linked at KOFF + physical address.
   Physical load address (LMA) stays at 1 MiB (GRUB loads by p_paddr); the stub in .boot.* runs identity-mapped (VMA == LMA)
   until it has built the page tables, enabled long mode and jumped into the high half. */
KOFF = 0xFFFFFFFF80000000;

PHDRS
{
    boot     PT_LOAD    FLAGS((1 << 0) | (1 << 2)) ; /* r-x  low: multiboot header + stub */
    bootdata PT_LOAD    FLAGS((1 << 1) | (1 << 2)) ; /* rw-  low: boot page tables + early stack (no file contents) */
    text     PT_LOAD    FLAGS((1 << 0) | (1 << 2)) ; /* r-x  high */
    rodata   PT_LOAD    FLAGS((1 << 2)) ;            /* r--  high */
    data     PT_LOAD    FLAGS((1 << 1) | (1 << 2)) ; /* rw-  high */
}

SECTIONS
{
    . = 1M;

    .multiboot :
    {
        *(.multiboot)
    } :boot

    .boot.text :
    {
        *(.boot.text)
    } :boot

    .boot.rodata :
    {
        *(.boot.rodata)
    } :boot

    .boot.bss ALIGN(0x1000) (NOLOAD) :
    {
        *(.boot.bss)
    } :bootdata

    . = ALIGN(0x1000);
    _boot_end = .;

    . = KOFF + _boot_end;

    .text : AT(ADDR(.text) - KOFF)
    {
        *(.text .text.*)
    } :text
    . = ALIGN(0x1000);
    _text_end = .;

    .rodata ALIGN(0x1000) : AT(ADDR(.rodata) - KOFF)
    {
        *(.rodata .rodata.*)
        /* the GOT must live in the high half too: `call *slot(%rip)` from high code cannot reach a low slot (and the low map is gone) */
        *(.got .got.plt .igot .igot.plt)
    } :rodata
    . = ALIGN(0x1000);
    _rodata_end = .;

    .data ALIGN(0x1000) : AT(ADDR(.data) - KOFF)
    {
        *(.data .data.*)
    } :data

    .bss ALIGN(0x1000) (NOLOAD) : AT(ADDR(.bss) - KOFF)
    {
        *(COMMON)
        *(.bss .bss.*)
    } :data

    . = ALIGN(0x1000);
    _kernel_end = .;

    /DISCARD/ :
    {
        *(.note .note.*)
        *(.eh_frame)
        *(.eh_frame_hdr)
    }
}
