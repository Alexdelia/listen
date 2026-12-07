{ pkgs }:
let
  program = pkgs.concatText "real-world-detect.awk" [
    ./path.awk
    ./attribution.awk
    ./rule.awk
    ./detect.awk
  ];
in
pkgs.writeShellApplication {
  name = "real-world-detect";
  runtimeInputs = [ pkgs.gawk ];
  text = builtins.replaceStrings [ "@program@" ] [ "${program}" ] (builtins.readFile ./detect.bash);
}
