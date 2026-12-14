#!/run/current-system/sw/bin/bash
# Make <state>/generations.iso from the staging tree written by `rustos-build` (needs grub-mkrescue from the flake shell).
B="${RUSTOS_BUILD:-$(cd "$(dirname "$0")/.." && pwd)}"; STATE="${RUSTOS_STATE:-$B/system}"
cd "$B" && nix develop --impure --no-update-lock-file -c grub-mkrescue -o "$STATE/generations.iso" "$STATE/iso" >/dev/null 2>&1 && echo "$STATE/generations.iso"
