# Rust OS — M2–M7 Implementation Guide

## Overview

This document outlines the implementation details for milestones M2 through M7 of Rust OS. Each milestone builds on the previous one and includes:
- **Code**: Actual kernel implementation
- **Testing**: QEMU verification steps
- **Commits**: Git history tracking progress

## M2 — Exception Handling ✓ Code Ready

### Status
Code structure complete; ready for compilation and testing.

### Files
- `kernel/src/arch/gdt.rs` — Global Descriptor Table + TSS
- `kernel/src/arch/idt.rs` — Interrupt Descriptor Table + handlers

### Implementation Details

#### GDT Setup
- Create TSS (Task State Segment) for double-fault handling
- Allocate separate IST stack for double-fault exceptions
- Load GDT via `load_gdt()` and set code/TSS selectors

#### IDT Setup
- Create IDT with 256 entries
- Set handlers for critical exceptions:
  - `#BP` (Breakpoint, 3)
  - `#DF` (Double-Fault, 8) → alternate IST stack
  - `#PF` (Page-Fault, 14) → read CR2 for faulting address
  - `#GP` (General-Protection, 13)
  - `#UD` (Invalid-Opcode, 6)
  - `#DE` (Divide-Error, 0)

#### Handler Pattern (x86-interrupt ABI)
```rust
extern "x86-interrupt" fn exception_handler(frame: InterruptStackFrame) {
    // Can safely access:
    // - frame.instruction_pointer (RIP)
    // - frame.stack_pointer (RSP)
    // - frame.code_segment (CS)
    // - frame.cpu_flags (RFLAGS)
}
```

### QEMU Verification (M2)

```bash
# Build
./scripts/run-qemu.sh

# Expected output
[M2] IDT loaded - exception handling active

# Test: Cause breakpoint
# (In future kernel: int 3 or add breakpoint in code)
```

### Expected Output
```
[M2] IDT loaded - exception handling active
[EXC] Breakpoint exception
  RIP: 0x...
  RSP: 0x...
```

---

## M3 — Memory Management ✓ Code Ready

### Status
Frame allocator and memory layout defined; paging stubs ready.

### Files
- `kernel/src/mm/frame.rs` — Physical frame allocation
- `kernel/src/mm/paging.rs` — Virtual address translation (stub)
- `kernel/src/mm/heap.rs` — Heap allocator (stub)
- `kernel/src/allocator.rs` — Global allocator implementation

### Implementation Details

#### Frame Allocator
- Bump allocator: Track next free frame from bootloader memory map
- Skip frame 0 (NULL) to catch null pointer dereferences
- Provide: `allocate_frame()` → `Option<Frame>`
- Each frame = 4096 bytes (4KB page)

#### Paging (Future)
- Use `OffsetPageTable` with bootloader-provided physical memory offset
- Identity map kernel code (1:1 virtual→physical)
- Higher-half kernel (optional, more complex)

#### Heap Allocator
- Current: Simple bump allocator in fixed 64KB region
- Future: Linked-list or slab allocator for efficiency
- Provide `Box<T>` and `Vec<T>` via `GlobalAlloc`

### QEMU Verification (M3)

```bash
# Build
./scripts/run-qemu.sh

# Expected output
[M3] Frame allocator initialized (N frames available)
[M3] Heap allocator ready

# Test: Create Vec in kernel
let mut vec = Vec::new();
vec.push(42);
println!("Vec: {:?}", vec);  // Should work!
```

### Expected Output
```
[M3] Frame allocator initialized (256 frames available)
[M3] Heap allocator ready
Vec: [42]
```

---

## M4 — Interrupts & Input Devices ✓ Code Ready

### Status
PIC initialization complete; IRQ handlers stubbed.

### Files
- `kernel/src/interrupt/pic.rs` — 8259 PIC setup
- `kernel/src/arch/idt.rs` — Timer and keyboard handlers (IRQ 0 & 1)

### Implementation Details

#### PIC (8259 Programmable Interrupt Controller)
- Initialize primary + secondary PICs
- Remap IRQs 0-15 to vectors 32-47 (avoid CPU exceptions 0-31)
  - IRQ 0 (Timer) → vector 32
  - IRQ 1 (Keyboard) → vector 33
  - etc.
