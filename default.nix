{ pkgs ? import <nixpkgs> {} }:

pkgs.stdenv.mkDerivation {
  name = "rust-os";
  src = ./.;

  buildInputs = with pkgs; [
    (rust-bin.nightly.latest.default.override {
      targets = [ "x86_64-unknown-none" ];
    })
    qemu
    gdb
  ];

  buildPhase = ''
    cargo build --release --target x86_64-unknown-none
  '';

  installPhase = ''
    mkdir -p $out/bin
    cp target/x86_64-unknown-none/release/kernel $out/bin/
  '';
}
