{
  description = "Rust OS Development Environment — pure rust-overlay (traceable)";

  inputs = {
    # Rust/llvm/grub stay on 24.05 + rust-overlay pin for reproducibility.
    nixpkgs.url = "github:nixos/nixpkgs/nixos-24.05";
    # Newer QEMU so in-shell runs match modern hosts better (still invoked with a clean env).
    
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay.url = "github:oxalica/rust-overlay";
  };

  outputs = { self, nixpkgs, flake-utils, rust-overlay }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs { inherit system overlays; };
        
        rustToolchain = pkgs.rust-bin.nightly."2025-08-01".default.override {
          targets = [ "x86_64-unknown-none" ];
          extensions = [ "rust-src" "llvm-tools-preview" ];
        };
      in
      {
        devShell = pkgs.mkShell {
          # Use stock qemu from the nixpkgs binary cache.
          # (qemu.override { alsaSupport = false; }) forces a local rebuild and
          # stalled Claude/QEMU smoke for many minutes — do not reintroduce
          # without a cached substitute.
          buildInputs = with pkgs; [
            rustToolchain
            llvm_17
            gdb
            pkg-config
            limine
            xorriso
            mtools
            grub2
            qemu
          ];

          shellHook = ''
            export PATH="${rustToolchain}/bin:$PATH"
            export RUSTOS_QEMU="$(command -v qemu-system-x86_64)"
            export RUSTOS_QEMU_BINDIR="$(dirname "$RUSTOS_QEMU")"
            echo "Rust toolchain from overlay:"
            which rustc
            rustc --version
            command -v rustup && echo "FAIL: rustup is present" && exit 1 || echo "OK: no rustup"
            echo "RustOS QEMU (use RUSTOS_QEMU / tools/qemu-run.sh only): $RUSTOS_QEMU"
            env -i "$RUSTOS_QEMU" --version 2>/dev/null | head -1
            export CARGO_BUILD_JOBS=1
          '';
        };
      }
    );
}
