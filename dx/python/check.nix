{
  pkgs,
  src,
  python ? import ./environment.nix { inherit pkgs; },
}:
let
  command = import ./command.nix { inherit pkgs python; };
  run =
    name: script:
    pkgs.runCommand "python-${name}" { inherit src; } ''
      cd "$src"
      ${script}
      touch $out
    '';
in
{
  ruff = run "ruff" "${command.ruff} --no-cache --output-format concise .";
  ty = run "ty" command.ty;
  coverage = run "coverage" ''
    export COVERAGE_FILE=$TMPDIR/coverage PYTEST_ADDOPTS="-p no:cacheprovider" PYTHONDONTWRITEBYTECODE=1
    ${command.coverage}
  '';
}
