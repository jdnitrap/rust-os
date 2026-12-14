#!/run/current-system/sw/bin/bash
# Regression suite: builds, boots QEMU scenarios, checks expected strings. Exit 0 = all pass.
cd "$(dirname "$0")/.."
[ "${SKIP_BUILD:-0}" = 1 ] || tools/build.sh
fail=0
want() { [ -z "$ONLY" ] || [[ "$1" =~ $ONLY ]]; }  # does the ONLY filter select this scenario?
check() { # name cmds extra gap expected...
  if [ -n "$ONLY" ] && ! [[ "$1" =~ $ONLY ]]; then return; fi
  local name="$1" cmds="$2" extra="$3" gap="$4"; shift 4
  tools/qemu-run.sh "$cmds" "$extra" "$gap" > "/tmp/rustos-test-$name.log" 2>&1
  local bad=0
  for pat in "$@"; do
    grep -qF -- "$pat" "/tmp/rustos-test-$name.log" || { echo "  [$name] MISSING: $pat"; bad=1; }
  done
  [ $bad = 0 ] && echo "PASS $name" || { echo "FAIL $name (log: /tmp/rustos-test-$name.log)"; fail=1; }
}
check boot "" 1 0.5 "[BOOT]" "RUST OS v0.1.0" "HALT" "[GDT]" "[LONG]" "[MM] usable KiB=" "[GDT2+TSS]" "[IDT]" "[BP-RETURNED]" "[IRQ ON]"
check kernel "ticks;;vec;;frame;;int3;;sleep;;df" 2 0.5 "vec len=1000 sum=332833500 box=42" "reuse 0x" "[BP]" "woke after ticks=" "EXCEPTION vec=0x0000000000000008"
if want kernel; then
  # Under SMP, timer has ±1 tick variance; allow 100 or 101
  if grep -qE "woke after ticks=(100|101)" /tmp/rustos-test-kernel.log; then
    echo "PASS kernel-sleep-ticks (SMP variance OK)"
  else
    echo "FAIL kernel-sleep-ticks (expected ticks=100 or 101)"
    fail=1
  fi
fi
check fs "ls bin;;cat etc/motd;;run hello world;;run cat etc/hello.txt" 2 0.7 "hello  " "Welcome to RustOS." "Hello from a real ELF user program!" "args: world" "hello from hello.txt"
check sched "spawn;;ps" 4 0.5 "[A] step 4" "[B] step 4" "[C] step 4"
check isolation "run evil;;run cli;;run badptr;;run nosuch" 2 0.6 "PAGE FAULT addr=0x0000000000100000 err=0x0000000000000004" "EXCEPTION vec=0x000000000000000d" "returned 999" "run: no such program"
check multi "run count 3;;run count 3;;run count 3" 4 0.3 "count 3/3"
check usersh "fg sh;;ls /bin;;echo hi there;;pid;;memtest;;count 2;;nosuchprog;;exit;;ps" 4 1.0 "RustOS user shell" "hello" "hi there" "pid " "256 KiB heap pattern OK" "oversize sbrk refused" "count 2/2" "nosuchprog: not found"
check redirect "fg sh;;cd /tmp;;echo alpha beta > t1;;cat t1;;echo gamma >> t1;;cat t1;;ls;;rm t1;;cat t1;;exit" 3 0.8 "alpha beta" "gamma" "t1" "cat: no such file"
check pipes "fg sh;;seq 5 | wc;;echo hello world | upper;;seq 3 | upper | wc;;cd /tmp;;echo piped > p1;;cat p1 | upper;;exit" 4 0.8 "5 5 10" "HELLO WORLD" "3 3 6" "PIPED"
check kill "fg sh;;forever &;;busy &;;ps;;kill 3;;kill 4;;ps;;kill 99;;echo done;;exit" 3 0.9 "3 forever sleep" "4 busy" "3 forever dead" "4 busy dead" "kill: no such process" "done"  # pids: 0 shell, 1 net, 2 sh
CC="$(printf '\003')"
check ctrlc2 "fg sh;;busy &;;forever;;$CC;;echo survived;;ps;;exit" 3 1.3 "^C" "survived" "busy dead"
check ctrlc3 "mem;;fg sh;;forever | wc;;$CC;;cat;;$CC;;echo ok;;busy | upper;;$CC;;echo ok2;;exit;;mem;;ps" 2 1.2 "^C" "ok" "ok2" "frames left="
if want ctrlc3; then
  a=$(grep -o 'frames left=[0-9]*' /tmp/rustos-test-ctrlc3.log | sed -n 1p); b=$(grep -o 'frames left=[0-9]*' /tmp/rustos-test-ctrlc3.log | sed -n 2p)
  if [ -n "$a" ] && [ "$a" = "$b" ]; then echo "PASS ctrlc3-frames (killed pipelines released every frame: $a before and after)"; else echo "FAIL ctrlc3-frames ($a vs $b)"; fail=1; fi
  if grep -qE '^[0-9]+ (forever|busy|wc|cat|upper) (run|sleep)' /tmp/rustos-test-ctrlc3.log; then echo "FAIL ctrlc3-dead (a killed program is still alive)"; fail=1; else echo "PASS ctrlc3-dead (no killed program is still running)"; fi
