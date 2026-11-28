# Deployment

## Packaging

| Command | Builds |
|---|---|
| `nix build .#server` | server binary |
| `nix build .#app` | server + sqitch + sqlite, runs migrations then the server |
| `nix build .#packages.x86_64-linux.docker` | Docker image of `.#app` |

## Deploy

| Command | Does |
|---|---|
| `just image-build` | builds `image.tar.gz` for x86_64 Linux |
| `just push` | pushes to Fly registry |
| `just deploy` | pushes to registry and deploys |
