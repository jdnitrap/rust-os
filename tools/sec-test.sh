#!/run/current-system/sw/bin/bash
# M12 proof: capabilities + strict/compat profiles, using two generations of the same system.
cd "$(dirname "$0")/.."
export RUSTOS_STATE=/tmp/rustos-sec-test-state RUSTOS_BUILD="${RUSTOS_BUILD:-$(cd "$(dirname "$0")/.." && pwd)}"
chmod -R u+w "$RUSTOS_STATE" 2>/dev/null; rm -rf "$RUSTOS_STATE"; fail=0
ok() { echo "PASS sec:$1"; }
bad() { echo "FAIL sec:$1 ($2)"; fail=1; }
RB="python3 tools/rustos-build"
PKGS='"sh", "ls", "cat", "echo", "touch", "mkdir", "ping", "ifconfig", "capsh", "captest", "sync", "kill", "ps", "forever", "hello", "wc", "date", "dmesg", "status"'
for prof in strict compat; do
  cat > /tmp/rustos-sec-$prof.rustos <<C
hostname = "$prof-box"
security.default = "$prof"
boot.menu_timeout = 0
packages = [$PKGS]
C
done
$RB build /tmp/rustos-sec-strict.rustos >/dev/null && $RB build /tmp/rustos-sec-compat.rustos >/dev/null || { bad build "builder"; exit 1; }
boot() { RUSTOS_ISO="$RUSTOS_STATE/generations.iso" tools/qemu-run.sh "$1" "${2:-2}" "${3:-0.8}" 2>&1; }

# ---------- generation 2 = compat (default) ----------
tools/gen-iso.sh >/dev/null || { bad iso "grub-mkrescue"; exit 1; }
out=$(boot "caps;;fg sh;;ping 10.0.2.2;;captest;;exit" 5 1.0)
echo "$out" | grep -q "\[SEC\] profile compat" && ok "compat profile selected from /etc/security" || bad compatprof "$(echo "$out" | grep SEC)"
echo "$out" | grep -q "4/4 replies" && ok "compat: network available to programs by default" || bad compatnet "no ping"
echo "$out" | grep -q "caps cannot grow" && ok "caps cannot grow (setcaps is intersect-only)" || bad nogrow "$(echo "$out" | grep -A2 caps=)"

# ---------- generation 1 = strict ----------
$RB rollback >/dev/null; tools/gen-iso.sh >/dev/null
out=$(boot "caps;;fg sh;;ping 10.0.2.2;;touch /tmp/ok;;ls /tmp;;sync;;exit" 4 1.0)
echo "$out" | grep -q "\[SEC\] profile strict (default caps fs,spawn,signal)" && ok "strict profile: default caps are fs,spawn,signal (no net, no sync)" || bad strictprof "$(echo "$out" | grep SEC)"
echo "$out" | grep -q "\[CAP\] deny pid=.* prog=ping syscall=54 needs=net" && ok "strict: network denied and audited" || bad strictnet "$(echo "$out" | grep -i cap)"
echo "$out" | grep -q "request timed out" && ok "denied syscall surfaces as an error to the program" || bad strictnet2 "no timeout line"
echo "$out" | grep -q "^ok$" && ok "strict: ordinary file writes still work" || bad strictfs "no /tmp/ok"
echo "$out" | grep -q "\[CAP\] deny .* prog=sync .*needs=sync" && ok "strict: persisting to disk needs the sync capability" || bad strictsync "$(echo "$out" | grep -i cap)"

out=$(boot "fg sh;;ping 10.0.2.2;;exit;;events 30" 4 1.0)
echo "$out" | grep -qE "cap-deny +a=0x[0-9a-f]+ b=0x36" && ok "flight recorder: the denied network syscall (54) is recorded as a cap-deny event" || bad evcap "$(echo "$out" | grep -E "cap-deny|last")"

out=$(boot "fg -c net,fs,spawn sh;;ping 10.0.2.2;;exit" 5 1.0)
echo "$out" | grep -q "4/4 replies" && ok "explicit grant (-c net) gives the shell network access" || bad grant "no replies"

out=$(boot "fg sh;;capsh none touch /tmp/denied;;ls /tmp;;captest;;exit" 4 1.0)
echo "$out" | grep -q "\[CAP\] deny .* prog=touch .*needs=fs" && ok "capsh none: child lost the fs capability" || bad capsh "$(echo "$out" | grep -i cap)"
echo "$out" | grep -q "touch: cannot create file" && ok "capsh none: touch failed" || bad capsh2 "touch succeeded?"
echo "$out" | grep -q "caps=14" && echo "$out" | grep -q "write allowed (fs kept)" && echo "$out" | grep -q "net denied" && echo "$out" | grep -q "spawn denied" && ok "captest: strict set is 14 (fs,spawn,signal); after dropping to fs, only fs works" || bad captest "$(echo "$out" | grep -A8 caps=)"

echo "$out" | grep -q "fd write before drop: ok" && echo "$out" | grep -q "fd write after drop: denied" && echo "$out" | grep -q "open-for-write after drop: denied" && ok "caps are enforced on already-open fds (write after dropping fs is denied)" || bad fdcap "$(echo "$out" | grep -E 'fd write|open-for')"

out=$(boot "fg sh;;dmesg;;status;;exit" 3 1.0)
echo "$out" | grep -q "\[CAP\] deny .* prog=dmesg .*needs=log" && echo "$out" | grep -q "dmesg: permission denied" && ok "strict: the kernel log needs the log capability (dmesg denied + audited)" || bad dmesgdeny "$(echo "$out" | grep -iE 'dmesg|cap')"
echo "$out" | grep -q "profile=strict" && echo "$out" | grep -q "generation=" && ok "status works without extra rights and shows generation + profile" || bad status "$(echo "$out" | grep -E 'host=')"
out=$(boot "fg -c log,fs,spawn sh;;dmesg;;exit" 3 1.0)
echo "$out" | grep -q "^\[BOOT\]" && echo "$out" | grep -q "\[READY\]" && ok "explicit grant (-c log): dmesg returns the retained kernel log" || bad dmesggrant "no log"

out=$(boot "fg -c fs,spawn sh;;forever &;;kill 3;;ps;;exit" 4 1.2)
echo "$out" | grep -q "\[CAP\] deny .* prog=kill .*needs=signal" && echo "$out" | grep -q "3 forever sleep" && ok "no signal capability: cannot kill another process" || bad signal "$(echo "$out" | grep -iE 'cap|forever')"
exit $fail
