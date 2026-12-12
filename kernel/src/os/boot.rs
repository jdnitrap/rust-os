#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

core::arch::global_asm!(r#"
.section .boot.text, "ax"
.code32
.global _start
_start:
    cli
    mov esp, offset boot_stack_top
    mov esi, ebx                 # multiboot info ptr (kept in esi)

    # zero the four boot page tables (contiguous): pml4, pdpt, pdpt_hh, pd
    mov edi, offset pml4
    xor eax, eax
    mov ecx, 4096
    rep stosd

    # Identity map (needed only until the kernel has its direct map): PML4[0] -> PDPT[0] -> PD
    # Higher half: PML4[511] -> PDPT_HH[510] -> the SAME PD  => virtual 0xFFFFFFFF80000000 + x == physical x (first 1 GiB)
    mov eax, offset pdpt
    or  eax, 3
    mov [pml4], eax
    mov eax, offset pd
    or  eax, 3
    mov [pdpt], eax
    mov eax, offset pdpt_hh
    or  eax, 3
    mov [pml4 + 511*8], eax
    mov eax, offset pd
    or  eax, 3
    mov [pdpt_hh + 510*8], eax
    mov edi, offset pd
    mov eax, 0x83                # P | W | PS
    mov ecx, 512
1:  mov [edi], eax
    add eax, 0x200000
    add edi, 8
    loop 1b

    mov eax, offset pml4
    mov cr3, eax
    mov eax, cr4
    or  eax, 0x20                # PAE
    mov cr4, eax
    mov ecx, 0xC0000080          # EFER
    rdmsr
    or  eax, 0x900               # LME + NXE (no-execute pages)
    wrmsr
    mov eax, cr0
    or  eax, 0x80000000          # PG
    mov cr0, eax

    lgdt [gdt64_ptr]
    ljmp 0x08, offset long_mode_entry

.code64
long_mode_entry:                 # still at the low (identity-mapped) addresses
    mov ax, 0x10
    mov ss, ax
    mov ds, ax
    mov es, ax
    mov fs, ax
    mov gs, ax
    mov edi, esi                 # multiboot info pointer (physical, zero-extended) -> first argument
    movabs rax, offset higher_half
    jmp rax                      # leave the identity map behind: from here on we run at 0xFFFFFFFF80100000+

.section .text, "ax"
.code64
higher_half:
    lea rsp, [rip + kernel_stack_top]
    call kernel_main
2:  hlt
    jmp 2b

.section .boot.rodata, "a"
.align 8
gdt64:
    .quad 0
    .quad 0x00209A0000000000     # 0x08 code64
    .quad 0x0000920000000000     # 0x10 data
gdt64_end:
gdt64_ptr:
    .word gdt64_end - gdt64 - 1
    .long gdt64
    .long 0

.section .boot.bss, "aw", @nobits
.align 4096
pml4:    .skip 4096
pdpt:    .skip 4096
pdpt_hh: .skip 4096
pd:      .skip 4096
.align 16
boot_stack: .skip 4096
boot_stack_top:

.section .bss, "aw", @nobits
.align 16
kernel_stack: .skip 16384
kernel_stack_top:
"#);

