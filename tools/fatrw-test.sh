#!/run/current-system/sw/bin/bash
# Writable second filesystem proof: a FAT12/16/32 volume made by mkfs.fat is mounted read-write at runtime, modified through the normal
# syscalls (shell redirects, cp, rm, mkdir, rmdir), and then checked from the HOST with fsck.fat and mtools -- independent of our driver.
cd "$(dirname "$0")/.."
export RUSTOS_BUILD="${RUSTOS_BUILD:-$(cd "$(dirname "$0")/.." && pwd)}"
W=/tmp/rustos-fatrw-test; rm -rf $W; mkdir -p $W; fail=0
ok() { echo "PASS fatrw:$1"; }
bad() { echo "FAIL fatrw:$1 ($2)"; fail=1; }
python3 -c "
open('$W/big.bin','wb').write(bytes((i*7+i//251) % 256 for i in range(150000)))
open('$W/old.txt','w').write('old content that is longer than the replacement\n')"
cat > $W/fill.sh <<'S'
img=$1; W=/tmp/rustos-fatrw-test
mcopy -i $img $W/old.txt ::OLD.TXT
mcopy -i $img $W/old.txt "::A Long Name.txt"
mmd -i $img ::KEEP
S
boot() { RUSTOS_TIMEOUT=$(( ${5:-60} )) RUSTOS_DISK=$W/sys.img RUSTOS_DISK2=$1 tools/qemu-run.sh "$2" "${3:-6}" "${4:-1.2}" 2>&1; }
dd if=/dev/zero of=$W/sys.img bs=1M count=8 2>/dev/null
FNV=$(python3 -c "
h=0xcbf29ce484222325
for x in open('$W/big.bin','rb').read(): h=((h^x)*0x100000001b3)&0xffffffffffffffff
print('%016x 150000'%h)")
for k in 12 16 32; do
  img=$W/f$k.img; rm -f $img
  case $k in 12) blocks=1440; ex="";; 16) blocks=16384; ex="";; 32) blocks=65536; ex="-s 1";; esac
  mkfs.fat -F $k $ex -C $img $blocks >/dev/null 2>&1 || { bad "mkfs$k" "mkfs.fat failed"; continue; }
  ( cd "$RUSTOS_BUILD" && nix develop --impure --no-update-lock-file -c bash $W/fill.sh $img ) >/dev/null 2>&1 || { bad "fill$k" "mcopy failed"; continue; }
  cp $W/big.bin $W/big-in.bin
  # the big file reaches the guest through a FAT disk we also mount: use the host-built volume itself as the source (mcopy it in first)
  ( cd "$RUSTOS_BUILD" && nix develop --impure --no-update-lock-file -c bash -c "mcopy -i $img $W/big.bin ::SRC.BIN" ) >/dev/null 2>&1
  out=$(boot $img "umount;;mount 1 rw;;mounts;;fg sh;;echo hello rw > /mnt/data/new.txt;;cat /mnt/data/new.txt;;echo new > /mnt/data/old.txt;;cat /mnt/data/old.txt;;cp /mnt/data/SRC.BIN /mnt/data/copy.bin;;cksum /mnt/data/copy.bin;;echo more >> /mnt/data/new.txt;;cat /mnt/data/new.txt;;mkdir /mnt/data/made;;echo inside > /mnt/data/made/f.txt;;cat /mnt/data/made/f.txt;;rm /mnt/data/KEEP/nothing;;rmdir /mnt/data/KEEP;;rm \"/mnt/data/A Long Name.txt\";;ls /mnt/data;;exit" 10 2.5)
  echo "$out" | grep -q "mounted FAT$k (disk 1) at /mnt/data read-write" && ok "FAT$k remounted read-write at runtime" || bad "rw$k" "$(echo "$out" | grep -iE 'mount' | head -3)"
  echo "$out" | grep -q "hello rw" && ok "FAT$k: create + read back a new file" || bad "create$k" "no readback"
  echo "$out" | grep -q "^new$" && ok "FAT$k: replace an existing file (shorter content)" || bad "replace$k" "old file not replaced"
  echo "$out" | grep -q "$FNV" && ok "FAT$k: 150000-byte copy has the right checksum in the guest" || bad "cp$k" "$(echo "$out" | grep -i cksum | head -2)"
  echo "$out" | grep -q "^more$" && ok "FAT$k: append" || bad "append$k" "no appended line"
  echo "$out" | grep -q "^inside$" && ok "FAT$k: mkdir + file inside the new directory" || bad "mkdir$k" "no content"
  # host side: the volume must be a consistent FAT and contain exactly what the guest wrote
  fsck=$(fsck.fat -n $img 2>&1); echo "$fsck" | grep -qiE "^$img: [0-9]+ files|[0-9]+ files, " && ! echo "$fsck" | grep -qiE "differences|lost cluster|Dirty|corrupt|not a" && ok "FAT$k: fsck.fat finds a clean, consistent volume" || bad "fsck$k" "$(echo "$fsck" | head -5)"
  ( cd "$RUSTOS_BUILD" && nix develop --impure --no-update-lock-file -c bash -c "
    mtype -i $img ::new.txt; mtype -i $img ::OLD.TXT; mtype -i $img ::made/f.txt; mdir -b -i $img ::" ) > $W/host$k.txt 2>&1
  ( cd "$RUSTOS_BUILD" && nix develop --impure --no-update-lock-file -c bash -c "mcopy -n -i $img ::COPY.BIN $W/copy-out$k.bin" ) >/dev/null 2>&1
  grep -q "hello rw" $W/host$k.txt && grep -q "^more$" $W/host$k.txt && grep -q "^new$" $W/host$k.txt && grep -q "^inside$" $W/host$k.txt && ok "FAT$k: host mtools reads the guest's files (create, replace, append, nested)" || bad "host$k" "$(head -5 $W/host$k.txt)"
  cmp -s $W/big.bin $W/copy-out$k.bin && ok "FAT$k: host reads the 150000-byte copy byte-for-byte" || bad "hostcp$k" "copy differs"
  grep -qi "a long name" $W/host$k.txt && bad "unlink-lfn$k" "long-name file still listed" || ok "FAT$k: unlinking a long-name file removes it (host agrees)"
  grep -q "KEEP" $W/host$k.txt && bad "rmdir$k" "directory still listed" || ok "FAT$k: rmdir removes an empty directory (host agrees)"
done
# refusals: read-only mounts and unrepresentable names
img=$W/f16.img
boot $img "fg sh;;echo x > /mnt/data/ro.txt;;rm /mnt/data/OLD.TXT;;mkdir /mnt/data/rodir;;exit" 4 1.2 >/dev/null
hl=$( cd "$RUSTOS_BUILD" && nix develop --impure --no-update-lock-file -c bash -c "mdir -b -i $img ::" 2>/dev/null )
echo "$hl" | grep -qi "ro.txt\|rodir" && bad "ro" "wrote to a read-only mount" || { echo "$hl" | grep -qi "OLD.TXT" && ok "boot-time mount stays read-only: create, delete and mkdir all refused (host listing unchanged)" || bad "ro" "OLD.TXT was deleted"; }
boot $img "umount;;mount 1 rw;;fg sh;;echo x > /mnt/data/MixedCase.txt;;echo y > \"/mnt/data/a name with spaces.txt\";;echo z > /mnt/data/toolongname9.txt;;exit" 4 1.5 >/dev/null
hl=$( cd "$RUSTOS_BUILD" && nix develop --impure --no-update-lock-file -c bash -c "mdir -b -i $img ::" 2>/dev/null )
echo "$hl" | grep -qi "mixed\|a name\|toolong" && bad "names" "created a name that needs a long-name entry: $hl" || ok "names needing VFAT long entries are refused (not silently mangled)"
out=$(boot $img "umount;;mount 1 rw;;mount 1 rw;;umount;;ls mnt;;mount 1;;mounts;;umount;;mounts" 8 1.2)
echo "$out" | grep -q "already mounted" && echo "$out" | grep -q "unmounted /mnt/data" && ok "mount while mounted is refused; umount works; remount read-only" || bad "mountcycle" "$(echo "$out" | tail -8)"
out=$(RUSTOS_DISK=$W/sys.img RUSTOS_DISK2=$img tools/qemu-run.sh "fg sh;;capsh fs,spawn mount 1 rw;;exit" 6 1.2 2>&1)
echo "$out" | grep -qi "mount: failed" && ok "mount needs the mount capability (a shell with fs,spawn is refused)" || bad "mountcap" "$(echo "$out" | tail -4)"
exit $fail
