#!/run/current-system/sw/bin/bash
# Boot kernel.iso, feed shell commands (separated by ';;') over serial, print the serial log.
# Usage: tools/qemu-run.sh "cmd1;;cmd2" [seconds_after_last_cmd] [gap_seconds]
#
# Always runs QEMU in a clean env so nix-shell LD_LIBRARY_PATH cannot mix with a
# host qemu (the old glibc ABI failure). Prefers $RUSTOS_QEMU from `nix develop`.
set -euo pipefail
B="${RUSTOS_BUILD:-$(cd "$(dirname "$0")/.." && pwd)}"
IFS=$'\n' read -d '' -ra CA <<< "${1//;;/$'\n'}" || true
EXTRA="${2:-2}"; GAP="${3:-0.6}"

if [[ -n "${RUSTOS_QEMU:-}" && -x "${RUSTOS_QEMU}" ]]; then
  QEMU="${RUSTOS_QEMU}"
elif [[ -x /run/current-system/sw/bin/qemu-system-x86_64 ]]; then
  QEMU=/run/current-system/sw/bin/qemu-system-x86_64
else
  QEMU="$(command -v qemu-system-x86_64)"
fi
QBINDIR="$(dirname "$QEMU")"
# timeout + coreutils from the system; qemu binary is absolute (own ELF interpreter/RPATH).
TIMEOUT_BIN="$(command -v timeout || echo /run/current-system/sw/bin/timeout)"

(sleep 1.5; for c in "${CA[@]}"; do printf "%s\r" "$c"; sleep "$GAP"; done; sleep "$EXTRA") | \
  env -i \
    PATH="${QBINDIR}:/run/current-system/sw/bin" \
    HOME="${HOME:-/tmp}" \
    TERM=dumb \
    "$TIMEOUT_BIN" ${RUSTOS_TIMEOUT:-$((EXTRA + 4 + ${#CA[@]} + 2))} \
    "$QEMU" -cdrom "${RUSTOS_ISO:-$B/kernel.iso}" -boot d -serial stdio -display none -m ${RUSTOS_MEM:-256} -smp ${RUSTOS_SMP:-1} -no-reboot ${RUSTOS_DISK:+-drive file=$RUSTOS_DISK,format=raw,if=virtio} ${RUSTOS_DISK2:+-drive file=$RUSTOS_DISK2,format=raw,if=virtio} ${RUSTOS_NET_ARGS--netdev user,id=n0 -device virtio-net-pci,netdev=n0} 2>&1