fi
check mm "heaptest;;frametest;;mem" 2 0.8 "integrity=1 free_restored=1" "aligned_and_intact=1 distinct=1 counts_restored=1 reuse=1" "heap used B="
check kguard "stackov;;ps" 2 1.5 "overflow thread: recursing" "EXCEPTION vec=0x0000000000000008" "thread killed" "overflow reaped"
check userproofs "fg sh;;cpl;;syserr;;fstest;;stackov;;ps;;exit" 3 1.0 "cpl 3" "syserr: 24/24 ok" "fstest OK" "PAGE FAULT addr=0x000000007fef" "thread killed"
check ud2 "ud2" 1 0.8 "EXCEPTION vec=0x0000000000000006"
check panic "panic" 1 0.8 "PANIC: panicked at kernel/src/os/shell.rs" "test panic 42" "[mem] heap used" "-- last"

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

# virtio-blk + persistence across boots (file counts include the shell's /home/.history)
DISK=/tmp/rustos-test-disk.img; rm -f $DISK; dd if=/dev/zero of=$DISK bs=1M count=8 2>/dev/null
export RUSTOS_DISK=$DISK
check blk "blkinfo;;blktest" 1 0.8 "[BLK] virtio-blk: 16384 sectors" "[FS] loaded 0 file(s) from disk" "blktest: rw_ok=1 out_of_range_rejected=1"
check persist1 "fg sh;;cd /home;;echo persisted > keep.txt;;seq 100 > nums.txt;;sync;;exit" 2 0.8 "file(s)"   # file counts also include /home/.history and /state/klog, so assert content, not an exact count
check persist2 "cat home/keep.txt;;fg sh;;cat /home/nums.txt | wc;;exit" 2 0.8 "[FS] loaded " "persisted" "100 100 292"
# corrupt the first payload sector of BOTH snapshot slots (sector 2, and sector 2+R with R=(16384-2)/2=8191): no valid snapshot is left
printf '\xff' | dd of=$DISK bs=1 seek=$((2*512+3)) conv=notrunc 2>/dev/null
printf '\xff' | dd of=$DISK bs=1 seek=$((8193*512+3)) conv=notrunc 2>/dev/null
check corrupt "cat home/keep.txt" 1 0.8 "[FS] disk load failed: checksum mismatch" "cat: no such file"
unset RUSTOS_DISK; rm -f $DISK
check nodisk "sync;;blkinfo" 1 0.8 "[BLK] no virtio-blk device" "sync failed: no block device"

check dirs "fg sh;;mkdir home/a;;cd /home/a;;pwd;;echo hi > f1;;ls;;cd ..;;pwd;;cp a/f1 a/f2;;cat a/f2;;mv a/f2 g;;ls a;;ls;;rmdir a;;rm a/f1;;rmdir a;;ls;;cd /etc;;cat motd;;cd nosuch;;mkdir /etc/x;;echo no > /etc/motd;;echo no > /toplevel;;ls /;;cd /bin/..;;pwd;;cat ../etc/hello.txt;;exit" 3 0.7 "/home/a" "hi" "a/" "rmdir: failed" "Welcome to RustOS." "cd: no such directory" "mkdir: cannot create directory" "sh: cannot open /etc/motd" "state/" "tmp/" "hello from hello.txt"
DISK=/tmp/rustos-test-disk2.img; rm -f $DISK; dd if=/dev/zero of=$DISK bs=1M count=8 2>/dev/null; export RUSTOS_DISK=$DISK
check dirpersist1 "fg sh;;mkdir home/keep;;mkdir home/keep/sub;;echo deep > home/keep/sub/file;;echo scratch > tmp/gone;;sync;;exit" 2 0.8 "file(s)"
check dirpersist2 "fg sh;;ls home/keep;;cat home/keep/sub/file;;ls tmp;;exit" 2 0.8 "sub/" "deep"
unset RUSTOS_DISK; rm -f $DISK

