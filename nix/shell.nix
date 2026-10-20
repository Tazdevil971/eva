{ pkgs }:
pkgs.mkShell {
  nativeBuildInputs = [
    pkgs.eva-toolchain.normal
    pkgs.probe-rs-tools
  ];
}
