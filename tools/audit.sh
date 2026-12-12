#!/run/current-system/sw/bin/bash
# Kernel audit: size and unsafe inventory per module. With --check, fails if the totals exceed docs/UNSAFE-BUDGET.txt.
cd "$(dirname "$0")/.."
tot_loc=0; tot_unsafe=0; tot_static=0; tot_asm=0
printf "%-14s %6s %8s %11s %9s\n" module loc unsafe "static mut" asm
for f in kernel/src/main.rs kernel/src/os/*.rs; do
  [ -f "$f" ] || continue
  loc=$(grep -cvE '^\s*(//|$)' "$f")
  un=$(grep -oE '\bunsafe\b' "$f" | wc -l)
  st=$(grep -oE '\bstatic mut\b' "$f" | wc -l)
  as=$(grep -oE '(asm!|global_asm!)' "$f" | wc -l)
  printf "%-14s %6d %8d %11d %9d\n" "$(basename $f .rs)" $loc $un $st $as
  tot_loc=$((tot_loc+loc)); tot_unsafe=$((tot_unsafe+un)); tot_static=$((tot_static+st)); tot_asm=$((tot_asm+as))
done
printf "%-14s %6d %8d %11d %9d\n" TOTAL $tot_loc $tot_unsafe $tot_static $tot_asm
ulines=$(cat user/*.rs | grep -cvE '^\s*(//|$)')
echo "user-space (programs + runtime): $ulines lines (outside the trusted kernel)"
if [ "$1" = "--check" ]; then
  . docs/UNSAFE-BUDGET.txt
  ok=1
  [ $tot_unsafe -le $UNSAFE_MAX ] || { echo "AUDIT FAIL: unsafe=$tot_unsafe exceeds budget $UNSAFE_MAX (justify and raise docs/UNSAFE-BUDGET.txt)"; ok=0; }
  [ $tot_static -le $STATIC_MUT_MAX ] || { echo "AUDIT FAIL: static mut=$tot_static exceeds budget $STATIC_MUT_MAX"; ok=0; }
  [ $tot_loc -le $KERNEL_LOC_MAX ] || { echo "AUDIT FAIL: kernel size $tot_loc lines exceeds budget $KERNEL_LOC_MAX"; ok=0; }
  [ $ok = 1 ] && echo "AUDIT OK (budgets: unsafe<=$UNSAFE_MAX static_mut<=$STATIC_MUT_MAX loc<=$KERNEL_LOC_MAX)"
  [ $ok = 1 ]
fi
