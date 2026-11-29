{ runCommand
, curl
, app
,
}:
runCommand "app-smoke-test" { nativeBuildInputs = [ curl ]; } ''
  export HOME=$TMPDIR APP_ENV=prod APP_DATABASE_PATH=$TMPDIR/app.db APP_PASSWORD_PEPPER=smoke APP_SERVER_PORT=3000
  ${app}/bin/app &
  for _ in $(seq 30); do curl -sf -o /dev/null localhost:9090/healthz && break; sleep 1; done
  curl -sf -o /dev/null -w "healthz: %{http_code}\n" localhost:9090/healthz
  kill $!
  touch $out
''
