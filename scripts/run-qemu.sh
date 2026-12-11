#!/bin/bash
# Bootloader 0.9 needs a bootimage disk, not qemu -kernel on the ELF.
set -euo pipefail

SCRIPT_DIR="$( cd "$( dirname "${BASH_SOURCE[0]}" )" && pwd )"
PROJECT_ROOT="$SCRIPT_DIR/.."
cd "$PROJECT_ROOT"

BOOTIMAGE="target/x86_64-unknown-none/release/bootimage-kernel.bin"

echo "=== Building bootimage (bootloader 0.9) ==="
cargo bootimage --release -p kernel

if [[ ! -f "$BOOTIMAGE" ]]; then
    echo "Missing $BOOTIMAGE after cargo bootimage" >&2
    exit 1
fi

if ! command -v qemu-system-x86_64 >/dev/null; then
    echo "qemu-system-x86_64 not found on PATH" >&2
    exit 1
fi

echo "=== Launching QEMU (serial stdio) ==="
exec qemu-system-x86_64 \
    -drive "format=raw,file=${BOOTIMAGE}" \
    -serial stdio \
    -display none \
    -m 256
