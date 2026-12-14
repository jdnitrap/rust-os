# RustOS Deck v0.1 - Troubleshooting Guide

Solutions for common issues and debugging techniques.

---

## GUI Display Issues

### "I only see text in QEMU, no Deck GUI"

**Expected behavior:** RustOS boots to kernel shell (text) if no VirtIO-GPU device is present.

**To boot with GUI:**
```bash
tools/qemu-gui.sh        # Adds -device virtio-gpu-pci + display
```

**Why text-only by default:**
- GNOME Boxes provides QXL/Spice (not VirtIO-GPU)
- Standard QEMU configs lack GPU support
- RustOS falls back to text shell (expected)

**See also:** `docs/GUI-BOOT.md` for detailed GPU setup and troubleshooting.

---

## Boot & Startup Issues

### QEMU doesn't start

**Error:** `qemu-system-x86_64: command not found`

**Solution:**
```bash
nix develop --impure --no-update-lock-file
# Then inside the shell:
tools/qemu-run.sh help 1
```

### System hangs on startup

**Symptoms:** QEMU window opens but no output, or output stops mid-boot

**Checks:**
1. Increase RAM: `-m 512M` (default: 256M)
2. Increase CPU count: `-smp 4` to test multi-core
3. Check kernel.iso exists: `ls -lh kernel.iso`
4. Rebuild from scratch:
   ```bash
   nix develop --impure --no-update-lock-file
   tools/build.sh
   ```

### Kernel panic on boot

**Output:** `[PANIC] ...` message followed by halt

**Check kernel logs:**
```
> dmesg | tail -20
```

Common causes:
- Corrupted heap (double free) → rebuild with `cargo clean`
- Missing initialization → check boot sequence in `kernel/src/main.rs`
- SMP issue → try with single core: `-smp 1`

---

## Command & Shell Issues

### "Command not found"

**Error:** `> unknown command 'cmd'`

**Check available commands:**
```
> help
```

**Common typos:**
- `status` (not `stat` or `sys-status`)
- `ps` (not `processes` or `list`)
- `dmesg` (not `messages` or `logs`)

### Shell exits immediately after `fg sh`

**Symptom:** Return to kernel shell prompt right away

**Checks:**
1. Check if shell process exists:
   ```
   > ps
   ```
   If `sh` is listed with state `DEAD` or `REAPED`, it crashed.

2. Try again with explicit capability:
   ```
   > fg -c spawn,fs sh
   ```

3. Check dmesg for errors:
   ```
   > dmesg | grep -i sh
   ```

### Cannot type in shell

**Checks:**
1. Check keyboard is working:
   - Press Ctrl+C (should interrupt)
   - Press Ctrl+D (should EOF)

2. If nothing responds, focus may be on wrong window
3. Ensure shell has input capability (`stdin` mapped correctly)

---

## Filesystem & File Access

### "File not found" despite file existing

**Check 1: Current directory**
```bash
> pwd
> ls
```

**Check 2: Absolute path**
```bash
> cat /etc/hostname
```

**Check 3: File case sensitivity**
RustOS is case-sensitive (like Linux). `File.txt` ≠ `file.txt`.

### "Permission denied" reading file

**Cause 1: Read-only filesystem**
```bash
> mounts  # Check if mounted read-only
```

**Cause 2: Process lacks `fs` read capability**
```bash
> ps  # Check capabilities of your process
> kill <pid>
> fg -c fs cat file.txt  # Grant fs explicitly
```

### "Permission denied" writing file

**Cause 1: File is read-only**
In File Manager, file appears with grey badge instead of green.

**Solution:** Copy to `/home` (writable tmpfs):
```bash
> cp /readonly_file /home/copy.txt
```

**Cause 2: Process lacks `fs` write capability**
```bash
> fg -c fs,spawn sh
```

---

## Network & Connectivity

### "Ping: permission denied"

**Cause:** Process lacks `net` capability

**Solution:**
```bash
> fg -c net ping 8.8.8.8
```

### "No route to host"

**Check 1: Interface up**
```bash
> ifconfig
```

Ensure `eth0` is listed with IP like `10.0.2.15`.

**Check 2: DNS**
```bash
> nslookup google.com
```

**Check 3: DHCP**
If no IP assigned, may need manual configuration:
```bash
# (Requires CAP_MOUNT)
> fg -c mount,net,spawn /sbin/dhclient
```

### SSH connection refused

**Check 1: SSH server running**
```bash
> fg sshd &
```

**Check 2: Correct port**
Default port is 22. Try:
```bash
ssh rustos@10.0.2.15 -p 22
```

**Check 3: Authorized keys**
Ensure `~/.ssh/authorized_keys` exists and contains your public key.

---

## Memory & Resource Issues

### "Heap exhausted" or "Out of memory"

**Check memory status:**
```bash
> mem
> fg status  # View detailed metrics
```

**Reduce usage:**
```bash
> kill <memory-hungry-pid>  # Terminate large process
> ps  # Identify memory hogs
```

**Increase QEMU RAM:**
```bash
qemu-system-x86_64 -m 512M ...
```

### Too many processes (task slots full)

**Message:** `spawn: out of slots`

**Check task count:**
```bash
> ps  # Shows "tasks: X/128"
```

**Cleanup:**
```bash
> kill <pid>  # Terminate unnecessary process
> ps  # Verify removal
```

### Stack overflow

**Message:** `[FAULT] page fault at ...guard page...`

**Cause:** Recursive function or infinite loop

