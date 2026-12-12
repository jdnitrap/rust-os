#!/run/current-system/sw/bin/bash
# ABI hygiene: every syscall number dispatched by the kernel must be documented in docs/ABI.md and vice versa.
cd "$(dirname "$0")/.."
code=$(grep -oE "^        [0-9]+( \| [0-9]+)* =>" kernel/src/os/user.rs | tr -d ' =>' | tr '|' '\n' | sort -un)
doc=$(grep -oE "^\| [0-9]+ \|" docs/ABI.md | tr -d '| ' | sort -un)
missing=$(comm -23 <(echo "$code") <(echo "$doc") | tr '\n' ' ')
extra=$(comm -13 <(echo "$code") <(echo "$doc") | tr '\n' ' ')
# every syscall touches user memory only through usermem (copy_from_user / copy_to_user / user_bytes / user_string)
raw=$(grep -nE "(from_raw_parts(_mut)?|copy_nonoverlapping|read_volatile|write_volatile|read_unaligned|write_unaligned)\([^;]*\ba[1-5]\b" kernel/src/os/user.rs | grep -v "^.*//")
if [ -n "$raw" ]; then echo "FAIL abi: raw user-pointer access in user.rs (must go through usermem):"; echo "$raw"; exit 1; fi
if [ -z "$missing" ] && [ -z "$extra" ]; then echo "PASS abi ($(echo "$code" | wc -l) syscalls documented in docs/ABI.md; no raw user-pointer access outside usermem)"; exit 0; fi
[ -n "$missing" ] && echo "FAIL abi: in the kernel but not in docs/ABI.md: $missing"
[ -n "$extra" ] && echo "FAIL abi: in docs/ABI.md but not in the kernel: $extra"
exit 1
