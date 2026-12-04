{ pkgs }:
let
  detect = import ../detect.nix { inherit pkgs; };
  detectTest = pkgs.writeShellApplication {
    name = "real-world-detect-test";
    runtimeInputs = [
      detect
      pkgs.uutils-coreutils-noprefix
    ];
    text = builtins.readFile ./detect_test.bash;
  };
in
pkgs.runCommand "real-world-detect-test" { } ''
  ${pkgs.lib.getExe detectTest}
  touch $out
''
