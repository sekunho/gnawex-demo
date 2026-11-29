# Environment

## Runtime

| Variable | Required | Default | Dev shell | Prod | Used for |
|---|---|---|---|---|---|
| `APP_ENV` | no | `prod` | `dev` | `prod` | `dev` or `prod`, anything else fails on boot |
| `APP_DATABASE_PATH` | yes | | `app.db` | `/data/app.db` | SQLite file, also where sqitch deploys |
| `APP_SERVER_STATIC_ASSETS_PATH` | yes | | `assets` | set by Nix | folder served at `/assets` |
| `APP_PASSWORD_PEPPER` | yes | | `dev-pepper` | Fly secret | secret mixed into every password hash (Argon2 secret) |
| `APP_SERVER_PORT` | no | `3000` | | `8080` | port the server listens on |
| `APP_SERVER_VERSION` | no | `dev` | | set by Nix | logged on boot |
| `APP_SERVER_COMMIT_HASH` | no | | | set by Nix | logged on boot |
| `APP_SERVER_NIX_PATH` | no | | | set by Nix | logged on boot |

## Build time

| Variable | Required | Default | Used for |
|---|---|---|---|
| `APP_ASSETS_DIST` | no | `assets/dist` | where `html` reads the asset manifest for hashed file names |
