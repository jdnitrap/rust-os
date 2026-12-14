#!/run/current-system/sw/bin/bash
# Boot RustOS Deck with VirtIO-GPU or fallback Bochs framebuffer
# Usage: tools/qemu-gui.sh [smp_cores] [display_backend]
#
# Boots via -cdrom + -vga none for clean VirtIO-GPU or fallback to Bochs/STDVGA
# Always runs in clean env (env -i) like qemu-run.sh to avoid nix glibc conflicts.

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

# Pick display backend with fallback chain: gtk → sdl → curses
choose_display() {
    local pref="$1"
    case "$pref" in
        gtk|sdl|curses)
            echo "$pref"
            ;;
        auto)
            if "$QEMU" -display help 2>&1 | grep -q gtk; then
                echo gtk
            elif "$QEMU" -display help 2>&1 | grep -q sdl; then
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
echo "RustOS GUI boot: smp=$SMP display=$DISPLAY"
echo "Will try: VirtIO-GPU (MMIO/legacy) → Bochs/STDVGA fallback"

# Boot via -cdrom with VirtIO-GPU primary, Bochs fallback
# -vga none disables default VGA so we see which device wins
# Serial stdio gives us boot logs; display shows GUI if successful
# Pass through host DISPLAY/XAUTHORITY if using GTK so the window appears
declare -a ENV_VARS=(
    "PATH=${QBINDIR}:/run/current-system/sw/bin"
    "HOME=${HOME:-/tmp}"
    "TERM=dumb"
    "XDG_RUNTIME_DIR=/tmp"
)

if [[ "$DISPLAY" == "gtk" && -n "${DISPLAY:-}" ]]; then
    ENV_VARS+=("DISPLAY=${DISPLAY}")
    if [[ -n "${XAUTHORITY:-}" ]]; then
        ENV_VARS+=("XAUTHORITY=${XAUTHORITY}")
    fi
fi

env -i "${ENV_VARS[@]}" \
    "$QEMU" \
    -cdrom kernel.iso \
    -boot d \
    -smp "$SMP" \
    -m "$MEMORY" \
    -serial stdio \
    -vga none \
    -device virtio-gpu-pci \
    -device virtio-net-pci,netdev=net0 \
    -netdev user,id=net0,hostfwd=tcp:127.0.0.1:2222-:22 \
    -display "$DISPLAY" \
    -usb \
    -device usb-tablet \
    -enable-kvm \
    -no-reboot
