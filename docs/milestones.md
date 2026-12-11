# OS Development Milestones

## Status Summary

| Milestone | Name | Status | Verification |
|-----------|------|--------|--------------|
| M0 | Workspace | ✓ Complete | Cargo build runs |
| M1 | Boot + Output | ✓ Complete | Serial output on QEMU |
| M2 | Exceptions | 🔄 In Progress | IDT loaded |
| M3 | Memory | 🔄 Planned | Frame allocator + paging |
| M4 | Time + Devices | 🔄 Planned | Timer and keyboard |
| M5 | Tasks | 🔄 Planned | Cooperative scheduling |
| M6 | Userspace | 🔄 Planned | Ring 3 + syscalls |
| M7 | Storage | 🔄 Planned | VirtIO + filesystem |

## M0: Workspace ✓

**Goal**: Set up build infrastructure and project structure.

**Completed**:
- [x] Cargo workspace (kernel + xtask)
- [x] x86_64-unknown-none target spec
- [x] Build scripts (run-qemu.sh)
- [x] .gitignore and license headers
- [x] README with architecture overview

**Testing**: `cargo build --package kernel` succeeds

**Commits**:
- Initial workspace scaffold

---

## M1: Boot + Output ✓

**Goal**: Boot into kernel and demonstrate output via serial/VGA.

**Completed**:
- [x] Bootloader crate integration
- [x] Serial port (UART 16550) at 0x3F8
- [x] VGA text mode (80x25) at 0xB8000
- [x] print! and println! macros
- [x] Panic handler with error details

**Testing**: 
```bash
./scripts/run-qemu.sh
# Expected: "=== RUST OS BOOT ===" on serial and VGA
```

**Safety**:
- Serial port initialized safely via bootloader
- VGA buffer accessed through volatile pointers
- No race conditions in single-threaded boot phase

**Commits**:
- Add serial (UART 16550) logging
- Add VGA text mode output
- Add panic handler

---

## M2: Exceptions

**Goal**: Implement IDT and handle CPU exceptions.

**To Implement**:
- [ ] Global Descriptor Table (GDT) with TSS
- [ ] Interrupt Descriptor Table (IDT)
- [ ] Breakpoint exception handler
- [ ] Double-fault with alternate stack
- [ ] Page-fault handler with error code printing

**Testing**:
- Breakpoint interrupt (`int 3`) should print and resume
- Double-fault should trigger and show stack frame
- Page faults should display address and error code

**Safety**:
- Interrupt handlers marked `extern "x86-interrupt"`
- Double-fault handler has separate IST stack
- No unwinding from exception handlers

---

## M3: Memory Management

**Goal**: Set up paging and heap allocation.

**To Implement**:
- [ ] Parse bootloader memory map
- [ ] Frame allocator (buddy or linked-list)
- [ ] Page table setup (identity or offset mapping)
- [ ] Heap allocator initialization
- [ ] Kernel heap bounds

**Testing**:
```
vec![1,2,3] should allocate and work
Physical memory pages should be tracked
```

**Safety**:
- Page table modifications use unsafe with invariant comments
- Heap allocator ensures no double-free
- Memory regions validated against bootloader map

---

## M4: Interrupts & Devices

**Goal**: Handle timer and keyboard.

**To Implement**:
- [ ] PIC (8259) initialization
- [ ] Timer (PIT) interrupt at IRQ0
- [ ] Keyboard (PS/2) interrupt at IRQ1
- [ ] Interrupt enable/disable
- [ ] Safe synchronization with Mutex

**Testing**:
```
Timer ticks should print every ~10ms
Key presses should echo to serial
```

**Safety**:
- Interrupts disabled during critical sections
- PICS guarded by spinlock
- No double-initialization

---

## M5: Tasks

**Goal**: Implement cooperative task scheduling.

**To Implement**:
- [ ] Task struct with state machine
- [ ] Task queue / scheduler
- [ ] Timer-driven context switch
- [ ] yield() primitive
- [ ] Spinlock synchronization

**Testing**:
```
Spawn 2 tasks printing alternately
Both should run and produce interleaved output
```

**Safety**:
- Task stacks allocated with guards
- No data races (spinlock protected)
- Preemption-safe state transitions

---

## M6: Userspace

**Goal**: Execute code in Ring 3.

**To Implement**:
- [ ] Userspace memory mapping
- [ ] Syscall entry point (sysret or iret)
- [ ] Init process creation
- [ ] Simple syscall: print (via serial)
- [ ] Privilege boundary enforcement

**Testing**:
```
Init process should print via syscall
CPL should be 3 in userspace
Privileged instruction should fault
```

**Safety**:
- Ring 3 code cannot access kernel memory
- Syscall transitions checked before execution
- Fault on illegal privilege operations

---

## M7: Storage

**Goal**: Filesystem and VirtIO block device.

**To Implement**:
- [ ] VirtIO block device driver
- [ ] Simple filesystem (FAT16 or ramfs)
- [ ] File descriptor table
- [ ] Syscalls: open, read, write, close
- [ ] Directory navigation

**Testing**:
```
Create ramdisk image with test files
Open, read, write via syscall
Verify data integrity
```

**Safety**:
- VirtIO queue access uses volatile
- File handle validation before operations
- Bounds checking on read/write

---

## M8: Stretch

If time permits:
- [ ] VirtIO network device
- [ ] UDP echo service
- [ ] or comprehensive documentation

---

## Verification Checklist

For each milestone, verify:
1. **Compilation**: `cargo build` succeeds, no warnings for unsafe
2. **QEMU**: `./scripts/run-qemu.sh` boots to login or demo
3. **Serial Output**: Expected messages appear in stdout
4. **Git History**: Clean commits per module
5. **Documentation**: Milestone docs updated with status

---

## Development Notes

- Use `serial_println!` for debug output during boot
- Unsafe blocks must have comments explaining invariants
- Prefer crates over inline implementations
- Each module has a corresponding test scenario
