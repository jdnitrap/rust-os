#!/run/current-system/sw/bin/bash
# Comprehensive RustOS test suite - serial-only functional verification
# Tests actual capabilities without GUI display

set -euo pipefail

B="${RUSTOS_BUILD:-.}"
cd "$B"

if [[ ! -f kernel.iso ]]; then
    echo "Error: kernel.iso not found. Run tools/build.sh first." >&2
    exit 1
fi

echo "=== RustOS Deck v0.1 — Test Suite ==="
echo

# Test counter
PASS=0
FAIL=0

test_case() {
    local name="$1"
    local cmd="$2"
    local expect="$3"

    echo -n "TEST: $name ... "

    output=$(nix develop --impure --no-update-lock-file -c bash tools/qemu-run.sh "$cmd" 3 2>&1 | tail -20 || true)

    if echo "$output" | grep -q "$expect"; then
        echo "✓ PASS"
        ((PASS++))
    else
        echo "✗ FAIL"
        echo "  Expected: $expect"
        echo "  Got: $(echo "$output" | tail -3)"
        ((FAIL++))
    fi
}

# === KERNEL SHELL TESTS ===
echo "--- Kernel Shell Tests ---"

test_case "Kernel boots to ready state" \
    "help" \
    "\[READY\]"

test_case "Kernel shell 'help' command" \
    "help" \
    "commands:"

test_case "Kernel shell 'status' shows memory" \
    "status" \
    "memory:"

test_case "Kernel shell 'ps' lists processes" \
    "ps" \
    "shell"

test_case "Kernel shell 'ls /bin' lists tools" \
    "ls /bin" \
    "sed"

test_case "Kernel shell 'dmesg' shows boot logs" \
    "dmesg" \
    "BOOT"

echo
echo "--- User Shell Tests ---"

test_case "User shell spawns" \
    "fg sh" \
    "RustOS user shell"

test_case "Echo command in user shell" \
    "fg sh;;echo hello;;exit" \
    "hello"

test_case "Pipe operator works" \
    "fg sh;;echo hello | cat;;exit" \
    "hello"

echo
echo "--- Text Processing Tests ---"

test_case "Grep finds substring" \
    "fg sh;;echo hello | grep ell;;exit" \
    "hello"

test_case "Grep -v inverts match" \
    "fg sh;;echo hello | grep -v xyz;;exit" \
    "hello"

test_case "Sed literal substitution" \
    "fg sh;;echo test | sed s/test/pass/;;exit" \
    "pass"

test_case "Sed character class [0-9]" \
    "fg sh;;echo test123 | sed s/[0-9]/X/g;;exit" \
    "testXXX"

test_case "Sed character class [a-z]" \
    "fg sh;;echo ABC123abc | sed s/[a-z]/X/g;;exit" \
    "ABC123XXX"

test_case "Head command works" \
    "fg sh;;echo hello | head;;exit" \
    "hello"

echo
echo "--- File Operations Tests ---"

test_case "Mkdir creates directory" \
    "fg sh;;mkdir testdir;;ls;;exit" \
    "testdir"

test_case "File creation and read" \
    "fg sh;;echo data > file.txt;;cat file.txt;;exit" \
    "data"

test_case "Rm deletes file" \
    "fg sh;;echo x > f;;rm f;;ls f;;exit" \
    "cannot open"

echo
echo "--- Networking Tests ---"

test_case "ifconfig shows IP" \
    "ifconfig" \
    "10.0.2.15"

test_case "Ping works" \
    "ping -c 1 10.0.2.2" \
    "bytes"

echo
echo "--- Capability System Tests ---"

test_case "Capabilities initialized" \
    "caps" \
    "net\|fs\|spawn"

test_case "Dmesg shows capability enforcement" \
    "dmesg" \
    "cap"

echo
echo "=== Test Summary ==="
echo "Passed: $PASS"
echo "Failed: $FAIL"
echo

if [ $FAIL -eq 0 ]; then
    echo "✓ All tests passed!"
    exit 0
else
    echo "✗ Some tests failed"
    exit 1
fi
