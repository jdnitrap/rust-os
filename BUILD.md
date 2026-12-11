# Rust OS — Build Guide

## Prerequisites

### Required
- **Rust** (nightly): For x86_64 bare-metal kernel compilation
- **Cargo**: Rust package manager (included with Rust)
- **QEMU**: x86_64 emulator for testing
- **Git**: Version control

### Optional
- **GDB**: Debugging support
- **Nix/Flakes**: Reproducible development environment

## Installation

### Option 1: Direct Rustup Installation (Recommended)

```bash
# Download and install Rust toolchain (nightly)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Or if you already have rustup
rustup update nightly
rustup default nightly

# Install x86_64 bare-metal target
rustup target add x86_64-unknown-none --toolchain nightly

# Install other useful targets (optional)
rustup component add llvm-tools-preview rust-src
```

### Option 2: Nix Flake Development Shell

```bash
# Enter development environment with all dependencies
nix develop

# Or using legacy shell.nix
nix-shell
```

### Option 3: Docker

```dockerfile
FROM rust:latest

RUN rustup default nightly && \
    rustup target add x86_64-unknown-none && \
    rustup component add llvm-tools-preview && \
    apt-get update && \
    apt-get install -y qemu-system-x86 gdb
    
WORKDIR /rust-os
COPY . .
```

## Building

### Full Build (Recommended)

```bash
# Using the build script
./scripts/run-qemu.sh

# Or manually
cargo build --package kernel --target x86_64-unknown-none --release
```

### Build with Logging

```bash
# Enable debug output
RUST_LOG=debug ./scripts/run-qemu.sh
```

### Check Without Building

```bash
cargo check --package kernel --target x86_64-unknown-none
```

## Running in QEMU

### Basic Run

```bash
qemu-system-x86_64 \
  -kernel target/x86_64-unknown-none/release/kernel \
  -serial stdio \
  -m 256 \
  -nographic
```

### With GDB Debugging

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
```

### With KVM Acceleration

```bash
qemu-system-x86_64 \
  -kernel target/x86_64-unknown-none/release/kernel \
  -serial stdio \
  -m 256 \
  -enable-kvm \
  -cpu host
```

## Troubleshooting

### "can't find crate for `core`"

**Solution**: Ensure the x86_64-unknown-none target is installed:
```bash
rustup target add x86_64-unknown-none --toolchain nightly
rustup update nightly
```

### "QEMU command not found"

**Solution**: Install QEMU:
```bash
# Ubuntu/Debian
sudo apt-get install qemu-system-x86

# macOS
brew install qemu

# Nix
nix-shell -p qemu
```

### Build succeeds but QEMU won't boot

1. Check kernel binary exists:
   ```bash
   ls -lah target/x86_64-unknown-none/release/kernel
   ```

2. Verify bootloader compatibility:
   ```bash
   file target/x86_64-unknown-none/release/kernel
   ```

3. Check for linking errors:
   ```bash
   cargo build --release 2>&1 | grep -i "undefined\|cannot find"
   ```

### Serial output not appearing

1. Ensure `-serial stdio` flag is used in QEMU
2. Check that serial::init() is called early in kernel_main
3. Try redirecting output:
   ```bash
   ./scripts/run-qemu.sh > kernel.log 2>&1
   ```

## Development Workflow

### 1. Make Changes

```bash
# Edit kernel source
vi kernel/src/xxx.rs
```

### 2. Quick Check

```bash
cargo check --package kernel --target x86_64-unknown-none
```

### 3. Test in QEMU

```bash
./scripts/run-qemu.sh
```

### 4. Commit Progress

```bash
git add -A
git commit -m "M2: Add exception handling support"
```

## Build Targets

| Target | Purpose | Command |
|--------|---------|---------|
| `x86_64-unknown-none` | Bare-metal kernel | `cargo build --target x86_64-unknown-none` |
| `x86_64-unknown-linux-gnu` | Host tools / utilities | `cargo build --target x86_64-unknown-linux-gnu` |

## Optimization

### Release Build

```bash
cargo build --package kernel --target x86_64-unknown-none --release
```

Build output: `target/x86_64-unknown-none/release/kernel`

### Debug Build

```bash
cargo build --package kernel --target x86_64-unknown-none
```

Build output: `target/x86_64-unknown-none/debug/kernel`

**Note**: Release builds are smaller and recommended for QEMU testing.

## Continuous Integration

The build system is designed to work in CI environments:

```bash
#!/bin/bash
set -e

# Check formatting
cargo fmt --check --package kernel

# Check for warnings
cargo clippy --package kernel --target x86_64-unknown-none

# Build release binary
cargo build --package kernel --target x86_64-unknown-none --release

# Run in QEMU with timeout
timeout 10 qemu-system-x86_64 \
  -kernel target/x86_64-unknown-none/release/kernel \
  -serial stdio \
  -m 256 \
  -nographic || echo "Kernel ran or timed out as expected"
```

## Cross-Compilation

Building for x86_64 on non-x86_64 architecture:

```bash
# Install cross tool
cargo install cross

# Build with cross
cross build --package kernel --target x86_64-unknown-none --release
```

## Performance Profiling

### Compile Time Analysis

```bash
cargo build --package kernel --target x86_64-unknown-none --release -Z time-passes
```

### Runtime Performance

QEMU supports performance analysis:

```bash
qemu-system-x86_64 \
  -kernel target/x86_64-unknown-none/release/kernel \
  -d cpu_reset,cpu_unassigned \
  -serial stdio \
  -m 256
```

## Clean Build

```bash
# Remove build artifacts
cargo clean

# Clean specific package
cargo clean --package kernel

# Remove all temporary files
rm -rf target/ *.iso *.img
```

---

**Next Steps**: After building successfully, see [docs/ROADMAP.md](docs/ROADMAP.md) for development plan and [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for design details.
