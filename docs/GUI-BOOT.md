# RustOS Deck GUI Boot Guide

## Why GNOME Boxes Shows Text Only

RustOS Deck has two boot paths:

1. **Text-only (default):** Kernel shell on serial/VGA text console
2. **GUI (Deck):** Requires VirtIO-GPU framebuffer device

GNOME Boxes by default provides **QXL or Spice graphics**, not VirtIO-GPU. When RustOS boots in Boxes without VirtIO-GPU:

```
[GPU] no virtio-gpu device
→ Deck GUI layer skips initialization
→ System falls back to text shell
```

This is **expected and correct**. Boxes is designed for desktop VMs (Windows, Linux GNOME), not custom GPU-aware kernels.

---

## Booting RustOS Deck with GUI

### Option 1: Use `tools/qemu-gui.sh` (Recommended)

```bash
cd /home/John/github-projects/rustos/rust-os-build
nix develop --impure --no-update-lock-file
tools/build.sh           # Ensure kernel.iso is fresh
tools/qemu-gui.sh        # Boot with VirtIO-GPU + display
```

This script:
- ✅ Adds `-device virtio-gpu-pci` (matches `kernel/src/os/gpu.rs`)
- ✅ Enables `-display gtk` (or fallback to SDL/curses)
- ✅ Allocates 512M RAM
- ✅ Keeps serial console for kernel logs
- ✅ Preserves networking (virtio-net DHCP)

**Expected output on serial:**
```
[GPU] virtio-gpu device initialized at ...
[DECK] Deck shell initialized
[DECK] Rendering framebuffer 1024x768 RGBA8888
...
```

Then the QEMU window should show the **Deck GUI** (blue gradient background, taskbar at bottom).

### Option 2: Manual QEMU with VirtIO-GPU

```bash
qemu-system-x86_64 \
    -smp 1 \
    -m 512M \
    -kernel kernel.iso \
    -enable-kvm \
    -device virtio-gpu-pci \
    -display gtk \
    -serial stdio \
    -device virtio-net-pci,netdev=net0 \
    -netdev user,id=net0,hostfwd=tcp:127.0.0.1:2222-:22
```

### Option 3: GNOME Boxes (Custom QEMU Args)

If your Boxes version supports custom QEMU arguments:

1. Create VM with RustOS Deck ISO
2. In VM settings, add custom args: `-device virtio-gpu-pci -display gtk`
3. Boot

**Note:** Older Boxes versions don't support custom args. Use `qemu-gui.sh` instead.

### Option 4: Virt-Manager

```bash
# Create a new VM pointing to kernel.iso
virt-manager
# In VM settings:
# - CPU: virtio or host-passthrough
# - Display: use custom QEMU session
# - Add device: VirtIO Graphics
# - Boot
```

---

## Troubleshooting GUI Boot

### "Still showing text-only in QEMU window"

**Check 1: Verify VirtIO-GPU is present**
```bash
# In kernel shell:
> lspci | grep -i gpu
```
Should show `00:02.0 Display controller: Red Hat, Inc. Virtio GPU`

If not seen, QEMU didn't add the device. Restart with `-device virtio-gpu-pci`.

**Check 2: Check kernel serial for GPU errors**
```
[GPU] ...error... (or "no virtio-gpu device")
```
Means the device is there but initialization failed. Check `kernel/src/os/gpu.rs`.

**Check 3: Framebuffer not writable**
If you see GPU initialized but no visual change, the framebuffer write might be failing. Check dmesg:
```bash
> dmesg | grep -i frame
```

### "QEMU window is gray/black but not Deck"

The VirtIO-GPU display is responding but Deck hasn't rendered yet. Wait 5-10 seconds; Deck is a large system and boots slowly in QEMU. If still nothing after 30s, check:
- CPU is not stuck: `> ps` should show processes
- Deck initialized: check serial for `[DECK]` messages

### "QEMU won't start with virtio-gpu" or "glibc version mismatch"

