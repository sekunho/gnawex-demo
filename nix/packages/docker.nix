{ dockerTools
, cacert
, app
}:
dockerTools.buildLayeredImage {
  name = "app";
  tag = "latest";

  contents = [
    cacert
    dockerTools.fakeNss
  ];

  extraCommands = ''
    mkdir -p data tmp
    chmod 1777 tmp
  '';

  config = {
    User = "65534:65534";
    Cmd = [ "${app}/bin/app" ];
    ExposedPorts."8080/tcp" = { };
    Env = [
      "APP_ENV=prod"
      "APP_SERVER_PORT=8080"
      "APP_DATABASE_PATH=/data/app.db"
      "HOME=/tmp"
      "SSL_CERT_FILE=${cacert}/etc/ssl/certs/ca-bundle.crt"
    ];
  };
}
