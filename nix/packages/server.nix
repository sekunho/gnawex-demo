{ lib
, stdenv
, craneLib
, pkg-config
, sqlite
, libiconv
, assets
,
}:
let
  root = ../..;

  src = lib.fileset.toSource {
    inherit root;
    fileset = lib.fileset.unions [
      (craneLib.fileset.commonCargoSources root)
      (lib.fileset.fileFilter (file: file.hasExt "sql") (root + "/crates"))
    ];
  };

  commonArgs = {
    inherit src;
    strictDeps = true;
    doCheck = false;
    pname = "server";
    nativeBuildInputs = [ pkg-config ];
    buildInputs = [ sqlite ] ++ lib.optionals stdenv.hostPlatform.isDarwin [ libiconv ];
  };

  cargoArtifacts = craneLib.buildDepsOnly commonArgs;
in
craneLib.buildPackage (
  commonArgs
    // {
    inherit cargoArtifacts;
    APP_ASSETS_DIST = "${assets}/dist";
  }
)
