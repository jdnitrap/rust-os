#!/run/current-system/sw/bin/bash
# Soak: repeated cold boots of the default generation against one persistent disk image, each running a mixed workload,
# with a persistent boot counter, clean poweroffs, and drift checks. Usage: tools/soak.sh [boots=6] [stress_iterations=40]
cd "$(dirname "$0")/.."
BOOTS="${1:-6}"; ITER="${2:-40}"
export RUSTOS_STATE=/tmp/rustos-soak-state RUSTOS_BUILD="${RUSTOS_BUILD:-$(cd "$(dirname "$0")/.." && pwd)}"
chmod -R u+w "$RUSTOS_STATE" 2>/dev/null; rm -rf "$RUSTOS_STATE"
export RUSTOS_DISK=/tmp/rustos-soak-disk.img; rm -f $RUSTOS_DISK; dd if=/dev/zero of=$RUSTOS_DISK bs=1M count=16 2>/dev/null
cat > /tmp/rustos-soak.rustos <<C
hostname = "soak"
security.default = "strict"
boot.menu_timeout = 0
init = "sh"
init.caps = "fs,spawn,signal,net,power"
packages = ["sh","ls","cat","echo","hello","bump","stress","status","httpget","fstest","syserr","forktest","poweroff","wc","seq","upper","ping"]
C
python3 tools/rustos-build build /tmp/rustos-soak.rustos >/dev/null || exit 1
tools/gen-iso.sh >/dev/null || exit 1
mkdir -p /tmp/rustos-httpdir; printf 'hello from the host web server\nline two\n' > /tmp/rustos-httpdir/test.txt
(cd /tmp/rustos-httpdir && exec python3 -m http.server 18080 --bind 127.0.0.1 >/dev/null 2>&1) & HTTP=$!
sleep 1
fail=0; start=$(date +%s)
LOG=/tmp/rustos-soak.log; : > $LOG
for b in $(seq 1 $BOOTS); do
  t0=$(date +%s)
  out=$(RUSTOS_ISO="$RUSTOS_STATE/generations.iso" tools/qemu-run.sh "bump;;fstest;;syserr;;forktest;;httpget 10.0.2.2 18080 /test.txt;;echo piped text | upper;;stress $ITER;;status;;poweroff" $((ITER / 4 + 12)) 1.5 2>&1)
  echo "=== boot $b ($(( $(date +%s) - t0 )) s) ===" >> $LOG; echo "$out" >> $LOG
  bad=""
  echo "$out" | grep -q "boot count: $b\$" || bad="$bad boot-counter(expected $b)"
  echo "$out" | grep -q "fstest OK" || bad="$bad fstest"
  echo "$out" | grep -q "syserr: 24/24 ok" || bad="$bad syserr"
  echo "$out" | grep -q "8 children, exit status sum=28" || bad="$bad forktest"
  echo "$out" | grep -q "hello from the host web server" || bad="$bad httpget"
  echo "$out" | grep -q "PIPED TEXT" || bad="$bad pipe"
  echo "$out" | grep -q "stress: no frame leak" || bad="$bad stress"
  echo "$out" | grep -q "\[POWER\] synced" || bad="$bad poweroff"
  echo "$out" | grep -qE "PANIC|EXCEPTION vec" && bad="$bad panic/exception"
  if [ -z "$bad" ]; then echo "PASS soak boot $b/$BOOTS ($(( $(date +%s) - t0 )) s): $(echo "$out" | grep -o 'stress: [0-9]* iterations ok.*' | head -1)"
  else echo "FAIL soak boot $b/$BOOTS:$bad (see $LOG)"; fail=1; fi
done
kill $HTTP 2>/dev/null
echo "soak: $BOOTS boots, $(( $(date +%s) - start )) s total, final counter on disk checked by boot $BOOTS"
[ $fail = 0 ] && echo "SOAK OK" || echo "SOAK FAILED"
exit $fail
