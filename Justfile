app := `sed -n 's/^app = "\(.*\)"/\1/p' fly.toml`
tag := `git rev-parse --short HEAD 2>/dev/null || echo dev`
image := "registry.fly.io/" + app + ":" + tag

migrate-up:
    sqitch deploy app --db-name "${APP_DATABASE_PATH}"
    sqitch deploy app-datafixes --db-name "${APP_DATABASE_PATH}"

build-assets:
    cd assets && npm install --silent && npm run build

watch-assets:
    cd assets && npm run watch

dev: migrate-up build-assets
    cargo run --bin server

test: build-assets
    cargo test

# For macOS maybe something like https://github.com/NixOS/nixpkgs/blob/master/doc/packages/darwin-builder.section.md
# if on nix-darwin or idk use Linux D:
image-build:
    nix build .#packages.x86_64-linux.docker -o image.tar.gz

app-smoke-test:
    nix build .#checks.x86_64-linux.appSmokeTest -L

push: app-smoke-test
    skopeo copy --dest-creds "x:$(flyctl auth token)" docker-archive:image.tar.gz docker://{{image}}

deploy: push
    flyctl deploy --image {{image}} --ha=false