check dfheap "doublefree" 1 0.8 "freed once, freeing again..." "PANIC: panicked at" "heap: double free or overlapping free"
check dfframe "doubleframe" 1 0.8 "PANIC: panicked at" "frame: double free of"

check fork "fg sh;;forktest;;ps;;exit" 4 1.0 "child: x=2" "parent: x=1 (child changed its copy)" "parent: pipe got \"hi from child\"" "parent: child exit status 7" "hello from exec in a forked child" "parent: exec child status 0" "8 children, exit status sum=28"
check signals "fg sh;;sigtest;;exit" 6 1.5 "PASS self signal" "PASS caught SIGTERM" "PASS default SIGINT kills" "PASS ignored SIGTERM, SIGKILL works" "PASS signal into a spinning process" "PASS sleep interrupted by signal" "PASS kill missing pid fails" "PASS catching SIGKILL refused" "sigtest: done"
check forkleak "fg sh;;forktest;;exit;;mem;;fg sh;;forktest;;forktest;;forktest;;forktest;;exit;;mem" 5 1.5 "8 children, exit status sum=28" "heap used B="
if want forkleak; then
a=$(grep -o 'frames left=[0-9]*' /tmp/rustos-test-forkleak.log | sed -n 1p); b=$(grep -o 'frames left=[0-9]*' /tmp/rustos-test-forkleak.log | sed -n 2p)
if [ -n "$a" ] && [ "$a" = "$b" ]; then echo "PASS forkleak-frames ($a before and after 4 more forktest runs)"; else echo "FAIL forkleak-frames ($a vs $b)"; fail=1; fi
fi

# wall clock vs host clock, and entropy sanity
H0=$(date -u +%s)
tools/qemu-run.sh "date;;fg sh;;date;;rand;;exit" 2 1.0 > /tmp/rustos-test-time.log 2>&1
H1=$(date -u +%s)
g=$(grep -oE '^[0-9]{10} ' /tmp/rustos-test-time.log | head -1 | tr -d ' ')
u=$(grep -oE '^[0-9]{10} [0-9]{4}-' /tmp/rustos-test-time.log | tail -1 | cut -d' ' -f1)
ones=$(grep -o 'ones=[0-9]*' /tmp/rustos-test-time.log | cut -d= -f2)
if [ -n "$g" ] && [ -n "$u" ] && [ $g -ge $((H0 - 3)) ] && [ $g -le $((H1 + 3)) ] && [ $u -ge $g ] && [ $((u - g)) -le 10 ] \
   && [ -n "$ones" ] && [ $ones -gt 3800 ] && [ $ones -lt 4400 ] && grep -q "distinct=yes" /tmp/rustos-test-time.log && grep -q "^\[TIME\]" /tmp/rustos-test-time.log; then
  echo "PASS time+entropy (guest $g within host $H0..$H1; ones=$ones/8192)"
else echo "FAIL time+entropy (guest=$g user=$u host=$H0..$H1 ones=$ones; log: /tmp/rustos-test-time.log)"; fail=1; fi

check nx_stack "fg sh;;nxtest stack;;exit" 2 0.8 "executing from the stack" "PAGE FAULT" "err=0x0000000000000015"
check nx_heap "fg sh;;nxtest heap;;exit" 2 0.8 "executing from the heap" "err=0x0000000000000015"
check nx_data "fg sh;;nxtest data;;exit" 2 0.8 "executing from .data" "err=0x0000000000000015"
check nx_ok "fg sh;;nxtest;;exit" 2 0.8 "normal code executes fine"

# kernel audit budgets (size + unsafe + static mut)
if tools/audit.sh --check > /tmp/rustos-audit.log 2>&1; then echo "PASS audit ($(grep TOTAL /tmp/rustos-audit.log))"; else echo "FAIL audit (see /tmp/rustos-audit.log)"; fail=1; fi

