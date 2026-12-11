.section .text.boot
.global _boot_start
.code32

_boot_start:
    # Disable interrupts
    cli

    # Set up the stack
    mov $0x100000, %esp

    # Align the stack (16-byte alignment for call)
    and $-16, %esp

    # Push 0 as return address
    push $0

    # Clear registers
    xor %eax, %eax
    xor %ebx, %ebx
    xor %ecx, %ecx
    xor %edx, %edx
    xor %esi, %esi
    xor %edi, %edi
    xor %ebp, %ebp

    # Call kernel entry (multiboot compliant)
    # _start(magic, info)
    push $0        # multiboot info pointer
    push $0x36d4b033  # multiboot magic

    call _start

    # Halt if we return
    hlt
    jmp .
