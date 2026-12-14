# Writing a full operating system in Rust (with AI help)

Created: 2026-12-11  
Context: Side question — can Claude write an OS fully in Rust? This note expands that into a practical plan.

---

## Short answer

**Yes** for a real hobby / teaching OS in Rust (boots, memory, interrupts, tasks, simple drivers).  
**No** for a production general-purpose OS (Linux/Windows-class) produced in one pass by an AI.

“Fully in Rust” usually means: kernel + early userspace in Rust, with tiny amounts of assembly for boot/CPU entry. That is normal and achievable.

---

## What “full OS” can mean

| Level | Scope | AI-assisted feasibility |
|-------|--------|-------------------------|
| **L0 — Toy kernel** | Boot to serial/VGA “hello” | Easy |
| **L1 — Teaching OS** | Paging, heap, interrupts, keyboard, cooperative or simple preemptive tasks | Very doable with Claude + QEMU iteration |
| **L2 — Small systems OS** | User processes, syscalls, basic FS, basic net stack, SMP-lite | Months of guided work; AI accelerates, does not finish alone |
| **L3 — General-purpose OS** | Drivers, power, GPU, compat, packages, security model, long-term maintenance | Multi-year team effort; AI is an assistant only |

When people say “write an OS in Rust with Claude,” they almost always mean **L1**, sometimes stretching toward **L2**.

---

## Why Rust fits kernels

- Strong type system and ownership reduce whole classes of memory bugs.
- `no_std` + `alloc` (optional) matches freestanding environments.
- `unsafe` is explicit: you still need it for MMIO, page tables, context switch — but the boundary is visible.
- Growing ecosystem: `x86_64`, `uefi`, `bootloader`, `virtio-drivers`, `pc-keyboard`, etc.

Rust does **not** remove the need to understand:

- CPU modes, paging, interrupts, caches  
- Linker scripts / memory maps  
- Concurrency and synchronization  
- Hardware datasheets  

---

## Canonical learning path (recommended base)

Philipp Oppermann’s series **“Writing an OS in Rust”** (`blog_os`) is the standard curriculum:

1. Freestanding Rust binary  
2. VGA / serial output  
3. Integration tests in QEMU  
4. CPU exceptions / double fault  
5. Paging  
6. Heap allocation  
7. Async or cooperative multitasking (depending on edition of the guide)  
8. Further: ACPI, APIC, user mode, syscalls  

**Practical approach with Claude**

- Treat `blog_os` (or a clean-room reimplementation) as the milestone checklist.  
- Ask Claude to implement **one milestone at a time**.  
- Always verify in **QEMU** (and CI if possible).  
- Human-review every `unsafe` block.

---

## Minimal architecture of a Rust OS

```
+---------------------------+
|  Userspace (optional)     |  Rust programs, simple libc or custom ABI
+---------------------------+
|  Syscall interface        |  int/syscall instruction, capability checks
+---------------------------+
|  Kernel services          |  scheduler, memory, VFS, IPC
+---------------------------+
|  Drivers                  |  serial, virtio-blk/net, framebuffer, APIC timer
+---------------------------+
|  Arch layer (x86_64/…)    |  GDT/IDT, paging, context switch (asm + Rust)
+---------------------------+
|  Boot                     |  UEFI or BIOS bootloader → kernel entry
+---------------------------+
```

### Languages mix (honest “fully Rust”)

- **Rust:** almost all kernel and userspace  
- **Assembly:** entry, interrupt stubs, context switch, maybe syscall trampoline  
- **Optional C:** only if linking an existing driver/stack (avoid for a pure-Rust goal)

---

## Milestone plan Claude can execute

Use this as a project checklist. Each milestone should end with a QEMU demo.

### M0 — Repo and toolchain

- [ ] `cargo` workspace: `kernel`, `boot` (or bootloader crate), `shared`  
- [ ] `x86_64-unknown-none` (or custom target JSON)  
- [ ] `qemu-system-x86_64` run script  
- [ ] Panic handler + `#[no_std]`  

### M1 — Boot to output

- [ ] Boot via UEFI or `bootloader` crate  
- [ ] Serial logging (`uart_16550`) and/or framebuffer text  
- [ ] “NixronOS” / project name printed  

### M2 — Exceptions

- [ ] IDT  
- [ ] Breakpoint / double-fault handlers  
- [ ] Stack overflow / fault tests  

### M3 — Memory

- [ ] Physical memory map from bootloader  
- [ ] Frame allocator  
- [ ] Offset page table / higher-half kernel  
- [ ] Heap (`linked_list_allocator` or custom)  

### M4 — Time and devices

- [ ] PIT or APIC timer  
- [ ] Keyboard (PS/2 or virtio-input)  
- [ ] Interrupts unmasked safely  

### M5 — Tasks

- [ ] Kernel tasks / async executor **or** simple preemptive threads  
- [ ] Sleep / yield  
- [ ] Basic synchronization (`SpinLock`, later proper primitives)  

### M6 — Userspace (L2 start)

