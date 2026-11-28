# GNAWEX

A take home project assignment using a toy project idea I had some time ago.

## Local setup

```sh
nix develop
just dev
just test
```

This assumes you have `nix` setup. If not, you'll have to source the Rust toolchain
(1.100) and `sqitch` and `npm`.

## Migrations and datafixes

For DB changes and datafixes, `sqitch` is used.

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

> [!IMPORTANT]
> AI was used in development for this take home project as it is one of the
requirements. The spec was created and planned first thoroughly before the actual
implementation which is what it used as basis.