**Fix:**
- Rewrite algorithm to be non-recursive
- Increase stack size (compile-time option)

---

## GUI & Display Issues

### No graphical output (text-only boot)

**Expected on systems without virtio-gpu:**
```
[GPU] no virtio-gpu device
```

Boot message shows, kernel shell is available, but no window system.

**Workaround:** Use text-based commands instead of GUI apps:
```bash
> status        # Text output of status
> ps            # List processes
> dmesg | tail  # View logs
```

### Window doesn't appear

**Check 1: Application running**
```bash
> ps | grep myapp
```

If not listed, app crashed. Check dmesg:
```bash
> dmesg | tail -20
```

**Check 2: Window manager**
```bash
> ps | grep wm
```

If window manager crashed, GUI won't display.

**Fix:** Restart GUI:
```bash
> spawn gui-manager &
```

---

## Security & Capability Issues

### "Capability denied" when running command

**Example:**
```
[CAP] deny pid=5 prog=client syscall=50 needs=net
```

**Understand the message:**
- `pid=5` — Process ID 5
- `prog=client` — Program name
- `syscall=50` — System call number
- `needs=net` — Requires `net` capability

**Solution: Grant capability**
```bash
> kill 5  # Terminate the process
> fg -c net client  # Restart with net capability
```

**List all capabilities:**
```bash
> caps net,fs,spawn,signal,sync,log,power,mount
> caps all    # Grant everything
> caps none   # Strip all (dangerous!)
```

### Overly restrictive in strict mode

**Problem:** Even basic operations denied in strict profile

**Check profile:**
```bash
> status | grep profile
```

**Switch to compat (more permissive):**
1. `fg config`
2. Set profile to `compat`
3. Rebuild and reboot

---

## Multi-Core & SMP Issues

### System hangs with `-smp 4`

**Cause:** Race condition or deadlock in scheduler

**Workaround:**
1. Reduce CPUs: `-smp 2`
2. Run SMP stress test to identify issue:
   ```bash
   > smpstress
   ```
3. Check kernel logs for locking issues:
   ```bash
   > dmesg | grep -i lock
   ```

### CPU not fully utilized

**Expected:** Some processes are I/O bound (network, disk) so not all CPUs run code

**Check real utilization:**
```bash
> fg status  # View per-core usage
```

**Stress test:**
```bash
> smpstress        # Should max out all cores
> fg -c spawn sh &  # Run shell in background
> for i in {1..10}; do (while true; do true; done &); done  # CPU burn
```

---

## Build & Compilation Issues

### Build fails with "error: could not compile"

**Check error message carefully:**
- **Undefined symbol:** Missing module in `os/mod.rs`?
- **Type mismatch:** Check recent edits for type changes
- **Missing file:** New `.rs` file not referenced?

**Rebuild from scratch:**
```bash
nix develop --impure --no-update-lock-file
cargo clean
tools/build.sh
```

### Git tree dirty warning

**Message:** `warning: Git tree '...' is dirty`

**Harmless** — just means uncommitted changes exist.

**Suppress (after committing):**
```bash
git add -A
git commit -m "Work in progress"
```

---

## Performance Optimization

### System feels sluggish

**Check framerate:**
```bash
> fg status
```

Look for high CPU usage. If near 100%, system is bottlenecked.

**Identify culprit:**
```bash
> ps  # Sort by CPU usage
```

**Optimize:**
1. Close unused windows
2. Reduce screen resolution (if possible)
3. Increase QEMU CPU: `-m 512M`

### High memory usage

**Check breakdown:**
```bash
> mem
```

Shows heap used, frames allocated, etc.

**Reduce:**
1. Close large applications
2. Clear browser cache: `rm ~/.cache/browser/*`
3. Limit background tasks

---

## Recovery & Reboot

### System unresponsive, need to force shutdown

```bash
# In QEMU console (Ctrl+Alt+2):
quit

# Or outside QEMU:
killall qemu-system-x86_64
```

### Lost data after crash

RustOS Deck stores data in:
- `/home` — tmpfs (lost on reboot)
- `/state` — tmpfs (persists if disk backed)

**Prevention:**
- Save frequently (Ctrl+S in editor)
- Avoid storing important files in `/tmp`
- Configure disk backing for `/state`

### Rollback to previous generation

If new configuration breaks system:
1. Reboot
2. At boot menu, select previous generation
3. All changes from latest generation undone

---

## Debug Techniques

### Enable detailed logging

Most applications support verbosity control. Try:
```bash
> prog -v              # Verbose
> prog --debug         # Debug mode
> prog -vvv            # Maximum verbosity
```

### Capture trace output

Redirect to file:
```bash
> prog > output.txt 2>&1
> cat output.txt  # View captured output
```

### Check system calls

For privileged operations, check if capability is the issue:
```bash
> dmesg | grep "\[CAP\]"  # View all capability denials
```

---

## Getting Help

### Online resources

- **Build guide:** `BUILD.md`
- **User guide:** `USER-GUIDE.md`
- **Apps reference:** `APPS.md`
- **Source code:** Readable Rust in `kernel/src/` and `user/`

### In-system help

```bash
> help                 # Kernel shell commands
> help <cmd>          # Specific command
> fg help             # GUI help viewer
```

### Forum & Issue Reporting

Report bugs via GitHub issues with:
1. Output from `status` command
2. Relevant `dmesg` lines
3. Steps to reproduce

---

**RustOS Deck is designed to be transparent and debuggable. Most issues can be diagnosed via `status`, `ps`, and `dmesg`.**