# ---- networking (QEMU user-mode net: guest 10.0.2.15, host = 10.0.2.2) ----
mkdir -p /tmp/rustos-httpdir; printf 'hello from the host web server\nline two\n' > /tmp/rustos-httpdir/test.txt
python3 tools/udp-echo-server.py 17007 300 >/dev/null 2>&1 & NET_UDP=$!
(cd /tmp/rustos-httpdir && exec python3 -m http.server 18080 --bind 0.0.0.0 >/tmp/rustos-httpserver.log 2>&1) & NET_HTTP=$!
sleep 1
check net "fg sh;;ifconfig;;ping 10.0.2.2;;udpecho 10.0.2.2 17007 hello from rustos;;nslookup localhost;;exit" 6 2.0 "ip=10.0.2.15" "mask=255.255.255.0 gw=10.0.2.2" "4/4 replies" "ECHO:hello from rustos" "localhost -> 127.0.0.1"
check tcp "fg sh;;httpget 10.0.2.2 18080 /test.txt;;httpget 10.0.2.2 18080 /nosuch;;httpget 10.0.2.2 1 /x;;httpget 10.0.2.2 18080 /test.txt | wc;;exit" 6 2.5 "HTTP/1.0 200 OK" "hello from the host web server" "line two" "HTTP/1.0 404 File not found" "httpget: connect failed" "[httpget:"
# DNS beyond localhost: the guest's answer for a real name must be one the host resolver also gives (QEMU forwards 10.0.2.3 to the host)
check dns "fg sh;;nslookup example.com;;nslookup no-such-host.invalid;;nslookup localhost;;exit" 6 2.5 "nslookup: no A record (rcode 3)" "localhost -> 127.0.0.1"
if want dns; then
HOSTIPS=$(getent ahostsv4 example.com 2>/dev/null | awk '{print $1}' | sort -u)
GUESTIP=$(grep -o '^example.com -> [0-9.]*' /tmp/rustos-test-dns.log | awk '{print $3}')
if [ -z "$HOSTIPS" ]; then echo "SKIP dns-real (the host cannot resolve example.com; only localhost/NXDOMAIN were checked)";
elif [ -n "$GUESTIP" ] && echo "$HOSTIPS" | grep -qx "$GUESTIP"; then echo "PASS dns-real (guest: example.com -> $GUESTIP, among host answers: $(echo $HOSTIPS))";
else echo "FAIL dns-real (guest=$GUESTIP host=$(echo $HOSTIPS))"; fail=1; fi
fi
check capfd "fg -c net,fs,spawn sh;;capdrop 10.0.2.2 18080;;exit" 4 1.5 "write after dropping net: denied" "read after dropping net: denied"
kill $NET_UDP $NET_HTTP 2>/dev/null; wait $NET_UDP $NET_HTTP 2>/dev/null
RUSTOS_NET_ARGS=" " tools/qemu-run.sh "ifconfig;;ping 10.0.2.2" 1 0.8 > /tmp/rustos-test-nonet2.log 2>&1
if grep -q "no virtio-net device" /tmp/rustos-test-nonet2.log && grep -q "no network device" /tmp/rustos-test-nonet2.log; then echo "PASS nonet (graceful without a NIC)"; else echo "FAIL nonet"; fail=1; fi

# guest HTTP server reached from the host through QEMU port forwarding
if want httpd; then
rm -f /tmp/rustos-httpd-host.log
( sleep 9; python3 - <<'P' > /tmp/rustos-httpd-host.log 2>&1
import urllib.request, urllib.error
for path in ("/etc/motd", "/etc/hello.txt", "/nosuch"):
    try:
        r = urllib.request.urlopen("http://127.0.0.1:18081" + path, timeout=10)
        print("OK", path, r.status, repr(r.read()[:40]))
    except urllib.error.HTTPError as e:
        print("HTTP", path, e.code)
    except Exception as e:
        print("ERR", path, e)
P
) &
HOSTFETCH=$!
RUSTOS_NET_ARGS="-netdev user,id=n0,hostfwd=tcp:127.0.0.1:18081-:8080 -device virtio-net-pci,netdev=n0" \
  check httpd "fg sh;;httpd 8080 3;;exit" 16 0.5 "httpd: listening on port 8080" "GET /etc/motd" "GET /etc/hello.txt" "GET /nosuch"
wait $HOSTFETCH
if grep -q "OK /etc/motd 200 b'Welcome to RustOS" /tmp/rustos-httpd-host.log && grep -q "OK /etc/hello.txt 200" /tmp/rustos-httpd-host.log && grep -q "HTTP /nosuch 404" /tmp/rustos-httpd-host.log; then echo "PASS httpd-from-host"; else echo "FAIL httpd-from-host (log: /tmp/rustos-httpd-host.log)"; cat /tmp/rustos-httpd-host.log; fail=1; fi
fi

# M11: declarative generations (build -> boot -> rollback -> verify)
if [ -z "$ONLY" ] || [[ "gen" =~ $ONLY ]]; then
  tools/gen-test.sh > /tmp/rustos-test-gen.log 2>&1 || fail=1
  cat /tmp/rustos-test-gen.log | grep -E "^(PASS|FAIL)"
fi

