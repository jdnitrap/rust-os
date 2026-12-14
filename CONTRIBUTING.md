# Contributing to Rust OS

## Development Setup

### Quick Setup (Recommended)

```bash
# Clone the repository
git clone /home/John/github-projects/rustos/rust-os-build
cd rust-os

# Install Rust with target support
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
rustup default nightly
rustup target add x86_64-unknown-none
rustup component add llvm-tools-preview

# Install QEMU
# Ubuntu/Debian:
sudo apt-get install qemu-system-x86

# macOS:
brew install qemu

# Then build and run
./scripts/run-qemu.sh
```

### Nix Alternative

```bash
# If you have Nix installed with flakes enabled
nix develop

# Or using legacy shell.nix
nix-shell

# Then
cargo build --package kernel --target x86_64-unknown-none --release
./scripts/run-qemu.sh
```

## Project Structure

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for the full design.

```
kernel/src/
├── main.rs              # Kernel entry & initialization
├── serial.rs            # UART logging
├── vga.rs               # VGA output
├── arch/                # x86_64 specific
├── mm/                  # Memory management
├── interrupt/           # Exception & interrupt handling
├── task/                # Task scheduler
├── syscall/             # System call interface
├── fs/                  # Filesystem
└── driver/              # Device drivers
```

## Development Workflow

### 1. Pick a Milestone

See [docs/milestones.md](docs/milestones.md) for current status.

```bash
# Check current status
cat docs/milestones.md

# Pick next incomplete milestone (e.g., M2 Exceptions)
```

### 2. Create a Feature Branch

```bash
git checkout -b feature/m2-exceptions
```

### 3. Implement & Test

```bash
# Make changes to kernel/src/...

# Check for errors
cargo check --package kernel --target x86_64-unknown-none

# Build release binary
cargo build --package kernel --target x86_64-unknown-none --release

# Test in QEMU
./scripts/run-qemu.sh

# If it works:
git add -A
git commit -m "M2: Add exception handling

- IDT setup and loading
- Breakpoint handler
- Double-fault handler with separate stack
- Page fault detection

Verified with QEMU serial output."
```

### 4. Update Documentation

```bash
# Update relevant milestone in docs/milestones.md
# Update docs/ARCHITECTURE.md if design changes
# Update README.md if necessary

git add docs/
git commit -m "docs: Update milestone M2 status"
```

## Code Style

### Safety First

Every unsafe block must have a comment explaining why it's safe:

```rust
// SAFETY: We know the frame allocator has been initialized
// and frame is valid because it came from our allocator.
unsafe { 
    free_frame(frame);
}
```

### Documentation

- Explain the **why**, not the what (code explains what)
- Use references to OS concepts: TLB, context switch, syscall ABI, etc.
- Link to external resources: wiki.osdev.org, x86_64 spec sections

```rust
// Context switch requires atomicity: we disable interrupts,
// save registers, load new page tables (invalidates TLB),
// then restore registers and re-enable interrupts.
fn context_switch(old_task: &Task, new_task: &Task) {
    unsafe {
        disable_interrupts();
        // ... implementation
        enable_interrupts();
    }
}
```

### Dependencies

Prefer established crates:
- **x86_64**: CPU abstractions (registers, paging, etc.)
- **bootloader**: Boot protocol
- **uart_16550**: Serial driver
- **spin**: Spinlock
- **lazy_static**: Static initialization
- **volatile**: MMIO access

Avoid:
- Large frameworks (not appropriate for bare-metal)
- Dependencies without safety docs
- Unnecessary abstractions

## Testing

### QEMU Serial Output

Verify each milestone via QEMU output:

```bash
./scripts/run-qemu.sh > output.log 2>&1
# Kill with Ctrl+C
grep "Kernel initialized" output.log
```

### Manual Verification

For interactive testing:
```bash
# Leave QEMU running
./scripts/run-qemu.sh

# In another terminal, test specific behavior
# (e.g., keypresses for keyboard handler, breakpoint etc.)
```

### Expected Output by Milestone

**M0**: Builds successfully
**M1**: Prints greeting to serial
**M2**: Shows "IDT initialized"
**M3**: Shows "Heap allocator initialized"
**M4**: Responds to keyboard input / timer ticks
**M5**: Multiple tasks print interleaved
**M6**: Userspace process output via syscall
**M7**: File read succeeds

## Debugging

### Serial Console

```bash
# View raw serial output
./scripts/run-qemu.sh

# Save to file for analysis
./scripts/run-qemu.sh | tee kernel.log

# Search for errors
grep -i panic kernel.log
```

### GDB Debugging

```bash
# Terminal 1: QEMU in GDB server mode
qemu-system-x86_64 \
  -kernel target/x86_64-unknown-none/release/kernel \
  -serial stdio \
  -m 256 \
  -gdb tcp::1234 \
  -S

# Terminal 2: GDB client
gdb -ex "target remote :1234" target/x86_64-unknown-none/release/kernel

# In GDB:
(gdb) file target/x86_64-unknown-none/release/kernel
(gdb) target remote :1234
(gdb) break kernel_main
(gdb) continue
(gdb) print/x $rax
```

### Debugging Panics

If kernel panics:

1. Find the panic location in serial output
2. Open source file and line number
3. Check conditions leading to panic
4. Add debug output before the panic:

```rust
println!("[DEBUG] About to panic, state: {:?}", state);
panic!("Description");
```

## Common Issues

### Build Fails: "can't find crate for `core`"

**Solution**: Install x86_64-unknown-none target
```bash
rustup target add x86_64-unknown-none --toolchain nightly
```

### QEMU Doesn't Start

**Solution**: Verify binary exists and is executable
```bash
ls -lh target/x86_64-unknown-none/release/kernel
file target/x86_64-unknown-none/release/kernel
```

### Serial Output Empty

**Solution**: Verify `-serial stdio` is used in QEMU and kernel boots far enough to initialize serial

## Review Checklist

Before committing:

- [ ] `cargo check --package kernel --target x86_64-unknown-none` passes
- [ ] `./scripts/run-qemu.sh` boots (or expected to for milestone)
- [ ] All unsafe blocks have comments
- [ ] No new compiler warnings
- [ ] Code follows module structure
- [ ] Commit message references milestone
- [ ] Docs updated if needed

## Merge Request Process

1. Push branch to origin
2. Create pull/merge request against main
3. Ensure all checks pass
4. Squash commits if needed for clean history
5. Merge once approved

(Note: Currently local development; will follow these once remote created)

## Roadmap

See [docs/ROADMAP.md](docs/ROADMAP.md) for 5-phase development plan:

- **Phase 1** (now): M0-M7 teaching kernel
- **Phase 2**: Multi-process, shell, utilities
- **Phase 3**: Networking (TCP/IP)
- **Phase 4**: Hardening & multi-core
- **Phase 5**: Extended userland

## Questions?

Refer to:
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — Design decisions
- [docs/milestones.md](docs/milestones.md) — Per-milestone details
- [BUILD.md](BUILD.md) — Build troubleshooting

---

**Happy hacking!** This is a learning project. Code quality and understanding matter more than speed.