- [ ] Ring 3 / user page mappings  
- [ ] Syscall ABI  
- [ ] `init` process that prints via syscall  

### M7 — Storage and files

- [ ] virtio-blk  
- [ ] Simple FS (ramfs → FAT or custom)  
- [ ] `open` / `read` / `write` syscalls  

### M8 — Networking (optional L2)

- [ ] virtio-net  
- [ ] Minimal TCP or at least UDP echo  

### M9 — SMP and polish (hard)

- [ ] Bring up APs  
- [ ] Per-CPU data  
- [ ] Scheduler across cores  

---

## What to ask Claude (prompt patterns)

**Good**

- “Implement M3 frame allocator against this bootloader memory map; add a QEMU test that allocates 1000 frames.”  
- “Add a double-fault handler with a separate stack; show the integration test.”  
- “Review this `unsafe` page-table walk for soundness; list invariants.”  

**Bad**

- “Write a complete OS in Rust with networking, GUI, and Linux compat.”  
- “Replace Linux.”  

**Review rules for AI-written kernel code**

1. Every `unsafe` needs a comment: **preconditions + invariants**.  
2. No silent UB: provenance, aliasing, interrupt safety.  
3. Prefer existing crates over reinventing CPU structs wrongly.  
4. Reproduce every claim in QEMU before trusting it.  

---

## Tooling

| Tool | Role |
|------|------|
| Rust nightly (often) | `asm`, custom targets, sometimes `abi_x86_interrupt` |
| QEMU | Primary testbed |
| GDB + QEMU stub | Debug faults |
| `cargo xtask` or just scripts | Build + run |
| limine or rust bootloader | Boot |
| CI (GitHub Actions) | Boot test under QEMU headless |

### Example run shape

```bash
cargo build --package kernel --target x86_64-unknown-none
qemu-system-x86_64 \
  -serial stdio \
  -display none \
  -drive format=raw,file=fat.img   # or whatever boot path you use
```

Exact flags depend on bootloader choice.

---

## “Can Claude write it fully?”

### Claude (or any coding agent) is strong at

- Boilerplate for `no_std` kernels  
- Wiring crates (`x86_64`, `spin`, `uart_16550`)  
- Translating tutorial steps into a clean repo  
- Writing tests and QEMU scripts  
- Explaining page tables and IDT setup  

### Claude is weak / risky at

- Subtle memory-model and interrupt races  
- Hardware edge cases not covered by virt models  
- Long-horizon architecture without human course-correction  
- Claiming “done” when only a stub exists  

**Best workflow:** human sets milestones → agent implements → human reviews `unsafe` → QEMU proves it → next milestone.

Grok directing + Claude coding (as with Nixron) works well here: volume from Claude, architecture and verification from a reviewer.

---

## Relation to Nixron / NixOS

A Rust OS is a **separate project** from Nixron (NixOS Cloudron-alike).

| Project | Role |
|---------|------|
| **Nixron** | App platform **on** NixOS |
| **Rust OS** | New kernel / OS underneath nothing (or under unikernel experiments) |

You *can* later:

- Build the Rust OS with Nix flakes (`crane` / `fenix`)  
- Run it under QEMU as a Nix derivation check  
- Use NixOS only as the **host** that builds and tests the kernel  

Do not confuse “NixOS containers for apps” with “writing an OS.”

---

## Suggested repo layout

```
rust-os/
  Cargo.toml                 # workspace
  kernel/
    src/
      main.rs
      arch/x86_64/
      mem/
      task/
      drivers/
  boot/                      # or rely on bootloader crate
  userland/init/
  scripts/run-qemu.sh
  docs/milestones.md
  README.md
```

License: MIT/Apache-2.0 is common for Rust OS experiments.

---

## Success criteria (honest)

You have a “full” **teaching OS in Rust** when:

1. It boots in QEMU every time from a clean build.  
2. It handles interrupts and page faults without triple-faulting.  
3. It has a heap and at least two runnable tasks.  
4. (Stretch) It runs a user process via syscalls.  
5. `unsafe` is minimized and documented.  

You do **not** need a desktop, browser, or Linux ABI to call it a real OS — those are product goals, not kernel existence goals.

---

## Next actions (if you start this)

1. Create repo `rust-os` (or preferred name) as a flake-friendly Cargo workspace.  
2. Lock milestones M0–M5.  
3. Have Claude implement M0–M1 only; verify QEMU serial output.  
4. Keep a living `docs/milestones.md` checklist in the repo.  
5. Review every `unsafe` before moving on.

---

## References

- Writing an OS in Rust — Philipp Oppermann  
- Rustonomicon (`unsafe` rules)  
- Intel SDM / AMD APM (architecture)  
- OSDev wiki (hardware practicalities)  
- Crates: `x86_64`, `bootloader`, `uefi`, `virtio-drivers`, `spin`

---

## One-line summary

**Claude can build a real Rust OS with you, milestone by milestone; it cannot teleport a production OS into existence — and “fully in Rust” still allows a little assembly at the metal edge.**
