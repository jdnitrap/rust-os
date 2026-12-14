#!/run/current-system/sw/bin/bash
# Type on the emulated PS/2 keyboard via the QEMU monitor; the kernel shell must see the keys.
B="${RUSTOS_BUILD:-$(cd "$(dirname "$0")/.." && pwd)}"
LOG=/tmp/rustos-keytest.log; SOCK=/tmp/rustos-keytest.sock; rm -f $SOCK $LOG
if [[ -n "${RUSTOS_QEMU:-}" && -x "${RUSTOS_QEMU}" ]]; then QEMU="$RUSTOS_QEMU"; else QEMU=/run/current-system/sw/bin/qemu-system-x86_64; fi
env -i PATH="$(dirname $QEMU):/run/current-system/sw/bin" HOME=/tmp "$QEMU" -cdrom "$B/kernel.iso" -boot d \
  -serial file:$LOG -display none -m 256 -no-reboot -monitor unix:$SOCK,server,nowait &
QP=$!
sleep 3
python3 - "$SOCK" "$@" <<'PY'
import socket,sys,time
s=socket.socket(socket.AF_UNIX); s.connect(sys.argv[1]); time.sleep(.3); s.recv(65536)
for k in sys.argv[2:]:
    s.send(("sendkey %s\n"%k).encode()); time.sleep(.15)
time.sleep(1)
PY
kill $QP 2>/dev/null; wait $QP 2>/dev/null
cat $LOG
