#!/run/current-system/sw/bin/bash
# Read guest VGA text memory (0xb8000) through the QEMU monitor and print the first rows as text.
B="${RUSTOS_BUILD:-$(cd "$(dirname "$0")/.." && pwd)}"
SOCK=/tmp/rustos-vgatest.sock; rm -f $SOCK
if [[ -n "${RUSTOS_QEMU:-}" && -x "${RUSTOS_QEMU}" ]]; then QEMU="$RUSTOS_QEMU"; else QEMU=/run/current-system/sw/bin/qemu-system-x86_64; fi
env -i PATH="$(dirname $QEMU):/run/current-system/sw/bin" HOME=/tmp "$QEMU" -cdrom "$B/kernel.iso" -boot d \
  -serial null -display none -m 256 -no-reboot -monitor unix:$SOCK,server,nowait &
QP=$!
sleep 3
python3 - "$SOCK" <<'PY'
import socket,sys,time,re
s=socket.socket(socket.AF_UNIX); s.connect(sys.argv[1]); time.sleep(.3); s.recv(65536)
s.send(b"xp /400xh 0xb8000\n"); time.sleep(.8)
out=s.recv(65536).decode(errors='replace')
vals=[]
for line in out.splitlines():
    m=re.match(r'^[0-9a-f]+:(.*)$',line.strip())
    if m: vals+= [int(x,16) for x in re.findall(r'0x([0-9a-f]{4})',m.group(1))]
rows=[]
for r in range(5):
    row=vals[r*80:(r+1)*80]
    rows.append(''.join(chr(v&0xff) if 32<=(v&0xff)<127 else ' ' for v in row).rstrip())
print("\n".join(rows))
PY
kill $QP 2>/dev/null; wait $QP 2>/dev/null