# M12: capabilities + strict/compat profiles
if [ -z "$ONLY" ] || [[ "sec" =~ $ONLY ]]; then
  tools/sec-test.sh > /tmp/rustos-test-sec.log 2>&1 || fail=1
  grep -E "^(PASS|FAIL)" /tmp/rustos-test-sec.log
fi

check observe "status;;dmesg;;fg sh;;status;;dmesg;;uptime;;exit" 4 1.0 "[READY] rustos generation dev profile compat" "RustOS v0.1.0  host=rustos generation=dev profile=compat" "memory: " "net: mac=" "disk: " "[SEC] profile compat" "[BLK] no virtio-blk device" "up 0h 0m"

# feels-real: boot into the login shell, work, poweroff, roll back/forward with /home surviving; then a short soak
if want daily; then
  tools/daily-test.sh > /tmp/rustos-test-daily.log 2>&1 || fail=1
  grep -E "^(PASS|FAIL)" /tmp/rustos-test-daily.log
fi
if want soak; then
  tools/soak.sh 2 20 > /tmp/rustos-test-soak.log 2>&1 || fail=1
  grep -E "^(PASS|FAIL|SOAK)" /tmp/rustos-test-soak.log
fi

# shell feel: line editing, history, completion, quoting, variables, globbing, control operators, scripts
UP=$(printf '\033[A'); LEFT=$(printf '\033[D'); TAB=$(printf '\t'); CU=$(printf '\025')
check shellfeel "fg sh;;echo hello world;;x=42;;echo \$x \$?;;echo \"a  b\" 'c \$x';;$UP;;echo abcdef${LEFT}${LEFT}${LEFT}XYZ;;cat /etc/mo${TAB};;mkdir /tmp/g;;touch /tmp/g/a1;;touch /tmp/g/a2;;touch /tmp/g/b1;;echo /tmp/g/a*;;ls /tmp/g/b*;;nosuch || echo recovered;;echo a && echo b;;echo one ; echo two;;echo 'echo from script; x=7; echo x is \$x' > /tmp/s.sh;;sh /tmp/s.sh;;source /tmp/s.sh;;echo x=\$x;;history;;echo junk${CU}echo cleared;;exit" 4 0.7 "hello world" "42 0" "a  b c \$x" "abcXYZdef" "Welcome to RustOS." "/tmp/g/a1 /tmp/g/a2" "/tmp/g/b1" "sh: nosuch: not found" "recovered" "from script" "x is 7" "x=7" "echo 'echo from script; x=7; echo x is \$x' > /tmp/s.sh" "cleared"
if want shellfeel; then
  n=$(grep -c '^a  b c \$x$' /tmp/rustos-test-shellfeel.log)
  if [ "$n" -ge 2 ]; then echo "PASS shellfeel-history (Up arrow recalled and re-ran the previous command: $n runs)"; else echo "FAIL shellfeel-history (only $n runs of the quoted echo)"; fail=1; fi
  if grep -qx 'junk' /tmp/rustos-test-shellfeel.log; then echo "FAIL shellfeel-kill (Ctrl-U did not discard the typed text)"; fail=1; else echo "PASS shellfeel-kill (Ctrl-U discarded the line)"; fi
fi
check filters "fg sh;;seq 12 | tail -n 3;;seq 100 | grep 7 | head -n 4;;seq 5 | grep -v 3 | wc;;ls /bin | sort | head -n 3;;seq 20 | sort -n -r | head -n 2;;echo b > /tmp/u; echo a >> /tmp/u; echo a >> /tmp/u; sort /tmp/u | uniq -c;;echo teed | tee /tmp/t1;;cat /tmp/t1;;grep -i HELLO /etc/hello.txt;;exit" 4 0.8 "12" "37" "4 4 8" "badptr" "bump" "2 a" "1 b" "teed" "hello from hello.txt"
# PS/2 arrow keys (extended scancodes) reach the shell as ANSI sequences
if want keyboard; then
  tools/keytest.sh f g spc s h ret e c h o spc a g a i n ret up ret > /dev/null 2>&1
  c=$(grep -c '^again$' /tmp/rustos-keytest.log)
  if [ "$c" -ge 2 ]; then echo "PASS keyboard-arrows (PS/2 Up recalled the last command: $c runs)"; else echo "FAIL keyboard-arrows ($c runs; log: /tmp/rustos-keytest.log)"; fail=1; fi
fi

