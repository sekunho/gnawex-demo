# Local Setup

Honestly, your life will be easy if you use `nix`. :D

## Using `nix`

```sh
nix develop
just dev
just test
```

## Using...other things

Install these first:

| Tool | Version | macOS | Linux |
|---|---|---|---|
| Rust | 1.100 | `rustup` | `rustup` |
| sqlite3 | 3.53.3 | preinstalled | `apt install sqlite3` |
| sqitch (SQLite) | 1.5.2 | `brew tap sqitchers/sqitch && brew install sqitch --with-sqlite-support` | `apt install sqitch libdbd-sqlite3-perl` |
| Node.js + npm | 24.22.3 + 11.19.1 | `brew install node` | `apt install nodejs npm` |
| just | 1.51.0 | `brew install just` | `cargo install just` |

Set the same env vars the Nix shell sets:

```sh
export APP_ENV=dev
export APP_DATABASE_PATH=app.db
export APP_SERVER_STATIC_ASSETS_PATH=assets
export APP_PASSWORD_PEPPER=dev-pepper
```

Then run it:

```sh
just dev
```

`just dev` runs the migrations and datafixes, builds the assets, then starts the server on http://localhost:3000.

To load the test users and orders:

```sh
sqlite3 app.db < sql/dev/seed.sql
```

## Migrations and datafixes

For DB changes and datafixes, `sqitch` is used.

```sh
just migrate
```
