# RustOS syscall ABI (version 1)

Calling convention: `int 0x80`, number in `rax`; arguments in `rdi, rsi, rdx, r8, r9`; result in `rax`; `u64::MAX` = error. All registers except `rax` are preserved.
Every user pointer is validated and copied through `usermem` (`copy_from_user` / `copy_to_user`); a kernel pointer, an unmapped page, or a read-only
destination returns the error value — it never faults the kernel. Descriptors are small integers, 64 per process; 64 live processes system-wide.

**Policy.** *Stable* calls keep their number, argument order and meaning within ABI v1. Changing one requires an ABI version bump and a migration note here.
*Legacy* calls still work but have a better replacement. *Debug* calls exist for the test suite/bring-up and may change or disappear. Number 25 is reserved.
Capability = what the process must hold (see `docs/SECURITY-PROFILES.md`); `-` = unrestricted. `tools/abi-check.sh` (part of `tools/test.sh`) fails if a
syscall number appears in the kernel but not in this table, or the reverse.

| nr | name | args | cap | status | notes |
|---|---|---|---|---|---|
| 1 | write_console | ptr, len | - | debug | raw console write; programs should `write(1, …)` |
| 2 | exit | status | - | stable | |
| 3 | sleep | ticks | - | stable | 10 ms ticks; interrupted by an unignored signal |
| 4 | ticks | | - | stable | |
| 5 | yield | | - | stable | |
| 6 | readfile | name, len, buf, cap | - | legacy | → file size; use open/read |
| 7 | getarg | buf, cap | - | stable | command-line argument string |
| 8 | getpid | | - | stable | |
| 9 | sbrk | n | - | stable | 16 MiB cap per process; error when RAM is exhausted |
| 10 | spawn | name, len, args, len | spawn | stable | → pid; console stdio |
| 11 | wait | pid | - | stable | → exit status (128+sig if killed, 139 on a fault) |
| 12 | getchar | | - | legacy | blocking console byte; use read(0) |
| 13 | readdir | index, buf, cap | - | legacy | flat listing; use readdir2 |
| 14 | spawn2 | name, len, args, len, stdio | spawn | stable | stdio = stdin \| stdout << 16, 0xffff = inherit |
| 15 | kill | pid, sig | signal (other pids) | stable | sig 0 = SIGKILL |
| 16 | taskinfo | index, buf, cap | - | stable | one `ps` line |
| 17 | sync | | sync | stable | commit a snapshot to disk now |
| 18 | fork | | spawn | stable | child sees 0 |
| 19 | exec | name, len, args, len | spawn | stable | returns only on failure |
| 20 | open | path, len, flags | fs (flags ≠ 0) | stable | 0 read, 1 write/truncate, 2 append |
| 21 | close | fd | - | stable | |
| 22 | read | fd, buf, len | net (sockets) | stable | 0 = EOF |
| 23 | write | fd, buf, len | fs (files), net (sockets) | stable | checked at use, not only at open |
| 24 | pipe | fds ptr | - | stable | |
| 26 | unlink | path, len | fs | stable | |
| 27 | mkdir | path, len | fs | stable | only under /home /state /tmp |
| 28 | chdir | path, len | - | stable | |
| 29 | getcwd | buf, cap | - | stable | |
| 30 | readdir2 | path, len, index, buf, cap | - | stable | `d|f size name` |
| 31 | rmdir | path, len | fs | stable | |
| 32 | signal | sig, handler, restorer | - | stable | SIGKILL cannot be caught |
| 33 | sigreturn | | - | stable | called by the restorer trampoline only |
| 40 | getrandom | buf, len | - | stable | ≤ 4096 bytes |
| 41 | time | | - | stable | Unix seconds, UTC |
| 50 | netinfo | buf, cap | net | stable | |
| 51 | udp_socket | port | net | stable | → fd |
| 52 | sendto | fd, ip, port, buf, len | net | stable | |
| 53 | recvfrom | fd, buf, cap, timeout, src | net | stable | |
| 54 | ping | ip, timeout | net | stable | |
| 55 | tcp_connect | ip, port | net | stable | → fd |
| 56 | tcp_listen | port | net | stable | → fd |
| 57 | tcp_accept | fd, timeout, peer | net | stable | → fd |
| 58 | setcaps | mask | - | stable | intersect only: capabilities can never be regained |
| 59 | getcaps | | - | stable | |
| 60 | klog | buf, cap, skip | log | stable | kernel log ring |
| 61 | sysinfo | buf, cap | - | stable | same text as `status` |
| 62 | poweroff | | power | stable | flushes the disk first |
| 63 | reboot | | power | stable | flushes the disk first |
| 65 | mount | dev, rw | mount | stable | mount FAT data disk `dev` at `/mnt/data`; rw=0 read-only, rw=1 read-write; fails if already mounted |
| 66 | umount | | mount | stable | fails while files on the volume are open for writing |
| 64 | getppid | | - | stable | parent pid; a process whose parent exits is adopted by `init` (or the kernel shell) |

Errors are not yet distinguished (single `u64::MAX`); an errno-style code space is a planned ABI v2 item, so programs must treat `u64::MAX` as "failed" only.
