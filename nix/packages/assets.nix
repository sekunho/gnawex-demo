{ buildNpmPackage
, lib
,
}:
buildNpmPackage {
  name = "assets";
  version = "0.1.0";
  src = lib.fileset.toSource {
    root = ../../assets;
    fileset = ../../assets;
  };
  npmDepsHash = "sha256-5Xu4uKOdSoErlHXUq/jZkfpjQb8Oe5kocWEu+RdkcSQ=";

  installPhase = ''
    runHook preInstall
    npm run build
    mkdir -p $out
    cp -r dist $out/
    cp -r images $out/
    runHook postInstall
  '';
}
