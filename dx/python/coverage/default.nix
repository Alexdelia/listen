{ pkgs, python }:
pkgs.writeShellApplication {
  name = "python-coverage";
  runtimeInputs = [ python ];
  runtimeEnv.COVERAGE_RCFILE = ../coverage.toml;
  text = builtins.readFile ./coverage.bash;
}
