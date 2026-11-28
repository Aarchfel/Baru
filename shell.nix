{ pkgs ? import <nixpkgs> {} }:

pkgs.mkShell {
  buildInputs = with pkgs; [
    rustc
    cargo
    rust-analyzer
    rustfmt
    clippy
    pkg-config

    libxkbcommon
    libGL
    vulkan-loader
    fontconfig
  ];
}
