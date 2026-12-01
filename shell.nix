{ pkgs ? import <nixpkgs> { } }:
let
  windows = pkgs.pkgsCross.mingwW64;
in
windows.mkShell {
  nativeBuildInputs = [
    pkgs.stdenv.cc
    pkgs.cargo
    pkgs.rustfmt
    pkgs.nsis
    windows.buildPackages.rustc
    windows.buildPackages.clippy
  ];
  NIX_LDFLAGS_x86_64_w64_mingw32 = "-L${windows.windows.pthreads}/lib";
  CARGO_BUILD_TARGET = "x86_64-pc-windows-gnu";
  CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = "${windows.stdenv.cc.targetPrefix}cc";
}
