{ lib
, coreutils
, writeShellApplication
, sqitchSqlite
, sqlite
, server
, assets
, commit
, sqitch
,
}:
writeShellApplication {
  name = "app";
  runtimeInputs = [
    coreutils
    sqitchSqlite
    sqlite
    server
  ];
  text = ''
    : "''${APP_DATABASE_PATH:=app.db}"
    : "''${APP_SERVER_STATIC_ASSETS_PATH:=${assets}}"
    export APP_DATABASE_PATH APP_SERVER_STATIC_ASSETS_PATH

    export APP_SERVER_NIX_PATH="${server}/bin/server"
    ${lib.optionalString (commit != null) ''export APP_SERVER_COMMIT_HASH="${commit}"''}
    export APP_SERVER_VERSION="${server.version}"

    APP_DATABASE_PATH="$(realpath -m "$APP_DATABASE_PATH")"
    (
      cd ${sqitch}
      sqitch deploy app --db-name "$APP_DATABASE_PATH"
      sqitch deploy app-datafixes --db-name "$APP_DATABASE_PATH"
    )

    exec server
  '';
}
