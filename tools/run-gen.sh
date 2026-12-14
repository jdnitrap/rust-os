#!/run/current-system/sw/bin/bash
# Boot the generations ISO interactively in your terminal (serial console on stdio; Ctrl-A X quits QEMU).
# /home and /state live on a persistent disk image shared by ALL generations: roll back the system, keep your data.
#   tools/run-gen.sh            build nothing, just run the current default generation
#   tools/run-gen.sh build      (re)build a generation from configuration.rustos first, then run
B="${RUSTOS_BUILD:-$(cd "$(dirname "$0")/.." && pwd)}"; STATE="${RUSTOS_STATE:-$B/system}"
cd "$(dirname "$0")/.."
if [ "$1" = build ]; then
  tools/build.sh && python3 tools/rustos-build build configuration.rustos || exit 1
fi
[ -f "$STATE/iso/boot/grub/grub.cfg" ] || { echo "no generations yet: run  tools/run-gen.sh build"; exit 1; }
tools/gen-iso.sh >/dev/null || exit 1
DISK="$STATE/disk.img"
[ -f "$DISK" ] || { dd if=/dev/zero of="$DISK" bs=1M count=64 2>/dev/null; echo "created $DISK (64 MiB, persistent /home + /state)"; }
if [[ -n "${RUSTOS_QEMU:-}" && -x "${RUSTOS_QEMU}" ]]; then QEMU="$RUSTOS_QEMU"; else QEMU=/run/current-system/sw/bin/qemu-system-x86_64; fi
exec env -i PATH="$(dirname $QEMU):/run/current-system/sw/bin" HOME=/tmp TERM="${TERM:-xterm}" \
  "$QEMU" -cdrom "$STATE/generations.iso" -boot d -m 256 -nographic \
  -drive file="$DISK",format=raw,if=virtio -netdev user,id=n0 -device virtio-net-pci,netdev=n0
