# Code review — frozen tree 2026-12-11

Context: Mid-flight review was invalid while Claude had ~5 overlapping shells. Shells were killed, Claude **paused**, tree snapshotted, then **one** clean `cargo bootimage` was run for rustc evidence.

## Process lesson
Do not treat source skim as review while Claude is still editing/building. Freeze first → one full rustc log → then instruct.

## Compile evidence (clean build log)
Blockers found:
1. **Duplicate `eprintln!`** in `kernel/src/vga.rs` (E0428) — removed in working tree.
2. **`volatile` 0.4.6 API mismatch** — `Volatile` wraps **references** and needs `Deref`; VGA buffer used blog_os-style `Volatile<ScreenChar>` value layout → pin **`volatile = "0.2.7"`**.

Other notes from that log: unused vars/imports warnings only after those errors.

## Design / honesty (not compile blockers)
- `scripts/run-qemu.sh` had been `-kernel` on ELF — corrected toward bootimage in working tree.
- `task/mod.rs`: `transmute` to `'static mut`, fake stacks — stub scheduler.
- `syscall/mod.rs`: `handle()` not wired to CPU entry — stub M6.
- `mm/paging.rs`, `mm/heap.rs`, `driver/virtio.rs`: mostly println stubs.
- `fs/mod.rs`: small ramfs; syscalls do not call through yet.

## Next brief for Claude (when unpaused / fresh session)
1. Confirm volatile 0.2.7 + single eprintln; run **one** full `cargo bootimage` (no grep hiding errors).
2. On success, host QEMU serial; paste transcript into proof docs.
3. Stop. No M2–M7 completion claims.
