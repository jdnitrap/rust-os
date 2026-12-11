#!/bin/bash

set -e

SCRIPT_DIR="$( cd "$( dirname "${BASH_SOURCE[0]}" )" && pwd )"
PROJECT_ROOT="$SCRIPT_DIR/.."

cd "$PROJECT_ROOT"

echo "=== Building Teaching Rust OS ==="

# Build bootloader and kernel
cargo build --package kernel --target x86_64-unknown-none --release

echo "Build complete!"

# Check if QEMU is available
if ! command -v qemu-system-x86_64 &> /dev/null; then
    echo "QEMU x86_64 not found. Install with: sudo apt-get install qemu-system-x86"
    exit 1
fi

echo "=== Launching QEMU ==="

# Create disk directory if needed
mkdir -p target/disk

# Run QEMU with the kernel
qemu-system-x86_64 \
    -kernel target/x86_64-unknown-none/release/kernel \
    -serial stdio \
    -m 256 \
    -d cpu_reset \
    -nographic

echo "QEMU exited"
