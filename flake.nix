{
  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-25.11";
    crane.url = "github:ipetkov/crane";
    flake-utils.url = "github:numtide/flake-utils";
  };
  outputs = {
    self,
    nixpkgs,
    crane,
    flake-utils,
  }:
    flake-utils.lib.eachDefaultSystem (
      system: let
        pkgs = nixpkgs.legacyPackages.${system};
        lib = pkgs.lib;
        craneLib = crane.mkLib pkgs;
        src = lib.cleanSourceWith {
          src = lib.cleanSource ./.;
          filter = orig_path: type: let
            fromCrane = craneLib.filterCargoSources orig_path type;
            isOpenapi = (builtins.match ".*/openapi/.*\\.json(-patch)?" orig_path) != null;
          in
            fromCrane || isOpenapi;
          name = "sources";
        };
        commonArgs = {
          inherit src;
          strictDeps = true;
          buildInputs = [];
        };
        cargoArtifacts = craneLib.buildDepsOnly commonArgs;
        # universalis-api = craneLib.buildPackage (commonArgs // {inherit cargoArtifacts;});
      in {
        checks = {
          # inherit universalis-api;
          universalis-api-clippy = craneLib.cargoClippy (commonArgs
            // {
              inherit cargoArtifacts;
              cargoClippyExtraArgs = "--all-targets -- --deny warnings";
            });
          universalis-api-doc = craneLib.cargoDoc (commonArgs // {inherit cargoArtifacts;});
          universalis-api-fmt = craneLib.cargoFmt {inherit src;};
        };
        # packages.default = universalis-api;
        # apps.default = flake-utils.lib.mkApp {
        #   drv = universalis-api;
        # };
        devShells.default = craneLib.devShell {
          checks = self.checks.${system};
          packages = [];
        };
      }
    );
}
