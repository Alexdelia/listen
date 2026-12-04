{
  pkgs,
  craneLib,
  src,
  buildArgument ? { },
  allowProgram ? [ ],
  dataDir ? [ ],
}:
let
  inherit (pkgs) lib;
  detect = import ./detect.nix { inherit pkgs; };
  baseBuild = {
    inherit src;
    strictDeps = true;
    CARGO_PROFILE = "dev";
  }
  // buildArgument;
  cargoArtifacts = craneLib.buildDepsOnly baseBuild;
  traced = lib.concatStringsSep "," [
    "%file"
    "connect"
    "sendto"
    "sendmsg"
    "sendmmsg"
    "clone"
    "clone3"
    "fork"
    "vfork"
  ];
in
craneLib.mkCargoDerivation (
  baseBuild
  // {
    inherit cargoArtifacts;
    CARGO_PROFILE = "";
    pnameSuffix = "-real-world";
    doInstallCargoArtifacts = false;
    REAL_WORLD_ALLOW_PROGRAM = lib.concatStringsSep " " allowProgram;
    REAL_WORLD_DATA_DIR = lib.concatStringsSep " " dataDir;
    nativeBuildInputs = (buildArgument.nativeBuildInputs or [ ]) ++ [
      pkgs.cargo-nextest
      pkgs.strace
      detect
    ];
    buildPhaseCargoCommand = ''
      trace="$TMPDIR/real-world.strace"
      status=0
      strace -f -qq -y -s 4096 -e trace=${traced} -e signal=none -o "$trace" \
        cargo nextest run --locked --config-file ${../nextest.toml} --profile coverage --no-fail-fast || status=$?
      REAL_WORLD_SOURCE="$PWD" \
        REAL_WORLD_TARGET="$(realpath --canonicalize-missing "''${CARGO_TARGET_DIR:-target}")" \
        REAL_WORLD_TMPDIR="$TMPDIR" \
        REAL_WORLD_HOME="$HOME" \
        real-world-detect "$trace" || status=1
      [ "$status" -eq 0 ] || exit "$status"
    '';
  }
)
