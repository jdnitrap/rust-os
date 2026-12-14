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
DISPLAY_BACKEND="${2:-gtk}"
MEMORY="512M"

# Try to pick best display backend for this environment.
# gtk = best for X11/Wayland desktops
# sdl = good fallback, more portable
# curses = textual fallback for headless
choose_display() {
    local pref="$1"
    case "$pref" in
        gtk)
            # Test if gtk available; fallback to sdl
            if "$QEMU" -display help 2>&1 | grep -q '^gtk'; then
                echo gtk
            else
                echo sdl
            fi
            ;;
        sdl|curses)
            echo "$pref"
            ;;
        auto)
            if "$QEMU" -display help 2>&1 | grep -q '^gtk'; then
                echo gtk
            elif "$QEMU" -display help 2>&1 | grep -q '^sdl'; then
                echo sdl
            else
                echo curses
            fi
            ;;
        *)
            echo gtk
            ;;
    esac
}

DISPLAY=$(choose_display "$DISPLAY_BACKEND")
echo "Boot GPU display: -display $DISPLAY"

# Boot via -cdrom (kernel.iso is GRUB ISO, not raw kernel)
# Keep serial for logs AND enable GPU with display backend
# Serial = boot messages + kernel logs; GPU display = Deck GUI rendering
env -i \
    PATH="${QBINDIR}:/run/current-system/sw/bin" \
    HOME="${HOME:-/tmp}" \
    TERM=dumb \
    XDG_RUNTIME_DIR=/tmp \
    "$QEMU" \
    -cdrom kernel.iso \
    -boot d \
    -smp "$SMP" \
    -m "$MEMORY" \
    -serial stdio \
    -device virtio-gpu-pci \
    -device virtio-net-pci,netdev=net0 \
    -netdev user,id=net0,hostfwd=tcp:127.0.0.1:2222-:22 \
    -display "$DISPLAY" \
    -enable-kvm \
    -no-reboot
