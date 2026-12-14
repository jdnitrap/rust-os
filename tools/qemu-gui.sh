#!/usr/bin/env bash
# QEMU boot with VirtIO-GPU display for RustOS Deck GUI

set -e

REPO="${RUSTOS_BUILD:-.}"
cd "$REPO"

if [ ! -f kernel.iso ]; then
    echo "Error: kernel.iso not found. Run tools/build.sh first." >&2
    exit 1
fi

# Display backend: prefer GTK, fallback to SDL, then text
DISPLAY_OPTS="-display gtk"
if ! command -v gtk-launch &>/dev/null 2>&1 && ! which Xvfb &>/dev/null; then
    if command -v sdl &>/dev/null 2>&1; then
        DISPLAY_OPTS="-display sdl"
    else
        echo "Warning: gtk and SDL not available; using text console fallback" >&2
        DISPLAY_OPTS="-display curses"
    fi
fi

# CPU cores (adjust if needed; 1 for stability, 2+ to test multi-core)
SMP="${1:-1}"

# RAM (512M recommended for GUI)
MEMORY="512M"

# Network
NET="-device virtio-net-pci,netdev=net0 -netdev user,id=net0,hostfwd=tcp:127.0.0.1:2222-:22"

# Optionally add block device if available
BLOCK=""
if [ -f disk.img ]; then
    BLOCK="-device virtio-blk-pci,drive=disk0 -drive file=disk.img,format=raw,id=disk0"
fi

# Run QEMU with VirtIO-GPU and display
# Note: -audiodev none avoids nix environment glibc conflicts with alsa-lib
exec nix develop --impure --no-update-lock-file -c bash -c "
    \$RUSTOS_QEMU \
        -smp $SMP \
        -m $MEMORY \
        -kernel kernel.iso \
        -enable-kvm \
        -device virtio-gpu-pci \
        $DISPLAY_OPTS \
        -serial stdio \
        $NET \
        $BLOCK \
        -audiodev none,id=noaudio \
        -cpu host \
        -object rng-random,filename=/dev/urandom,id=rng0 \
        -device virtio-rng-pci,rng=rng0
"