- Send End-Of-Interrupt (EOI) to acknowledge IRQ handling

#### Timer (IRQ 0 / PIT)
- Read PIT counter at port 0x40
- Interrupt every ~10ms (100 Hz default)
- Handler: Increment tick counter, reschedule tasks

#### Keyboard (IRQ 1 / PS/2)
- Read scan code from port 0x60
- Decode into keys (using pc-keyboard crate)
- Handler: Echo character to serial, store in buffer

### Code Pattern
```rust
extern "x86-interrupt" fn timer_handler(frame: InterruptStackFrame) {
    crate::task::on_timer_tick();
    unsafe { 
        PICS.lock().notify_end_of_interrupt(32); 
    }
}
```

### QEMU Verification (M4)

```bash
# Build
./scripts/run-qemu.sh

# Expected output
[M4] 8259 PIC initialized
     IRQ 0-7 -> vectors 32-39
     IRQ 8-15 -> vectors 40-47

# Test: Type in QEMU console
# Should see characters echoed via keyboard handler
```

### Expected Output
```
[M4] 8259 PIC initialized
Type: hello
Received: h e l l o
```

---

## M5 — Task Scheduling ✓ Code Ready (Stubs)

### Status
Task struct and scheduler framework defined; context switching stub.

### Files
- `kernel/src/task/mod.rs` — Task manager and scheduler

### Implementation Details

#### Task Model
```rust
pub enum TaskState {
    Ready,      // Waiting to run
    Running,    // Currently executing
    Blocked,    // Waiting on I/O
    Dead,       // Finished
}

pub struct Task {
    id: u32,
    state: TaskState,
    // rsp: u64,  // Stack pointer (for context save)
    // rax..r15: u64,  // Registers (for context restore)
}
```

#### Scheduler (Cooperative)
1. Maintain queue of Ready tasks
2. On timer interrupt: call `task::on_timer_tick()`
3. Round-robin: Run each task in turn, return to Ready queue after slice
4. Yield points: Can explicitly yield in task code

#### Context Switching
- Save current task's registers (RAX, RBX, RCX, etc., RSP, RIP)
- Load next task's registers
- Update CR3 (page table pointer) if memory spaces differ
- Use `iret` or `jmp` to resume task

### QEMU Verification (M5)

```bash
# In kernel, spawn 2 tasks:
task::spawn(task_a);  // Task A: print "A" in loop
task::spawn(task_b);  // Task B: print "B" in loop

# Expected: Interleaved output
# ABABAB... (cooperative round-robin)
```

### Expected Output
```
Task A
Task B
Task A
Task B
...
```

---

## M6 — Userspace & Syscalls ✓ Code Ready (Stubs)

### Status
Ring 3 transition framework and syscall dispatcher defined.

### Files
- `kernel/src/syscall/mod.rs` — Syscall handler
- Future: `kernel/src/task/elf.rs` — ELF binary loading

### Implementation Details

#### User Mode (Ring 3)
- Create separate segment descriptors for user code/data
- Load code segment with CPL=3 (ring 3)
- When jumping to user code: stack pointer from TSS.rsp0
- Guard with ring boundary: kernel↔user transitions only via syscalls

#### Syscall Entry (ABI)
```
RAX = syscall number
RDI, RSI, RDX, R10, R8, R9 = arguments 1-6
Return: RAX = result (or error if negative)
```

#### Syscall Handlers
1. `SYSCALL_PRINT` (1) — Print to kernel serial log
2. `SYSCALL_READ` (2) — Read file (M7)
3. `SYSCALL_WRITE` (3) — Write file (M7)
4. `SYSCALL_OPEN` (4) — Open file (M7)
5. `SYSCALL_CLOSE` (5) — Close file (M7)

#### Init Process
1. Load init binary from filesystem (ramfs or FAT)
2. Set up memory space (page tables)
3. Jump to user entry point
4. Init runs: prints "Hello from userspace!" via syscall

### QEMU Verification (M6)

```bash
# Kernel spawns init process
# Init calls syscall PRINT with "Hello from ring 3"

# Expected output
Hello from ring 3
```

