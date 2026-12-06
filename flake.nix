{
  description = "listen flake";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

    nixpkgs-unstable.url = "github:NixOS/nixpkgs/nixpkgs-unstable";

    git-hooks = {
      url = "github:cachix/git-hooks.nix";
      inputs.nixpkgs.follows = "nixpkgs-unstable";
    };

    treefmt-nix = {
      url = "github:numtide/treefmt-nix";
      inputs.nixpkgs.follows = "nixpkgs-unstable";
    };

    crane.url = "github:ipetkov/crane";

    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs-unstable";
    };
  };

  outputs =
    {
      nixpkgs,
      nixpkgs-unstable,
      git-hooks,
      treefmt-nix,
      crane,
      rust-overlay,
      ...
    }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      dxPkgs = nixpkgs-unstable.legacyPackages.${system};
      inherit (pkgs) lib;
      rustBin = rust-overlay.lib.mkRustBin { } dxPkgs;
      toolchain = rustBin.fromRustupToolchainFile ./dx/rust/rust-toolchain.toml;
      craneLib = (crane.mkLib dxPkgs).overrideToolchain (_: toolchain);
      isRustSource =
        path: type:
        craneLib.filterCargoSources path type
        || lib.hasInfix "/maest" path
        || lib.hasSuffix ".log" path
        || lib.hasInfix "/src/args_test/help/" path
        || lib.hasSuffix "/listen.ron" path;
      rustSrc = lib.cleanSourceWith {
        src = ./.;
        filter = isRustSource;
        name = "source";
      };
      duckdbEnv = {
        DUCKDB_LIB_DIR = "${lib.getLib pkgs.duckdb}/lib";
        DUCKDB_INCLUDE_DIR = "${lib.getDev pkgs.duckdb}/include";
      };
      rustBuildInput = [
        pkgs.openssl
        pkgs.duckdb
      ];
      rustNativeBuildInput = [ pkgs.pkg-config ];
      rustBuildArgument = duckdbEnv // {
        buildInputs = rustBuildInput;
        nativeBuildInputs = rustNativeBuildInput;
      };
      rustCheck = import ./dx/rust/check.nix {
        inherit craneLib;
        pkgs = dxPkgs;
        src = rustSrc;
        buildArgument = rustBuildArgument;
      };
      realWorld = import ./dx/rust/real-world {
        inherit craneLib;
        pkgs = dxPkgs;
        src = rustSrc;
        buildArgument = rustBuildArgument;
        allowProgram = [
          "declarative_listen"
          "rsgain"
        ];
        dataDir = [ "output" ];
      };
      format = treefmt-nix.lib.evalModule dxPkgs {
        imports = [ ./dx/format/treefmt.nix ];
        programs.rustfmt.package = toolchain;
      };
      treefmt = format.config.build.wrapper;
      python = import ./dx/python/environment.nix {
        pkgs = dxPkgs;
        packageList = [
          dxPkgs.python3Packages.matplotlib
          dxPkgs.python3Packages.numpy
          dxPkgs.python3Packages.torch
          dxPkgs.python3Packages.transformers
        ];
      };
      pythonCheck = import ./dx/python/check.nix {
        inherit python;
        pkgs = dxPkgs;
        src = ./.;
      };
      hook = import ./dx/hook {
        inherit git-hooks treefmt;
        pkgs = dxPkgs;
        src = ./.;
        extraHook = lib.mkMerge [
          (import ./dx/rust/hook { pkgs = dxPkgs; })
          {
            file-size.excludes = [
              "^listen\\.ron$"
              "^history\\.svg$"
            ];
            ascii-only.excludes = [
              "^\\.github/workflows/graph\\.yml$"
              "^src/alias_test\\.rs$"
              "^src/declaration/parse_test\\.rs$"
              "^src/library/gain_test\\.rs$"
              "^src/library/sparse_test\\.rs$"
              "^src/library/tag_test\\.rs$"
              "^src/outlier/analyze/analysis_test\\.rs$"
              "^src/outlier/song/artist\\.rs$"
              "^src/outlier/song/comparable_test\\.rs$"
              "^src/outlier/song/title\\.rs$"
              "^src/recommend/consider/render_test\\.rs$"
              "^src/romaji/romanize_test\\.rs$"
              "^src/romaji/script_test\\.rs$"
              "^src/sync/tag_test\\.rs$"
            ];
          }
          (import ./dx/python/hook {
            inherit python;
            pkgs = dxPkgs;
          })
        ];
      };
      command = import ./nix/command { inherit pkgs; };
    in
    {
      formatter.${system} = treefmt;

      checks.${system} = {
        pre-commit = hook;
        real-world = realWorld;
        inherit (rustCheck)
          clippy
          clippy-subset
          coverage
          deny
          workspace-lint
          ;
        inherit (pythonCheck) ruff ty;
        python-coverage = pythonCheck.coverage;
        treefmt = format.config.build.check ./.;
      };

      devShells.${system}.default = import ./dx/nix/shell.nix {
        inherit hook;
        pkgs = dxPkgs;
        packageList = [
          toolchain
          dxPkgs.cargo-llvm-cov
          dxPkgs.cargo-outdated
          python
          dxPkgs.ruff
          dxPkgs.ty
          (import ./dx/python/coverage {
            inherit python;
            pkgs = dxPkgs;
          })
          pkgs.git
          pkgs.mpc
          pkgs.ffmpeg
          pkgs.rsgain
          pkgs.scdl
          pkgs.yt-dlp
          pkgs.wl-clipboard
          pkgs.xdg-utils
          pkgs.uutils-coreutils-noprefix
          pkgs.rsync
          pkgs.gnutar
          pkgs.bzip2
        ]
        ++ rustBuildInput
        ++ rustNativeBuildInput
        ++ import ./dx/rust/wrapper { pkgs = dxPkgs; }
        ++ command;
        env = duckdbEnv;
        shellHook = ''
          export COVERAGE_RCFILE="$DX_DIR/python/coverage.toml"
          ${builtins.readFile ./nix/shell-hook.bash}
        '';
      };
    };
}
