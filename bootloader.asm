; Minimal x86 bootloader
; This bootloader loads a kernel from disk and executes it
; Compile with: nasm -f bin bootloader.asm -o bootloader.bin

[ORG 0x7C00]
[BITS 16]

start:
    ; Disable interrupts
    cli

    ; Clear screens and set video mode
    xor ax, ax
    mov ds, ax
    mov es, ax

    ; Set up minimal stack
    mov ss, ax
    mov sp, 0x7C00

    ; Load GDT
    lgdt [gdt_descriptor]

    ; Set PE bit in CR0
    mov eax, cr0
    or eax, 1
    mov cr0, eax

    ; Jump to 32-bit mode
    jmp 0x08:protected_mode

[BITS 32]
protected_mode:
    ; Set up 32-bit segment registers
    mov ax, 0x10
    mov ds, ax
    mov es, ax
    mov fs, ax
    mov gs, ax
    mov ss, ax

    ; Set up stack
    mov esp, 0x100000
    and esp, ~15

    ; Load kernel at 0x100000 (we assume it's already in memory for this test)
    ; In a real bootloader, we'd load from disk here

    ; Call kernel with multiboot parameters
    push 0           ; multiboot info
    push 0x2BADB002  ; multiboot magic
    call 0x100000

    ; Halt
    cli
    hlt
    jmp $

align 4
gdt:
    ; Null descriptor
    dq 0

    ; Code segment
    dq 0x00cf9a000000ffff

    ; Data segment
    dq 0x00cf92000000ffff

gdt_descriptor:
    dw $ - gdt - 1
    dd gdt

; Pad to 512 bytes
times 510 - ($ - start) db 0
dw 0xaa55
