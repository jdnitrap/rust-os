# Code review — empty QEMU serial (2026-12-11)

Evidence: vault `bootimage-kernel.bin` (~97K) exists; QEMU starts; **0 serial bytes** with `-serial stdio -display none` and with `-nographic`.

## Serial path (looks structurally fine)
- `serial.rs`: `uart_16550` on **0x3F8**, `lazy_static` + `spin::Mutex`, standard blog_os shape.
- `vga::print` dual-writes VGA then `serial::print_serial` — `println!` should hit COM1.
- QEMU wiring in `scripts/run-qemu.sh` / bootimage metadata: `-serial stdio` is the right match for 0x3F8.

So “UART driver is nonsense” is a weak first hypothesis.

## More likely: never reach a successful `println!`
`serial::init()` / `vga::init()` only lock (no test write). First real serial output is later:

`init()` order: serial → vga → **`arch::init_gdt()`** (load GDT + `CS::set_reg` + TSS **then** println) → mm → allocator → IDT → PIC → task → syscall → fs → driver → **enable interrupts** → println → then `kernel_main` banner.

Any fault in GDT/TSS reload, IDT, paging/frame walk, or early IRQ before the first `println!` yields **exactly** empty serial. Banner strings can still exist in the ELF (compiled in) while never executing.

## What Claude should do (when briefed)
1. **Minimal proof path** — temporary `kernel_main`: `serial::init(); serial_println!("RUST OS v0.1.0"); loop { hlt }`. No GDT/mm/IDT/PIC. Rebuild bootimage; QEMU serial. Proves UART + entry.
2. If that works, re-add init one step at a time until serial dies — that’s the real bug.
3. Optional: write one raw byte to 0x3F8 before any locks/GDT.
4. Keep work in **vault** tree (`…/RustOS/rust-os`), not only `/tmp/rust-os-build`.
5. Do not treat registry JSON patches as the product; pin bootloader 0.9 and document any required patch in-repo.

## Honesty
Infra is **not** “production-ready.” Bootimage build works; **serial proof does not.**

## John capture `/tmp/rust-os-nographic.txt` (2026-12-11 08:48)
Repeating loop, no kernel text:
`SeaBIOS` → `Booting from Hard Disk...` → `Booting (first stage)...` → `Booting (second stage)..` → screen clear → `SeaBIOS` again.
**Conclusion:** triple-fault/reset at bootloader second-stage → kernel handoff. Not a “serial driver forgot a register” issue until handoff works.
