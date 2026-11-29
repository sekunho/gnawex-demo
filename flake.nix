{
  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-26.05";
    nixpkgs-unstable.url = "github:nixos/nixpkgs/nixpkgs-unstable";
    crane.url = "github:ipetkov/crane";

    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
      inputs.rust-analyzer-src.follows = "";
    };
  };

  outputs = inputs:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "x86_64-darwin"
        "aarch64-darwin"
      ];

      # yoinked from isabel (thanks) https://github.com/isabelroses
      forAllSystems =
        function: inputs.nixpkgs.lib.genAttrs systems (system: function (import inputs.nixpkgs {
          inherit system;
          config.allowUnfree = true;
        }));

      unstable = pkgs: inputs.nixpkgs-unstable.legacyPackages.${pkgs.stdenv.hostPlatform.system};
      sqlite = pkgs: pkgs.sqlite.overrideAttrs { inherit ((unstable pkgs).sqlite) version src patches; };

      fenix = pkgs: inputs.fenix.packages.${pkgs.stdenv.hostPlatform.system}.stable;
      craneLib = pkgs: (inputs.crane.mkLib pkgs).overrideToolchain (fenix pkgs).minimalToolchain;
      devCraneLib = pkgs: (inputs.crane.mkLib pkgs).overrideToolchain (fenix pkgs).toolchain;
    in
    {
      templates = {
        rust-web = {
          path = ./.;
          description = "axum, maud and SQLite web app with auth, deployable to Fly";
        };

        default = inputs.self.templates.rust-web;
      };

      packages = forAllSystems (pkgs:
        let
          server = pkgs.callPackage ./nix/packages/server.nix { craneLib = (craneLib pkgs); inherit assets; sqlite = sqlite pkgs; };

          assets = pkgs.callPackage ./nix/packages/assets.nix { };

          app = pkgs.callPackage ./nix/packages/app.nix {
            inherit server;
            sqlite = sqlite pkgs;
            inherit assets;

            sqitch = pkgs.lib.fileset.toSource {
              root = ./.;
              fileset = pkgs.lib.fileset.unions [ ./sqitch.conf ./sql ];
            };

            commit = inputs.self.shortRev or inputs.self.dirtyShortRev or null;
          };
        in
        {
          inherit app assets server;
          default = app;
        } // pkgs.lib.optionalAttrs pkgs.stdenv.hostPlatform.isLinux {
          docker = pkgs.callPackage ./nix/packages/docker.nix { inherit app; };
        });

      checks = inputs.nixpkgs.lib.genAttrs [ "x86_64-linux" ] (system:
        let
          pkgs = inputs.nixpkgs.legacyPackages.${system};
        in
        {
          appSmokeTest = pkgs.callPackage ./nix/checks/app-smoke-test.nix { inherit (inputs.self.packages.${system}) app; };
        });

      devShells = forAllSystems (pkgs: {
          default = (devCraneLib pkgs).devShell {
            packages = with pkgs; [
              git

              pkg-config
              sqitchSqlite
              (sqlite pkgs)
              sqlfluff

              just
              minhtml
              nodejs

              sqlitebrowser

              inputs.nixpkgs-unstable.legacyPackages.${pkgs.stdenv.hostPlatform.system}.flyctl
              skopeo

              cargo-watch
              cargo-audit
              cargo-deny

              nixpkgs-fmt
              nil
            ];

            buildInputs = pkgs.lib.optionals pkgs.stdenv.hostPlatform.isDarwin [ pkgs.libiconv ];

            APP_ENV = "dev";
            APP_DATABASE_PATH = "app.db";
            APP_SERVER_STATIC_ASSETS_PATH = "assets";
            APP_PASSWORD_PEPPER = "dev-pepper";
          };
        });
    };
}