### Expected Output
```
[M6] Userspace initialized
     Init process running (Ring 3)
Hello from ring 3
```

---

## M7 — Storage & Filesystem ✓ Code Ready (Stubs)

### Status
VirtIO-blk stub and simple filesystem framework defined.

### Files
- `kernel/src/fs/mod.rs` — VFS abstractions
- `kernel/src/driver/virtio.rs` — VirtIO bus
- Future: `kernel/src/fs/fat.rs` — FAT filesystem

### Implementation Details

#### VirtIO Block Device
- Probe PCI for VirtIO devices (device type 0x2)
- Initialize virtqueue (command ring)
- Request: LBA (sector), operation (read/write), buffer
- Wait for completion interrupt

#### Simple Filesystem
Two options:

**Option A: Ramfs (In-Memory)**
- Load pre-built filesystem image at boot
- File data in kernel memory
- Simple: No I/O overhead
- Drawback: Resets on reboot

**Option B: FAT16 on VirtIO-blk**
- Read FAT from block device
- Directory traversal
- Allocate clusters dynamically
- Persistent across reboots

#### Filesystem Syscalls
```rust
open(path: &str) → fd: u32              // Returns file descriptor
read(fd: u32, buf: &mut [u8]) → len     // Returns bytes read
write(fd: u32, data: &[u8]) → len       // Returns bytes written
close(fd: u32)                          // Close file
```

### QEMU Verification (M7)

```bash
# Create test disk image
dd if=/dev/zero of=disk.img bs=512 count=4096

# Run QEMU with block device
qemu-system-x86_64 -drive format=raw,file=disk.img \
                   -kernel kernel-binary \
                   ...

# In kernel: Mount filesystem, open/read file
# In init: Read file via syscall, print contents
```

### Expected Output
```
[M7] VirtIO-blk device found
[M7] FAT16 filesystem mounted
[M7] Root directory: 2 files
     - boot.txt
     - data.bin
Init: Reading boot.txt...
boot.txt contents: Hello, persistent storage!
```

---

## Testing & Verification Checklist

### Per Milestone
- [ ] Code compiles without warnings
- [ ] QEMU boots with `-kernel` flag
- [ ] Serial output shows milestone marker (e.g., `[M2]`)
- [ ] Specific behavior verified (exception, task switch, etc.)
- [ ] No panics unless intentional

### Test Script
```bash
#!/bin/bash
set -e

cd /home/John/Sync Obsidian/RustOS/rust-os

# Build
nix-shell shell.nix --run "cargo build --package kernel --target x86_64-unknown-none --release"

# Run with timeout, capture output
timeout 5 qemu-system-x86_64 \
    -kernel target/x86_64-unknown-none/release/kernel \
    -serial stdio \
    -m 256 \
    -nographic \
    > output.log 2>&1 || true

# Verify milestone marker
if grep -q "\[M2\]" output.log; then
    echo "✓ M2 verified"
fi
```

### Debugging
```bash
# If QEMU output is empty:
# 1. Check kernel binary exists
file target/x86_64-unknown-none/release/kernel

# 2. Run with debug output
qemu-system-x86_64 ... -d cpu_reset,int -D qemu.log

# 3. Use GDB (see BUILD.md)
```

---

## Expected Total Development Time

| Milestone | Complexity | Time |
|-----------|-----------|------|
| M2 | Low | 2-3 hrs |
| M3 | Medium | 3-4 hrs |
| M4 | Medium | 3-4 hrs |
| M5 | High | 4-6 hrs |
| M6 | High | 6-8 hrs |
| M7 | Very High | 8-12 hrs |
| **Total** | | **26-37 hrs** |

---

## References

- **Intel x86-64 Manual**: Vol. 3 (System Programming)
  - Section 5: Protected-Mode Memory Management
  - Section 6: Interrupt & Exception Handling
- **OSDev Wiki**: https://wiki.osdev.org/
  - Interrupts
  - Memory Protection
  - FAT Filesystem
- **x86_64 crate**: https://docs.rs/x86_64/latest/
- **bootloader crate**: https://docs.rs/bootloader/

---

**Next Step**: Build M1 and verify serial output, then proceed through M2–M7 in order.
