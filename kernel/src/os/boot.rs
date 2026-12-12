#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

core::arch::global_asm!(r#"
.section .text.boot, "ax"
.code32
.global _start
_start:
    cli
    mov esp, offset boot_stack_top
    mov esi, ebx                 # multiboot info ptr (kept in esi)

    # zero page tables
    mov edi, offset pml4
    xor eax, eax
    mov ecx, 3072
    rep stosd

    # PML4[0] -> PDPT, PDPT[0] -> PD, PD = 512 x 2MiB identity (first 1GiB)
    mov eax, offset pdpt
    or  eax, 3
    mov [pml4], eax
    mov eax, offset pd
    or  eax, 3
    mov [pdpt], eax
    mov edi, offset pd
    mov eax, 0x83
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
long_mode_entry:
    mov ax, 0x10
    mov ss, ax
    mov ds, ax
    mov es, ax
    mov fs, ax
    mov gs, ax
    mov rsp, offset boot_stack_top
    mov edi, esi
    call kernel_main
2:  hlt
    jmp 2b

.section .rodata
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

.section .bss
.align 4096
pml4: .skip 4096
pdpt: .skip 4096
pd:   .skip 4096
.align 16
boot_stack: .skip 16384
boot_stack_top:
"#);

