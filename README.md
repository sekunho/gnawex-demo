# rust-web template

## Run locally

```sh
nix develop
just dev
just test
```

## Migrations and datafixes

```sh
sqitch add <name> -t app -n "<note>"
just migrate
```

## Packaging

| Command | Builds |
|---|---|
| `nix build .#server` | server binary |
| `nix build .#app` | server + sqitch + sqlite, runs migrations then the server |
| `nix build .#packages.x86_64-linux.docker` | Docker image of `.#app` |

## Deploy (Fly)

1. Set a unique `app` name in `fly.toml`.
2. `flyctl auth login`
3. `just fly-setup`: creates the app and a 1GB volume in `mad`
4. `just deploy`: builds the image with nix, pushes it to `registry.fly.io` with skopeo, then `flyctl deploy --image`

## Adding or changing an asset

Commit the precompressed files next to it:

```sh
brotli --best --lgwin=24 --force --keep -o FILE.br FILE
zopfli --i1000 --gzip -c FILE > FILE.gz
```
