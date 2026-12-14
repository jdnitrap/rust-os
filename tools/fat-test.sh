#!/run/current-system/sw/bin/bash
# Multi-FS proof: a second virtio disk holding a FAT12/16/32 volume (made by host tools) is mounted read-only at /mnt/data.
cd "$(dirname "$0")/.."
export RUSTOS_BUILD="${RUSTOS_BUILD:-$(cd "$(dirname "$0")/.." && pwd)}"
W=/tmp/rustos-fat-test; rm -rf $W; mkdir -p $W; fail=0
ok() { echo "PASS fat:$1"; }
bad() { echo "FAIL fat:$1 ($2)"; fail=1; }
python3 - <<'P'
import os
w="/tmp/rustos-fat-test"
open(w+"/big.bin","wb").write(bytes((i*7+i//251) % 256 for i in range(300000)))
open(w+"/loop.bin","wb").write(bytes(range(256))*24)          # 6144 bytes = 3 clusters of 2 KiB on the FAT16 image
open(w+"/notes.txt","w").write("notes inside DOCS\n")
open(w+"/deep.txt","w").write("deep nested file\n")
open(w+"/long name.txt","w").write("long file name works\n")
def fnv(b):
    h=0xcbf29ce484222325
    for x in b: h=((h^x)*0x100000001b3)&0xffffffffffffffff
    return "%016x %d"%(h,len(b))
open(w+"/expected-big","w").write(fnv(open(w+"/big.bin","rb").read()))
P
cat > $W/fill.sh <<'S'
img=$1; kind=$2; W=/tmp/rustos-fat-test
echo "hello fat$kind" > $W/hello.txt
mcopy -i $img $W/hello.txt ::HELLO.TXT
mmd -i $img ::DOCS ::SUB ::SUB/DEEPER
mcopy -i $img $W/notes.txt ::DOCS/NOTES.TXT
mcopy -i $img $W/deep.txt ::SUB/DEEPER/DEEP.TXT
mcopy -i $img "$W/long name.txt" "::A Long File Name.txt"
mcopy -i $img $W/big.bin ::BIG.BIN
mcopy -i $img $W/loop.bin ::LOOP.BIN
S
mk() { # kind blocks extra-mkfs-args
  img=$W/f$1.img; rm -f $img
  mkfs.fat -F $1 $3 -C $img $2 >/dev/null 2>&1 || { bad "mkfs$1" "mkfs.fat failed"; return 1; }
  ( cd "$RUSTOS_BUILD" && nix develop --impure --no-update-lock-file -c bash $W/fill.sh $img $1 ) >/dev/null 2>&1 || { bad "fill$1" "mcopy failed"; return 1; }
}
mk 12 1440 "" ; mk 16 16384 "" ; mk 32 65536 "-s 1"
# corrupt the FAT16 image: make LOOP.BIN's cluster chain a cycle (c0 -> c1 -> c0)
python3 - <<'P'
import struct
f=open("/tmp/rustos-fat-test/f16.img","r+b"); d=f.read(512)
bps,spc,rsv,nfats,rootent,fatsz=struct.unpack_from("<HBHBH",d,11)[0],d[13],struct.unpack_from("<H",d,14)[0],d[16],struct.unpack_from("<H",d,17)[0],struct.unpack_from("<H",d,22)[0]
f.seek((rsv+nfats*fatsz)*512); root=f.read(rootent*32)
for i in range(0,len(root),32):
    if root[i:i+11]==b"LOOP    BIN":
        c0=struct.unpack_from("<H",root,i+26)[0]
        f.seek(rsv*512+c0*2); c1=struct.unpack("<H",f.read(2))[0]
        for fat in range(nfats):               # c1 -> c0 in every FAT copy
            f.seek((rsv+fat*fatsz)*512+c1*2); f.write(struct.pack("<H",c0))
f.close()
P
boot() { RUSTOS_DISK=$W/sys.img RUSTOS_DISK2=$1 tools/qemu-run.sh "$2" "${3:-4}" "${4:-1.0}" 2>&1; }
dd if=/dev/zero of=$W/sys.img bs=1M count=8 2>/dev/null
EXPECT=$(cat $W/expected-big)
for k in 12 16 32; do
  out=$(boot $W/f$k.img "mounts;;ls mnt/data;;cat mnt/data/HELLO.TXT;;ls mnt/data/docs;;cat mnt/data/docs/notes.txt;;fg sh;;cat \"/mnt/data/A Long File Name.txt\";;cat /mnt/data/sub/deeper/deep.txt;;cksum /mnt/data/BIG.BIN;;echo x > /mnt/data/new.txt;;cp /mnt/data/HELLO.TXT /tmp/h;;cat /tmp/h;;ls /mnt;;exit" 6 1.0)
  echo "$out" | grep -q "\[FS\] mounted a FAT$k volume (disk 1) at /mnt/data (read-only)" && ok "FAT$k volume detected and mounted" || bad "mount$k" "$(echo "$out" | grep -E 'FS\]' | head -3)"
  echo "$out" | grep -q "hello fat$k" && echo "$out" | grep -q "notes inside DOCS" && echo "$out" | grep -q "BIG.BIN" && echo "$out" | grep -q "DOCS/\|^docs/\|NOTES.TXT" && ok "FAT$k: root + subdirectory listing and reads (case-insensitive path)" || bad "read$k" "$(echo "$out" | head -30 | tail -15)"
  echo "$out" | grep -q "long file name works" && echo "$out" | grep -q "deep nested file" && ok "FAT$k: VFAT long name with spaces, 3-level nested directory" || bad "lfn$k" "missing LFN/nested content"
  echo "$out" | grep -q "^$EXPECT\$" && ok "FAT$k: 300000-byte multi-cluster file checksum matches the host's ($EXPECT)" || bad "cksum$k" "expected $EXPECT; got: $(echo "$out" | grep -E '^[0-9a-f]{16} ')"
  echo "$out" | grep -q "sh: cannot open /mnt/data/new.txt" && ok "FAT$k: the mount is read-only (create refused)" || bad "ro$k" "write was not refused"
  echo "$out" | grep -q "^hello fat$k\$" && ok "FAT$k: copy from the mounted volume into /tmp works" || bad "cp$k" "no copy"
done
# robustness: a cyclic cluster chain must not hang the kernel, and the system keeps working
out=$(boot $W/f16.img "fg sh;;cat /mnt/data/LOOP.BIN | wc;;echo alive-after-loop;;ls /mnt/data;;exit" 6 1.5)
echo "$out" | grep -q "alive-after-loop" && echo "$out" | grep -q "HELLO.TXT" && ok "cyclic FAT chain: read fails cleanly, kernel and shell still responsive" || bad "cycle" "$(echo "$out" | tail -8)"
# a data disk that is not FAT is reported, not mounted, and boot continues
dd if=/dev/zero of=$W/blank.img bs=1M count=4 2>/dev/null
out=$(boot $W/blank.img "mounts;;ls mnt" 1 0.8)
echo "$out" | grep -q "disk 1 is not a mountable FAT volume" && echo "$out" | grep -q "\[READY\]" && ok "non-FAT second disk: reported, boot continues, nothing mounted at /mnt" || bad "nonfat" "$(echo "$out" | grep -E 'FS\]|READY')"
exit $fail
