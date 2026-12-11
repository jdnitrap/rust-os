#!/run/current-system/sw/bin/bash
# Regression suite: builds, boots QEMU scenarios, checks expected strings. Exit 0 = all pass.
cd "$(dirname "$0")/.."
[ "${SKIP_BUILD:-0}" = 1 ] || tools/build.sh
fail=0
check() { # name cmds extra gap expected...
  local name="$1" cmds="$2" extra="$3" gap="$4"; shift 4
  tools/qemu-run.sh "$cmds" "$extra" "$gap" > "/tmp/rustos-test-$name.log" 2>&1
  local bad=0
  for pat in "$@"; do
    grep -qF -- "$pat" "/tmp/rustos-test-$name.log" || { echo "  [$name] MISSING: $pat"; bad=1; }
  done
  [ $bad = 0 ] && echo "PASS $name" || { echo "FAIL $name (log: /tmp/rustos-test-$name.log)"; fail=1; }
}
check boot "" 1 0.5 "[BOOT]" "RUST OS v0.1.0" "HALT" "[GDT]" "[LONG]" "[MM] usable KiB=" "[GDT2+TSS]" "[IDT]" "[BP-RETURNED]" "[IRQ ON]"
check kernel "ticks;;vec;;frame;;int3;;sleep;;df" 2 0.5 "vec len=1000 sum=332833500 box=42" "reuse 0x" "[BP]" "woke after ticks=100" "EXCEPTION vec=0x0000000000000008"
check fs "ls;;cat etc/motd;;run hello world;;run cat etc/hello.txt" 2 0.7 "bin/hello" "Welcome to RustOS." "Hello from a real ELF user program!" "args: world" "hello from hello.txt"
check sched "spawn;;ps" 4 0.5 "[A] step 4" "[B] step 4" "[C] step 4"
check isolation "run evil;;run cli;;run badptr;;run nosuch" 2 0.6 "PAGE FAULT addr=0x0000000000100000 err=0x0000000000000005" "EXCEPTION vec=0x000000000000000d" "returned 999" "run: no such program"
check multi "run count 3;;run count 3;;run count 3" 4 0.3 "count 3/3"
check usersh "fg sh;;ls;;echo hi there;;pid;;memtest;;count 2;;nosuchprog;;exit;;ps" 4 1.0 "RustOS user shell" "hello" "hi there" "pid " "256 KiB heap pattern OK" "oversize sbrk refused" "count 2/2" "nosuchprog: not found"
check redirect "fg sh;;echo alpha beta > t1;;cat t1;;echo gamma >> t1;;cat t1;;ls;;rm t1;;cat t1;;exit" 3 0.8 "alpha beta" "gamma" "bin/wc" "cat: no such file"
check pipes "fg sh;;seq 5 | wc;;echo hello world | upper;;seq 3 | upper | wc;;echo piped > p1;;cat p1 | upper;;exit" 4 0.8 "5 5 10" "HELLO WORLD" "3 3 6" "PIPED"
check kill "fg sh;;forever &;;busy &;;ps;;kill 2;;kill 3;;ps;;kill 99;;echo done;;exit" 3 0.9 "2 forever sleep" "3 busy" "2 forever dead" "3 busy dead" "kill: no such process" "done"
CC="$(printf '\003')"
check ctrlc2 "fg sh;;busy &;;forever;;$CC;;echo survived;;ps;;exit" 3 1.3 "^C" "survived" "busy dead"
check ctrlc3 "fg sh;;forever | wc;;$CC;;cat;;$CC;;echo ok;;busy | upper;;$CC;;echo ok2;;exit;;mem;;ps" 2 1.2 "^C" "ok" "ok2" "frames allocated=1" "wc reaped" "cat reaped" "upper reaped"
check mm "heaptest;;frametest;;mem" 2 0.8 "integrity=1 free_restored=1" "aligned_and_intact=1 distinct=1 counts_restored=1 reuse=1" "heap used B="
check kguard "stackov;;ps" 2 1.5 "overflow thread: recursing" "EXCEPTION vec=0x0000000000000008" "thread killed" "overflow reaped"
check userproofs "fg sh;;cpl;;syserr;;fstest;;stackov;;ps;;exit" 3 1.0 "cpl 3" "syserr: 24/24 ok" "fstest OK" "PAGE FAULT addr=0x000000007fef" "stackov dead"
check ud2 "ud2" 1 0.8 "EXCEPTION vec=0x0000000000000006"
check panic "panic" 1 0.8 "PANIC: panicked at kernel/src/os/shell.rs" "test panic 42"

# timer rate: two uptime reads 3 s of wall clock apart must differ by ~300 ticks (100 Hz)
tools/qemu-run.sh "uptime;;ps;;uptime" 1 1.5 > /tmp/rustos-test-timer.log 2>&1
t=($(grep -o 'ticks=0x[0-9a-f]*' /tmp/rustos-test-timer.log | sed 's/ticks=//'))
if [ ${#t[@]} -ge 2 ]; then
  d=$(( ${t[1]} - ${t[0]} ))
  if [ $d -ge 270 ] && [ $d -le 330 ]; then echo "PASS timer ($d ticks in ~3 s)"; else echo "FAIL timer ($d ticks in ~3 s, want ~300)"; fail=1; fi
else echo "FAIL timer (no uptime output)"; fail=1; fi

# keyboard: real PS/2 scancodes through the QEMU monitor reach the kernel shell
tools/keytest.sh u p t i m e ret h e l p ret > /dev/null 2>&1
if grep -q "ticks=0x" /tmp/rustos-keytest.log && grep -q "commands: help" /tmp/rustos-keytest.log; then echo "PASS keyboard"; else echo "FAIL keyboard (log: /tmp/rustos-keytest.log)"; fail=1; fi

# VGA text memory (0xb8000) holds the boot banner
tools/vgatest.sh > /tmp/rustos-vgatest.log 2>&1
if grep -q "^\[BOOT\]" /tmp/rustos-vgatest.log && grep -q "^RUST OS v0.1.0" /tmp/rustos-vgatest.log && grep -q "^\[IDT\]\|^\[LONG\]" /tmp/rustos-vgatest.log; then echo "PASS vga"; else echo "FAIL vga (log: /tmp/rustos-vgatest.log)"; fail=1; fi

# virtio-blk + persistence across boots
DISK=/tmp/rustos-test-disk.img; rm -f $DISK; dd if=/dev/zero of=$DISK bs=1M count=8 2>/dev/null
export RUSTOS_DISK=$DISK
check blk "blkinfo;;blktest" 1 0.8 "[BLK] virtio-blk: 16384 sectors" "[FS] loaded 0 file(s) from disk" "blktest: rw_ok=1 out_of_range_rejected=1"
check persist1 "fg sh;;echo persisted > keep.txt;;seq 100 > nums.txt;;sync;;exit" 2 0.8 "synced 2 file(s)"
check persist2 "cat keep.txt;;fg sh;;cat nums.txt | wc;;exit" 2 0.8 "[FS] loaded 2 file(s) from disk" "persisted" "100 100 292"
printf '\xff' | dd of=$DISK bs=1 seek=515 conv=notrunc 2>/dev/null
check corrupt "cat keep.txt" 1 0.8 "[FS] disk load failed: checksum mismatch" "cat: no such file"
unset RUSTOS_DISK; rm -f $DISK
check nodisk "sync;;blkinfo" 1 0.8 "[BLK] no virtio-blk device" "sync failed: no block device"

check nomem "mem" 1 0.5 "heap used B="
[ $fail = 0 ] && echo "ALL PASS" || echo "SOME FAILED"
exit $fail
