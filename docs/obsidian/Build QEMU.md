# Build & QEMU

**Tree:** `/home/John/github-projects/rustos/rust-os-build`

```bash
cd /home/John/github-projects/rustos/rust-os-build
nix develop --impure --no-update-lock-file
tools/build.sh
tools/qemu-run.sh "help" 3
# or full suite:
tools/test.sh
```

`RUSTOS_BUILD` defaults to this repo. Override only if you intentionally use another dir.
