{
  pkgs,
  python ? import ../environment.nix { inherit pkgs; },
}:
let
  command = import ../command.nix { inherit pkgs python; };
  prePush = entry: {
    enable = true;
    inherit entry;
    pass_filenames = false;
    always_run = true;
    stages = [ "pre-push" ];
  };
in
{
  ruff-check = {
    enable = true;
    entry = command.ruff;
    types = [ "python" ];
  };
  ty-check = prePush command.ty;
  python-coverage = prePush command.coverage;
}
