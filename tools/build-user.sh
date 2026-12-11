#!/usr/bin/env bash
# Build user programs + initrd.tar. Run inside `nix develop` (needs rustc overlay). usage: build-user.sh <root>
set -euo pipefail
ROOT="${1:-.}"
OUT="$ROOT/out"
rm -rf "$OUT" && mkdir -p "$OUT/stage/bin" "$OUT/stage/etc"
for src in "$ROOT"/user/*.rs; do
  n=$(basename "$src" .rs)
  [ "$n" = ulib ] && continue
  rustc --edition 2021 --crate-type bin --target x86_64-unknown-none -C opt-level=s -C panic=abort \
    -C relocation-model=static -C link-arg=-no-pie -C link-arg=-T"$ROOT/user/user.ld" \
    -C link-arg=-zmax-page-size=4096 -C strip=debuginfo "$src" -o "$OUT/stage/bin/$n"
done
cp "$ROOT"/initrd/etc/* "$OUT/stage/etc/"
( cd "$OUT/stage" && tar --format=ustar -cf ../initrd.tar bin etc )
ls -l "$OUT/stage/bin" "$OUT/initrd.tar"
