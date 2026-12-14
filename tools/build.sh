#!/run/current-system/sw/bin/bash
# Build kernel + user programs + initrd + ISO in this repo (single directory).
# Usage: tools/build.sh
# Logs: /tmp/rustos-build.log, /tmp/rustos-user-build.log
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
B="${RUSTOS_BUILD:-$ROOT}"

# Optional legacy sync: only when RUSTOS_BUILD points somewhere else.
if [ "$B" != "$ROOT" ]; then
  mkdir -p "$B/user" "$B/initrd" "$B/tools" "$B/kernel/src/os" "$B/.cargo"
  cp "$ROOT"/kernel/src/*.rs "$B/kernel/src/"
  cp "$ROOT"/kernel/src/*.s "$B/kernel/src/" 2>/dev/null || true
  cp "$ROOT"/kernel/src/os/*.rs "$B/kernel/src/os/"
  cp "$ROOT"/kernel/linker.ld "$B/kernel/"
  cp "$ROOT"/.cargo/config.toml "$B/.cargo/config.toml"
  rm -f "$B"/user/*.rs
  cp -r "$ROOT"/user/. "$B/user/"
  rm -rf "$B/initrd"
  mkdir -p "$B/initrd"
  cp -r "$ROOT"/initrd/. "$B/initrd/"
  cp "$ROOT"/tools/* "$B/tools/"
  cp "$ROOT/grub.cfg" "$B/grub.cfg"
  cp "$ROOT/flake.nix" "$ROOT/flake.lock" "$B/"
fi

cd "$B" && nix develop --impure --no-update-lock-file -c bash -lc '
  set -euo pipefail
  cargo build --release -p kernel 2>&1 | tee /tmp/rustos-build.log
  tools/build-user.sh . 2>&1 | tee /tmp/rustos-user-build.log
  rm -rf iso; mkdir -p iso/boot/grub
  cp target/x86_64-unknown-none/release/kernel iso/boot/kernel
  cp out/initrd.tar iso/boot/initrd.tar
  cp grub.cfg iso/boot/grub/grub.cfg
  grub-mkrescue -o kernel.iso iso >/dev/null 2>&1
' | grep -E "^(error|warning: unused)|-->" || true
