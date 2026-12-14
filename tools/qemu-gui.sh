#!/run/current-system/sw/bin/bash
# Boot kernel.iso with VirtIO-GPU display for RustOS Deck GUI
# Usage: tools/qemu-gui.sh [smp_cores] [display_backend]
#
# Boots via -cdrom (like qemu-run.sh), not -kernel.
# Requires VirtIO-GPU device; falls back to curses if gtk/sdl unavailable.
# Always runs in clean env (env -i) to avoid nix glibc conflicts.

set -euo pipefail

B="${RUSTOS_BUILD:-.}"
cd "$B"

if [[ ! -f kernel.iso ]]; then
    echo "Error: kernel.iso not found. Run tools/build.sh first." >&2
    exit 1
fi

# Resolve QEMU binary (match qemu-run.sh pattern)
if [[ -n "${RUSTOS_QEMU:-}" && -x "${RUSTOS_QEMU}" ]]; then
    QEMU="${RUSTOS_QEMU}"
elif [[ -x /run/current-system/sw/bin/qemu-system-x86_64 ]]; then
    QEMU=/run/current-system/sw/bin/qemu-system-x86_64
else
    QEMU="$(command -v qemu-system-x86_64)" || {
        echo "Error: qemu-system-x86_64 not found. Install QEMU or run: nix develop" >&2
        exit 1
    }
fi

QBINDIR="$(dirname "$QEMU")"

# Parameters
SMP="${1:-1}"
MEMORY="512M"

# Note: Display is omitted (QEMU defaults to stdio/text).
# VirtIO-GPU device is requested but may not appear on all hosts.
# This is normal in many environments (nix, CI, containers).
# Output goes to serial console regardless.

# Boot via -cdrom (kernel.iso is GRUB ISO, not raw kernel)
# Keep serial for logs, add virtio-gpu for attempted Deck GUI
env -i \
    PATH="${QBINDIR}:/run/current-system/sw/bin" \
    HOME="${HOME:-/tmp}" \
    TERM=dumb \
    "$QEMU" \
    -cdrom kernel.iso \
    -boot d \
    -smp "$SMP" \
    -m "$MEMORY" \
    -serial stdio \
    -device virtio-gpu-pci \
    -device virtio-net-pci,netdev=net0 \
    -netdev user,id=net0,hostfwd=tcp:127.0.0.1:2222-:22 \
    -enable-kvm \
    -no-reboot
