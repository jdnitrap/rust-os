#!/run/current-system/sw/bin/bash
# M11 proof: declarative generations -> boot -> rollback, with immutability + hash verification.
cd "$(dirname "$0")/.."
export RUSTOS_STATE=/tmp/rustos-gen-test-state RUSTOS_BUILD="${RUSTOS_BUILD:-$(cd "$(dirname "$0")/.." && pwd)}"
chmod -R u+w "$RUSTOS_STATE" 2>/dev/null; rm -rf "$RUSTOS_STATE"; fail=0
ok() { echo "PASS gen:$1"; }
bad() { echo "FAIL gen:$1 ($2)"; fail=1; }
RB="python3 tools/rustos-build"
cat > /tmp/rustos-cfg-a.rustos <<'C'
hostname = "alpha"
motd = "alpha machine"
security.default = "strict"
boot.menu_timeout = 0
packages = ["sh", "cat", "ls", "echo", "hello"]
[etc]
"greeting" = "from generation A\n"
C
cat > /tmp/rustos-cfg-b.rustos <<'C'
hostname = "beta"
motd = "beta machine"
security.default = "compat"
boot.menu_timeout = 0
packages = ["sh", "cat", "ls", "echo", "hello", "wc", "seq"]
[etc]
"greeting" = "from generation B\n"
C
boot() { # cmds -> log
  RUSTOS_ISO="$RUSTOS_STATE/generations.iso" tools/qemu-run.sh "$1" 2 0.7 2>&1
}
$RB build /tmp/rustos-cfg-a.rustos >/dev/null && $RB build /tmp/rustos-cfg-b.rustos >/dev/null || { bad build "builder failed"; exit 1; }
[ "$($RB list | grep -c generation)" = 2 ] && ok "two generations listed" || bad list "expected 2"
grep -q "RustOS generation 2 (beta)  \[default\]" $RUSTOS_STATE/iso/boot/grub/grub.cfg && grep -q "RustOS generation 1 (alpha)" $RUSTOS_STATE/iso/boot/grub/grub.cfg && ok "boot menu lists both generations" || bad menu "grub.cfg"
tools/gen-iso.sh >/dev/null || { bad iso "grub-mkrescue failed"; exit 1; }

out=$(boot "cat etc/hostname;;cat etc/generation;;cat etc/greeting;;cat etc/security;;ls bin;;cat etc/motd")
echo "$out" | grep -q "^beta" && echo "$out" | grep -q "^2$" && echo "$out" | grep -q "from generation B" && echo "$out" | grep -q "^compat" && ok "default boots generation 2 (beta, compat)" || bad boot2 "$(echo "$out" | tail -12)"
echo "$out" | grep -q "^wc  " && echo "$out" | grep -q "^seq  " && ok "generation 2 has its package set (wc, seq)" || bad pkgs2 "wc/seq missing"
echo "$out" | grep -q "beta machine" && ok "motd comes from the config" || bad motd "no beta motd"

$RB rollback >/dev/null && tools/gen-iso.sh >/dev/null
out=$(boot "cat etc/hostname;;cat etc/generation;;cat etc/greeting;;cat etc/security;;ls bin")
echo "$out" | grep -q "^alpha" && echo "$out" | grep -q "^1$" && echo "$out" | grep -q "from generation A" && echo "$out" | grep -q "^strict" && ok "rollback boots generation 1 (alpha, strict)" || bad rollback "$(echo "$out" | tail -12)"
echo "$out" | grep -q "^wc  " && bad pkgs1 "wc must not exist in generation 1" || ok "generation 1 lacks packages it never declared"
$RB list | grep -q "^\* generation 1" && ok "list marks the current generation" || bad listcur "no star on 1"

# reproducibility: the same configuration built again yields byte-identical kernel and initrd (the manifest hashes compare equal)
$RB build /tmp/rustos-cfg-a.rustos >/dev/null
# /etc/generation legitimately differs (it holds the generation number), so compare the kernel hash and every other tar member byte for byte
same=$(python3 - "$RUSTOS_STATE" <<'PY'
import sys, tarfile, hashlib, json
st = sys.argv[1]
def members(n):
    t = tarfile.open("%s/generations/%d/initrd.tar" % (st, n))
    return {m.name: (m.mode, hashlib.sha256(t.extractfile(m).read()).hexdigest()) for m in t.getmembers() if m.isfile() and m.name != "etc/generation"}
k = lambda n: json.load(open("%s/generations/%d/manifest.json" % (st, n)))["sha256"]["kernel"]
print("yes" if k(1) == k(3) and members(1) == members(3) and len(members(1)) > 5 else "no")
PY
)
[ "$same" = yes ] && ok "reproducible: the same configuration built twice gives an identical kernel and identical initrd contents (except etc/generation)" || bad repro "builds differ"
$RB rollback 1 >/dev/null
$RB verify >/dev/null && ok "verify: hashes match manifests" || bad verify "unexpected mismatch"
(echo x >> "$RUSTOS_STATE/generations/2/kernel") 2>/dev/null && bad immutable "wrote into a generation" || ok "generation files are read-only"
(echo x > "$RUSTOS_STATE/generations/2/newfile") 2>/dev/null && bad immutable2 "created a file in a generation" || ok "generation directories are read-only"
# tamper (as the owner could with chmod) -> verify must notice
chmod u+w $RUSTOS_STATE/generations/1 $RUSTOS_STATE/generations/1/initrd.tar; printf 'x' >> $RUSTOS_STATE/generations/1/initrd.tar
$RB verify >/dev/null 2>&1 && bad tamper "verify missed a modified initrd" || ok "verify detects a tampered generation"
cat > /tmp/rustos-cfg-bad.rustos <<'C'
hostname = "bad"
packages = ["sh", "no-such-package"]
C
$RB build /tmp/rustos-cfg-bad.rustos >/dev/null 2>&1 && bad badpkg "accepted an unknown package" || ok "unknown package is rejected, no partial generation"
[ "$($RB list | grep -c generation)" = 3 ] && ok "failed build left no generation behind" || bad leftover "extra generation"
exit $fail
