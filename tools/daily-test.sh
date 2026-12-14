#!/run/current-system/sw/bin/bash
# "Feels real" proof: edit config -> build -> boot straight into the login shell -> work -> poweroff -> roll back -> roll forward,
# with /home surviving on a separate disk image across generations and cold boots.
cd "$(dirname "$0")/.."
export RUSTOS_STATE=/tmp/rustos-daily-state RUSTOS_BUILD="${RUSTOS_BUILD:-$(cd "$(dirname "$0")/.." && pwd)}"
chmod -R u+w "$RUSTOS_STATE" 2>/dev/null; rm -rf "$RUSTOS_STATE"; fail=0
ok() { echo "PASS daily:$1"; }
bad() { echo "FAIL daily:$1 ($2)"; fail=1; }
RB="python3 tools/rustos-build"
PKGS='"sh", "ls", "grep", "sort", "cat", "echo", "touch", "mkdir", "cp", "mv", "rm", "ping", "ifconfig", "sync", "status", "uptime", "dmesg", "poweroff", "wc", "seq", "hello", "date"'
mkcfg() { cat > /tmp/rustos-daily-$1.rustos <<C
hostname = "$1"
motd = "welcome to $1"
security.default = "strict"
boot.menu_timeout = 0
init = "sh"
init.caps = "fs,spawn,signal,net,power"
packages = [$PKGS]
C
}
mkcfg one; mkcfg two
export RUSTOS_DISK=/tmp/rustos-daily-disk.img; rm -f $RUSTOS_DISK; dd if=/dev/zero of=$RUSTOS_DISK bs=1M count=16 2>/dev/null
boot() { RUSTOS_ISO="$RUSTOS_STATE/generations.iso" tools/qemu-run.sh "$1" "${2:-3}" "${3:-1.0}" 2>&1; }
$RB build /tmp/rustos-daily-one.rustos >/dev/null && $RB build /tmp/rustos-daily-two.rustos >/dev/null || { bad build "builder"; exit 1; }
tools/gen-iso.sh >/dev/null || { bad iso "grub-mkrescue"; exit 1; }

# ---- cold boot straight into the shell (no kernel-shell hand-holding); generation 2 is the default
out=$(boot "cat /etc/hostname;;echo first session > /home/note;;mkdir /home/proj;;echo code > /home/proj/main;;ping 10.0.2.2;;status;;sync;;poweroff" 6 1.2)
echo "$out" | grep -q "\[INIT\] starting /bin/init" && echo "$out" | grep -q "\[init\] starting sh" && ok "boots straight into the login shell through the user-space init" || bad init "$(echo "$out" | grep -iE 'INIT|READY')"
echo "$out" | grep -q "^two" && ok "generation 2 is the default (hostname two)" || bad gen2 "$(echo "$out" | head -20)"
echo "$out" | grep -q "welcome to two" && ok "motd from the configuration is shown at login" || bad motd "no motd"
echo "$out" | grep -q "4/4 replies" && ok "init.caps granted net: ping works in strict" || bad net "no replies"
echo "$out" | grep -q "profile=strict" && ok "status shows generation + strict profile" || bad status "$(echo "$out" | grep host=)"
echo "$out" | grep -q "\[CAP\] deny .* prog=sync .*needs=sync" && ok "strict: direct disk sync is not granted (background sync handles persistence)" || bad nosync "$(echo "$out" | grep -i 'cap\]')"
echo "$out" | grep -q "\[POWER\] synced" && ok "poweroff flushes /home to disk and exits" || bad poweroff "$(echo "$out" | tail -5)"

# ---- roll back to generation 1: different system, same /home
$RB rollback >/dev/null; tools/gen-iso.sh >/dev/null
out=$(boot "cat /etc/hostname;;cat /home/note;;cat /home/proj/main;;echo second session >> /home/note;;history;;poweroff" 5 1.2)
echo "$out" | grep -q "^one" && ok "rollback boots generation 1 (hostname one)" || bad rollback "$(echo "$out" | head)"
echo "$out" | grep -q "first session" && echo "$out" | grep -q "^code" && ok "/home survived the generation switch and a cold boot" || bad persist "$(echo "$out" | grep -E 'session|code|FS')"
echo "$out" | grep -qE "^[0-9]+  echo first session > /home/note" && ok "shell history persisted across poweroff and a generation switch" || bad history "$(echo "$out" | grep -A6 history)"

# ---- roll forward again; both writes are there
$RB rollback 2 >/dev/null; tools/gen-iso.sh >/dev/null
out=$(boot "cat /etc/hostname;;cat /home/note;;exit;;echo respawned ok;;poweroff" 6 1.2)
echo "$out" | grep -q "^two" && echo "$out" | grep -q "first session" && echo "$out" | grep -q "second session" && ok "roll forward: generation 2 sees data written under generation 1" || bad forward "$(echo "$out" | grep -E 'two|session')"
echo "$out" | grep -q "\[init\] sh exited with status 0; restarting" && [ "$(echo "$out" | grep -c '\[init\] starting sh')" -ge 2 ] && echo "$out" | grep -q "respawned ok" && ok "user-space init respawns the shell when it exits" || bad respawn "$(echo "$out" | grep -iE 'init|respawn')"
exit $fail
