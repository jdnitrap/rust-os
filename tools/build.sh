#!/run/current-system/sw/bin/bash
# Sync the vault tree into the (space-free) build dir, build kernel + user programs + initrd + ISO.
# Usage: tools/build.sh      Logs: /tmp/rustos-build.log, /tmp/rustos-user-build.log
set -euo pipefail
V="$(cd "$(dirname "$0")/.." && pwd)"; B="${RUSTOS_BUILD:-/home/John/rust-os-build}"
mkdir -p $B/user $B/initrd $B/tools $B/kernel/src/os
cp "$V"/kernel/src/*.rs $B/kernel/src/; cp "$V"/kernel/src/*.s $B/kernel/src/ 2>/dev/null || true; cp "$V"/kernel/src/os/*.rs $B/kernel/src/os/; cp "$V"/kernel/linker.ld $B/kernel/
cp "$V"/.cargo/config.toml $B/.cargo/config.toml
rm -f $B/user/*.rs; cp -r "$V"/user/. $B/user/
rm -rf $B/initrd; mkdir -p $B/initrd; cp -r "$V"/initrd/. $B/initrd/
cp "$V"/tools/* $B/tools/; cp "$V/grub.cfg" $B/grub.cfg; cp "$V/flake.nix" "$V/flake.lock" $B/
cd $B && nix develop --impure --no-update-lock-file -c bash -lc '
  set -euo pipefail
  cargo build --release -p kernel 2>&1 | tee /tmp/rustos-build.log
  tools/build-user.sh . 2>&1 | tee /tmp/rustos-user-build.log
  rm -rf iso; mkdir -p iso/boot/grub
  cp target/x86_64-unknown-none/release/kernel iso/boot/kernel
  cp out/initrd.tar iso/boot/initrd.tar
  cp grub.cfg iso/boot/grub/grub.cfg
  grub-mkrescue -o kernel.iso iso >/dev/null 2>&1
' | grep -E "^(error|warning: unused)|-->" || true