**Common causes:**
- QEMU not compiled with GPU support: Unlikely; modern QEMU has VirtIO-GPU
- Display backend unavailable: gtk, SDL, curses all unavailable (rare)
- Nix environment glibc conflict: alsa-lib incompatible (documented; workaround in `qemu-gui.sh`)

**Workarounds:**
```bash
# Option 1: Use qemu-gui.sh (includes -audiodev none to avoid glibc conflicts)
tools/qemu-gui.sh

# Option 2: Fallback to text-only (always works)
tools/qemu-run.sh "help" 1

# Option 3: Manual QEMU with minimal options
qemu-system-x86_64 \
    -m 512M \
    -kernel kernel.iso \
    -enable-kvm \
    -device virtio-gpu-pci \
    -display curses \
    -serial stdio \
    -audiodev none,id=noaudio
```

If none work, file an issue. The kernel supports VirtIO-GPU; boot failures are usually environment-related.

---

## GUI Features Accessible Once Booted

Once Deck GUI appears, you can:

- **Keyboard:**
  - `Ctrl+Alt+T` — Open terminal (if wired)
  - `Alt+Tab` — Switch windows
  - `Ctrl+Q` — Quit app
  - `Ctrl+Alt+Delete` — Reboot (if implemented)

- **Mouse:** Click buttons, drag windows (if window manager is active)

- **Apps visible (if implemented):**
  - Terminal
  - File manager
  - Text editor
  - System monitor
  - Configuration
  - And others listed in `docs/APPS.md`

**Reality check:** Most apps are compiled but may not be fully wired to the event loop. The **kernel shell and user shell always work**; GUI apps depend on window manager + input routing being complete.

---

## Why This Complexity?

RustOS Deck is **freestanding** (no Linux kernel, no X11, no Wayland, no GTK library):

- ✅ Custom kernel with native GPU driver
- ✅ Custom software rasterizer (renders directly to framebuffer)
- ✅ Custom immediate-mode GUI widgets
- ❌ Not compatible with standard QEMU display backends (QXL, Spice, VMVGA)

This means:
- ✅ Deck runs fully in the kernel/userspace, no host-side container or emulation
- ⚠️ Requires specific GPU support (VirtIO-GPU)
- ⚠️ Not portable to Hyper-V, VMware, or Virtualbox (would need their native GPU drivers)

---

## Serial Console Access

Even with GUI running, serial console (`-serial stdio`) remains open for:
- Kernel shell (if GUI hasn't taken over input)
- Diagnostic logs
- SSH access (always available on port 22 from host)

To interact with the system remotely:
```bash
ssh -p 2222 rustos@localhost  # From host, connects to QEMU guest
```

---

## Performance Notes

- **VirtIO-GPU in QEMU is software-rendered** (no host GPU acceleration)
- Target 20–30 FPS on modern hardware; slower in heavy QEMU emulation
- `-enable-kvm` helps significantly; use it if available
- 512M RAM is recommended; 256M may cause slowness

---

## For CI/Testing: Text-Only Boot

If you're running in CI or a headless environment, use the text-only boot:

```bash
tools/qemu-run.sh "help" 1
```

This avoids display initialization and runs entirely on serial (fast, deterministic).

---

## Freestanding Architecture

**All of RustOS Deck runs inside the QEMU guest.** There are:
- ✅ **No host-side containers** (no Flatpak, no Podman)
- ✅ **No X11 or Wayland** (custom rasterizer)
- ✅ **No Linux kernel** (pure Rust x86-64)
- ❌ **Not portable** to other hypervisors without driver rewrites

The GPU driver, GUI toolkit, and all apps are **kernel+userspace code that runs in a single QEMU VM**.

---

## Next Steps

1. **Boot with GUI:** `tools/qemu-gui.sh`
2. **Verify GPU:** `lspci | grep -i gpu` in kernel shell
3. **Check GUI rendering:** Look for `[DECK]` in serial; Deck GUI should appear
4. **Interact:** Use keyboard/mouse to test apps
5. **Report issues:** Serial console + dmesg are your debugging tools

---

**RustOS Deck = Custom kernel + GUI, runs entirely in guest. VirtIO-GPU is required for display; text shell always works.**
