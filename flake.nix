{
  description = "Rust OS Development Environment — pure rust-overlay (traceable)";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-24.05";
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
          buildInputs = with pkgs; [
            rustToolchain
            llvm_17
            qemu
            gdb
            pkg-config
            limine
            xorriso
            mtools
            grub2
          ];

          shellHook = ''
            export PATH="${rustToolchain}/bin:$PATH"
            echo "Rust toolchain from overlay:"
            which rustc
            rustc --version
            command -v rustup && echo "FAIL: rustup is present" && exit 1 || echo "OK: no rustup"
            export CARGO_BUILD_JOBS=1
          '';
        };
      }
    );
}
