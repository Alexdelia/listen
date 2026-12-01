{ pkgs, python }:
let
  inherit (pkgs) lib;
in
{
  ruff = "${lib.getExe pkgs.ruff} check --force-exclude";
  ty = "${lib.getExe pkgs.ty} check --python ${python}";
  coverage = lib.getExe (import ./coverage { inherit pkgs python; });
}
