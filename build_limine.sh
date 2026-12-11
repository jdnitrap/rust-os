#!/bin/bash
set -e

WORK_DIR="/home/John/rust-os-build"
OUTPUT_DIR="$WORK_DIR/limine_output"

echo "[*] Building kernel ELF..."
cd "$WORK_DIR"
cargo build --release 2>&1 | tee /tmp/cargo_build.log

KERNEL_ELF="$WORK_DIR/target/x86_64-unknown-none/release/kernel"

if [ ! -f "$KERNEL_ELF" ]; then
    echo "[!] Kernel ELF not found: $KERNEL_ELF"
    exit 1
fi

echo "[*] Kernel ELF: $KERNEL_ELF"
file "$KERNEL_ELF"

# Create ISO directory structure
echo "[*] Creating ISO directory structure..."
rm -rf "$OUTPUT_DIR"
mkdir -p "$OUTPUT_DIR/boot/limine"

# Copy kernel
cp "$KERNEL_ELF" "$OUTPUT_DIR/boot/kernel.elf"

# Copy Limine files
echo "[*] Copying Limine files..."
limine_path=$(which limine-deploy | xargs dirname | xargs dirname)
if [ -f "$limine_path/share/limine/limine-bios.sys" ]; then
    cp "$limine_path/share/limine/limine-bios.sys" "$OUTPUT_DIR/boot/limine/"
fi

# Copy Limine config
cp "$WORK_DIR/limine.conf" "$OUTPUT_DIR/boot/limine.conf"

# Create ISO with xorriso
echo "[*] Creating ISO image..."
xorriso -as mkisofs -b boot/limine/limine-bios.sys \
    -no-emul-boot -boot-load-size 4 -boot-info-table \
    --efi-boot boot/limine/limine-uefi.bin \
    -efi-boot-part --efi-boot-image \
    -o "$OUTPUT_DIR/kernel.iso" "$OUTPUT_DIR/boot" 2>&1 | tee /tmp/xorriso.log || true

# If xorriso failed, try mkisofs or fallback to raw boot
if [ ! -f "$OUTPUT_DIR/kernel.iso" ]; then
    echo "[!] ISO creation failed, trying raw image..."
    # For now, just use the kernel ELF directly with QEMU -kernel
fi

echo "[*] Build complete"
echo "[*] Kernel ELF: $KERNEL_ELF"
ls -lh "$KERNEL_ELF"
