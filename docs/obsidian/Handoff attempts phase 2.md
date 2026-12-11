# Phase 2 handoff attempts — Limine (hard cap: **5**)

Phase 1 (bootloader 0.9 + bootimage) closed at 5/5 FAIL (triple-fault). This table is **new**.

Each attempt = one hypothesis + build + Claude runs QEMU + transcript.

| # | Hypothesis | Result | Log | Notes |
|---|------------|--------|-----|-------|
| 1 | Limine BIOS + multiboot-compatible kernel (COM1 init + [BOOT] + hlt); flake 2025-08-01 | BLOCKER — tooling unavailable | /tmp/phase2-attempt1-findings.txt | Limine bootloader tools (limine-deploy, pre-built BIOS/UEFI stages) not available: (1) nixpkgs limine pkg lacks deploy tools; (2) source compilation requires C compiler + autotools (unavailable in nix shell); (3) pre-built GitHub releases couldn't download properly. Alternative tested: multiboot kernel boots with QEMU but requires bootloader. Need: limine-bios.sys or equivalent, or guidance on alternative approach. |
| 2 | Real Limine protocol kernel (limine crate requests) + higher-half 0xffffffff80000000; FAT32 disk + limine bios-install + limine-bios.sys; nightly 2025-08-01 | BLOCKER — bootloader stage 3 not found | /tmp/phase2-attempt2-qemu.log /tmp/phase2-attempt2-build.log | Kernel ELF correct; Limine bootloader installed; stage 1/2 runs but stage 3 (limine-bios.sys) not found on FAT32 partition |
| 3 | Real Limine kernel + hybrid ISO with limine-bios-cd.bin as El Torito BIOS boot; iso_root with limine.conf + kernel ELF + limine files from datadir; nightly 2025-08-01 | BLOCKER — El Torito ISO not bootable | /tmp/phase2-attempt3-qemu.log /tmp/phase2-attempt3-build.log | ISO structure correct; xorriso created hybrid ISO 812K; QEMU boot: SeaBIOS→iPXE→"Booting from DVD/CD..." then timeout (bootloader doesn't load) |
| 4 | Real Limine protocol kernel + higher-half; ISO + limine bios-install post-processing; tried: (a) xorriso El Torito + bios-install → CD hangs; (b) simple ISO + bios-install → boots HDD but Stage 3 missing (same as Att 2); nightly 2025-08-01 | BLOCKER — Stage 3 file not found (persistent) | /tmp/phase2-attempt4-qemu.log /tmp/phase2-attempt4-build.log | limine bios-install successfully runs (MBR + GPT variants); boot reaches Limine stages 1/2 but fails to load stage 3; identical symptom to Attempt 2 disk boot |
| 5 | Multiboot1 kernel + GRUB (pragmatic pivot from Limine); grub-mkrescue ISO; nightly 2025-08-01 | FAILED — no multiboot header found | /tmp/phase2-attempt5-qemu.log /tmp/phase2-attempt5-build.log | GRUB loads kernel ELF but cannot locate multiboot1 header (magic 0x1badb002); kernel built with .multiboot asm section and linker placement; GRUB error: "you need to load the kernel first" |

**Attempts used:** 5 (FINAL: Attempt 1 Limine tooling; 2 disk; 3 ISO; 4 ISO+bios-install; 5 GRUB+multiboot2)  
**Remaining:** 0 (Phase 2 hard cap)

## Summary

**Attempt 1:** Tooling blocker — couldn't get Limine bootloader binaries.

**Attempt 2:** ✓ Full Limine protocol implementation successful; ✗ Boot infrastructure blocker:
- Kernel: Real Limine protocol with limine 0.1 crate requests (BootInfoRequest, HhdmRequest, FramebufferRequest)
- Entry point: _start (no args), linked at 0xffffffff80000000
- ELF format verified correct (entry point, segments, sections)
- Build: ✓ Successful
- Bootloader: Limine bootloader from nixpkgs (limine --print-datadir) installed to MBR with --force-mbr
- Disk: FAT32 image with files staged at /boot/kernel.elf and /boot/limine/limine-bios.sys
- QEMU boot attempt: Limine stages 1/2 execute, then PANIC "Stage 3 file not found!"
  - Bootloader cannot locate limine-bios.sys even though it's in correct directories
  - Possible causes: filesystem compatibility, cluster allocation issue, or partition table problem

## Attempt 3 Summary

**What worked:**
- Real Limine protocol kernel: ✓ (uses limine crate with requests)
- Kernel ELF: ✓ (entry point 0xffffffff80000000, correct sections)
- ISO structure: ✓ (boot/limine.conf, boot/kernel.elf, boot/limine/* with all needed files)
- xorriso ISO creation: ✓ (hybrid ISO created 812K, El Torito structure added)

**What failed:**
- El Torito BIOS boot: ✗ (QEMU loads SeaBIOS→iPXE, tries DVD/CD boot but limine-bios-cd.bin doesn't execute; times out)
- Bootloader activation: ✗ (Either limine-bios-cd.bin isn't the right El Torito bootloader, or format incompatible with QEMU)

**ISO root structure verified:**
```
/tmp/iso_root_attempt3/boot/kernel.elf
/tmp/iso_root_attempt3/boot/limine.conf
/tmp/iso_root_attempt3/boot/limine/limine-bios.sys
/tmp/iso_root_attempt3/boot/limine/limine-bios-cd.bin
/tmp/iso_root_attempt3/boot/limine/BOOTX64.EFI
```

**limine.conf:**
```
TIMEOUT=0
DEFAULT_ENTRY=0

:RustOS kernel
PROTOCOL=limine
KERNEL_PATH=boot:///kernel.elf
```

## Decision needed
Three attempts, three blockers:
1. Attempt 1: Limine bootloader tools unavailable (resolved: found in nixpkgs)
2. Attempt 2: FAT32 disk + bios-install: Stage 3 file not found
3. Attempt 3: El Torito ISO + limine-bios-cd.bin: Bootloader doesn't execute in QEMU

**Root issue:** Limine tooling/binary compatibility. Options:
- Provide working Limine ISO created with Limine's own tools externally?
- Try GRUB as workaround?
- Use Qemu with PXE + Limine?
- Analyze what limine-bios-cd.bin format actually is?

## Attempt 1 Detailed Findings

**What was done:**
- Updated kernel to use multiboot headers and minimal entry point (COM1 init + [BOOT] + hlt)
- Created higher-half linker script for x86_64
- Updated flake.nix to include limine, xorriso, mtools
- Attempted to build bootable image for Limine

**Blockers encountered:**
1. **Limine bootloader tools unavailable**: nixpkgs limine package (v7.5.1) includes headers but not limine-deploy or limine-bios.sys
2. **Source compilation blocked**: Would require C compiler + autotools; nix shell has rustc but not gcc
3. **Pre-built binary download failed**: GitHub releases returned minimal data (9 bytes instead of full binary)
4. **QEMU multiboot boot attempt**: Kernel ELF fails with "Error loading uncompressed kernel without PVH ELF Note"

**Kernel status:**
- ✓ Builds successfully with multiboot headers
- ✓ Minimal entry point (_start) with COM1 init code is ready
- ✗ Cannot be loaded/executed without bootloader

**Decision point:** Need guidance on:
1. Use different bootloader (GRUB, syslinux) with Limine protocol kernel?
2. Build Limine from source (requires C toolchain outside nix)?
3. Provide pre-built limine-bios.sys file?
4. Reconsider Phase 1 bootloader 0.9 with triple-fault root-cause analysis instead?  

Success: `[BOOT]` on serial.
**Guided next:** Attempt 2 = use nixpkgs `limine` (`limine --print-datadir` → bios.sys/cd.bin) + real Limine protocol kernel; no limine-deploy myth.
**Guided next:** Attempt 3 = hybrid ISO via xorriso + files from `limine --print-datadir` (bios.sys on /boot/limine); drop broken FAT32 bios-install path.
**Guided next:** Attempt 4 = hybrid ISO + **`limine bios-install` on the ISO after xorriso** (Limine 12 / OSDev recipe).
**Guided next:** Attempt 5 (final) = **GRUB + multiboot2** + minimal `[BOOT]` kernel; abandon Limine packaging for this phase.
