{ pkgs ? import <nixpkgs> {} }:

let
  runtimeLibs = with pkgs; [
    wayland
    libxkbcommon
    libGL
    fontconfig
  ];
in
pkgs.mkShell {
  name = "baru-dev";

  packages = with pkgs; [
    rustc
    cargo
    rust-analyzer
    rustfmt
    clippy
    pkg-config
    fontconfig

    slint-lsp
  ];

  LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath runtimeLibs;

  PKG_CONFIG_PATH = "${pkgs.fontconfig.dev}/lib/pkgconfig";

  shellHook = ''
    echo "Baru development environment.."
    rustc --version
  '';
}