# big RAM: frames above the old 1 GiB ceiling (2 GiB) and above the 4 GiB PCI hole (5 GiB), top-down allocation puts
# user pages, page tables and DMA rings/buffers there from the very first allocation
for M in 2048 5120; do
  if want bigmem; then
    BD=/tmp/rustos-test-bigdisk-$M.img; rm -f $BD; dd if=/dev/zero of=$BD bs=1M count=8 2>/dev/null
    RUSTOS_MEM=$M RUSTOS_DISK=$BD check bigmem$M "mem;;frametest;;vec;;fg sh;;forktest;;memtest;;syserr;;stress 12;;echo big$M > /home/b;;ping 10.0.2.2;;poweroff" 14 1.2 "[MM] direct map:" "aligned_and_intact=1 distinct=1 counts_restored=1" "vec len=1000" "8 children, exit status sum=28" "256 KiB heap pattern OK" "syserr: 24/24 ok" "stress: no frame leak" "4/4 replies" "[POWER] synced"
    RUSTOS_MEM=$M RUSTOS_DISK=$BD check bigmem$M-reboot "cat home/b;;mem" 2 0.8 "big$M" "[FS] loaded"
    hi=$(grep -o 'highest=0x[0-9a-f]*' /tmp/rustos-test-bigmem$M.log | head -1 | sed 's/highest=0x//')
    if [ ${#hi} -ge 8 ] && [ $((16#$hi)) -gt $((1<<30)) ]; then echo "PASS bigmem$M-above-1GiB (frames used at 0x$hi)"; else echo "FAIL bigmem$M-above-1GiB (highest frame 0x$hi is not above 1 GiB)"; fail=1; fi
    if [ $M = 5120 ]; then
      if [ ${#hi} -ge 9 ] && [ $((16#$hi)) -gt $((1<<32)) ]; then echo "PASS bigmem5120-above-4GiB (frames used at 0x$hi)"; else echo "FAIL bigmem5120-above-4GiB (highest frame 0x$hi)"; fail=1; fi
    fi
    rm -f $BD
  fi
done

check wx "wxtext;;wxrodata;;wxheap;;wxstack;;ps;;mem" 2 1.2 "[MM] kernel W^X" "writing to kernel text" "writing to kernel rodata" "executing from the kernel heap" "executing from a kernel stack" "err=0x0000000000000003" "err=0x0000000000000011" "frames allocated="
if want wx; then
  n=$(grep -c "thread killed" /tmp/rustos-test-wx.log)
  if [ "$n" = 4 ] && ! grep -q "HOLE" /tmp/rustos-test-wx.log; then echo "PASS wx-all-blocked (4 of 4 forbidden kernel accesses faulted, no HOLE)"; else echo "FAIL wx-all-blocked ($n kills; log: /tmp/rustos-test-wx.log)"; fail=1; fi
fi

# crash consistency: power cut mid-sync must leave the previous snapshot intact; the autosync window is short
if want crash; then
  CD=/tmp/rustos-test-crash.img; rm -f $CD; dd if=/dev/zero of=$CD bs=1M count=8 2>/dev/null
  RUSTOS_DISK=$CD check crash1 "autosync off;;fg sh;;echo v1 > /home/f;;sync;;echo v2 > /home/f;;exit;;syncfail 1" 3 0.9 "synced" "syncfail: simulated power loss before commit" "[POWER] hard reset now"
  RUSTOS_DISK=$CD check crash2 "cat home/f;;autosync off;;fg sh;;echo v3 > /home/f;;exit;;syncfail commit" 3 0.9 "[FS] loaded" "v1" "syncfail: completed"
  RUSTOS_DISK=$CD check crash3 "cat home/f" 1 0.8 "[FS] loaded" "v3"
  if grep -q "disk load failed" /tmp/rustos-test-crash2.log /tmp/rustos-test-crash3.log; then echo "FAIL crash-atomic (a snapshot was lost or torn)"; fail=1; else echo "PASS crash-atomic (power cut before the commit record kept the previous snapshot; a cut after it kept the new one)"; fi
  rm -f $CD; CD=/tmp/rustos-test-crash-auto.img; dd if=/dev/zero of=$CD bs=1M count=8 2>/dev/null
  # no explicit sync and no poweroff: QEMU is killed by the test timeout, so only the background sync can have saved the file
  RUSTOS_DISK=$CD check crashauto1 "fg sh;;echo autosaved > /home/c;;exit;;sleep;;sleep" 1 1.0 "RustOS user shell"
  RUSTOS_DISK=$CD check crashauto2 "cat home/c" 1 0.8 "autosaved"
  rm -f $CD
fi

# OOM / limit honesty: abuse gets clear errors and full recovery, never a kernel panic (default 256 MiB guest)
check oom "fg sh;;forkbomb;;memhog;;exit;;mem;;fg sh;;forkbomb;;memhog;;exit;;mem;;ps" 24 1.5 "children created, then fork was refused" "forkbomb: recovered, fork works again" "memhog:" "frames left="
if want oom; then
  # steady state: the first round may consume a frame once (a kernel page table for a newly used heap region); a LEAK would keep growing
  a=$(grep -o 'frames left=[0-9]*' /tmp/rustos-test-oom.log | sed -n 1p); b=$(grep -o 'frames left=[0-9]*' /tmp/rustos-test-oom.log | sed -n 2p)
  if [ -n "$a" ] && [ "$a" = "$b" ]; then echo "PASS oom-recovered (no per-round leak: $a after round 1 and after round 2 of fork bomb + 384 MiB memory hog)"; else echo "FAIL oom-recovered ($a vs $b)"; fail=1; fi
  if grep -qE "PANIC|EXCEPTION vec" /tmp/rustos-test-oom.log; then echo "FAIL oom-no-panic (kernel panicked or faulted under abuse)"; fail=1; else echo "PASS oom-no-panic (kernel stayed up under a fork bomb and a 384 MiB memory request on a 256 MiB guest)"; fi
  if grep -q "were refused" /tmp/rustos-test-oom.log && ! grep -q " 0 were refused" /tmp/rustos-test-oom.log; then echo "PASS oom-refused (the memory hog was told no by sbrk once RAM ran out)"; else echo "FAIL oom-refused (no child was refused: guest too big or sbrk lies)"; fail=1; fi
fi

# flight recorder + persistent kernel log
check events "events 5;;fg sh;;evil;;cli;;exit;;events 30" 3 0.9 "-- last" "spawn" "fault" "exit"
if want klog; then
  KD=/tmp/rustos-test-klog.img; rm -f $KD; dd if=/dev/zero of=$KD bs=1M count=8 2>/dev/null
  RUSTOS_DISK=$KD check klog1 "fg sh;;echo firstboot-marker;;exit;;poweroff" 4 1.0 "firstboot-marker" "[POWER] synced"
  RUSTOS_DISK=$KD check klog2 "cat state/klog" 1 0.8 "=== boot" "[BOOT]" "firstboot-marker" "[POWER] powering off"
  rm -f $KD; KD=/tmp/rustos-test-klog-crash.img; dd if=/dev/zero of=$KD bs=1M count=8 2>/dev/null
  # killed (no poweroff, no sync): the ~5 s background log flush must still have saved the boot's log
  RUSTOS_DISK=$KD check klogcrash1 "fg sh;;echo crashboot-marker;;exit;;sleep;;sleep;;sleep;;sleep;;sleep;;sleep;;sleep" 1 1.0 "crashboot-marker"
  RUSTOS_DISK=$KD check klogcrash2 "cat state/klog" 1 0.8 "[BOOT]" "=== boot" "crashboot-marker"
  rm -f $KD
fi

check syscall "fg sh;;sysenter;;exit" 3 1.0 "(agree)" "2000 mixed syscall/int80 round trips ok" "bogus user rsp works"

# init supervision: a login program that dies at once must not spin forever; init gives up and the kernel shell takes over
if want initloop; then
  export RUSTOS_STATE=/tmp/rustos-initloop-state RUSTOS_BUILD="${RUSTOS_BUILD:-$(cd "$(dirname "$0")/.." && pwd)}"
  chmod -R u+w "$RUSTOS_STATE" 2>/dev/null; rm -rf "$RUSTOS_STATE"
  printf 'hostname = "loop"\nsecurity.default = "compat"\nboot.menu_timeout = 0\ninit = "hello"\npackages = ["hello", "status", "ps"]\n' > /tmp/rustos-initloop.rustos
  python3 tools/rustos-build build /tmp/rustos-initloop.rustos >/dev/null && tools/gen-iso.sh >/dev/null
  RUSTOS_ISO="$RUSTOS_STATE/generations.iso" tools/qemu-run.sh "status;;ps" 8 1.0 > /tmp/rustos-test-initloop.log 2>&1
  if grep -q "crash-looping; giving up" /tmp/rustos-test-initloop.log && grep -q "\[INIT\] init gave up" /tmp/rustos-test-initloop.log && grep -q "host=loop" /tmp/rustos-test-initloop.log; then echo "PASS initloop (a crash-looping login program: init gave up, the kernel shell took over and answered)"; else echo "FAIL initloop (log: /tmp/rustos-test-initloop.log)"; fail=1; fi
  unset RUSTOS_STATE
fi

# multi-FS: a second virtio disk with a FAT12/16/32 volume (made by mkfs.fat/mtools) mounted read-only at /mnt/data
if want fat; then
  tools/fat-test.sh > /tmp/rustos-test-fat.log 2>&1 || fail=1
  grep -E "^(PASS|FAIL)" /tmp/rustos-test-fat.log
fi

# SMP stage 2: application processors start, and a ticket SpinLock keeps a shared counter exact while 2 / 4 real CPUs hammer it
for n in 2 4; do
  RUSTOS_SMP=$n check smp$n "smpstress;;smpstress;;fg sh;;echo alive-on-smp;;forktest;;exit" 3 1.0 "[SMP] $n CPUs online" "stress on $n CPUs: locked counter $((n * 200000)) (expected $((n * 200000))) OK" "alive-on-smp" "8 children, exit status sum=28"
done
if [ -z "$ONLY" ] || [[ "smp" =~ $ONLY ]]; then
  grep -q "MISMATCH\|PANIC\|EXCEPTION" /tmp/rustos-test-smp4.log && { echo "FAIL smp-clean (mismatch/panic under 4 CPUs)"; fail=1; } || echo "PASS smp-clean (no lock violation, panic or exception with 4 CPUs)"
  lost=$(grep -o "lost [0-9]* updates" /tmp/rustos-test-smp4.log | head -1)
  echo "INFO smp4 parallelism evidence: unlocked counter $lost (informational; 0 would mean the CPUs never overlapped)"
fi

# writable second FS: runtime mount rw, create/replace/append/unlink/mkdir/rmdir, verified from the host with fsck.fat + mtools
if want fatrw; then
  tools/fatrw-test.sh > /tmp/rustos-test-fatrw.log 2>&1 || fail=1
  grep -E "^(PASS|FAIL)" /tmp/rustos-test-fatrw.log
fi

# true higher-half kernel + no low kernel memory anywhere
check highhalf "vmap;;idprobe;;fg sh;;evilhi low;;evilhi kernel;;evilhi direct;;exit" 3 0.9 "[PAGING] identity map removed; kernel at 0xffffffff80000000+" "kernel code   0xffffffff80" "kernel stack  0xffffffff80" "kernel heap   0xffff8000" "reading the kernel image through its old identity address" "PAGE FAULT addr=0x0000000000100000 err=0x0000000000000000" "PAGE FAULT addr=0x0000000000100000 err=0x0000000000000004" "PAGE FAULT addr=0xffffffff80100000 err=0x0000000000000005" "PAGE FAULT addr=0xffff800000100000 err=0x0000000000000005"
if want highhalf; then
  if grep -q "HOLE" /tmp/rustos-test-highhalf.log; then echo "FAIL highhalf-no-hole (a forbidden access succeeded)"; fail=1; else echo "PASS highhalf-no-hole (kernel identity access faults; user code cannot touch low, kernel-image or direct-map memory)"; fi
fi

# idle/IRQ discipline: an idle machine takes only timer ticks (no unexplained wakeups), and the rate is the programmed 100 Hz
check idleirq "status;;sleep;;sleep;;sleep;;status" 1 1.0 "irqs: timer="
if want idleirq; then
  l=($(grep -o 'irqs: timer=[0-9]* kbd=[0-9]* serial=[0-9]* other=[0-9]*' /tmp/rustos-test-idleirq.log | sed 's/[a-z: ]*=/ /g'))
  # fields per status: timer kbd serial other; first status then last status
  t0=${l[0]}; k0=${l[1]}; s0=${l[2]}; o0=${l[3]}; t1=${l[4]}; o1=${l[7]}; s1=${l[6]}
  dt=$((t1 - t0)); ds=$((s1 - s0))
  if [ "$o1" = 0 ] && [ $dt -ge 300 ] && [ $dt -le 500 ]; then echo "PASS idleirq (three sleeps: $dt timer ticks, 0 unexplained interrupts; serial IRQs only from typed input: $ds)"; else echo "FAIL idleirq (timer delta $dt, other=$o1, log: /tmp/rustos-test-idleirq.log)"; fail=1; fi
fi

# orphan re-parenting: a process whose parent exits is adopted (getppid changes from the dead parent to init / the kernel shell)
check orphan "fg sh;;orphan;;exit" 4 1.5 "orphan: parent before=" "after=0 adopted" "orphan: done"

# ABI hygiene: kernel syscall table == docs/ABI.md
if want abi; then tools/abi-check.sh || fail=1; fi

check nomem "mem" 1 0.5 "heap used B="
[ $fail = 0 ] && echo "ALL PASS" || echo "SOME FAILED"
exit $fail
