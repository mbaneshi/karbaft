# Common tasks. `just` lists them.

default:
    @just --list

# Build the dashboard (the server embeds it, so run this first on a fresh clone).
dashboard:
    pnpm -C web/dashboard install --frozen-lockfile
    pnpm -C web/dashboard build

# Everything CI runs.
check: dashboard
    pnpm -C web/dashboard check
    pnpm -C web/dashboard test
    cargo fmt --all --check
    cargo clippy --all-targets -- -D warnings
    cargo test --workspace

# Run a site locally.
serve config="dev.toml": dashboard
    cargo run --bin karb -- serve --config {{config}}

# Dashboard dev server with hot reload (proxies /v1 to 127.0.0.1:8080).
dev:
    pnpm -C web/dashboard dev

# Release binary for this machine.
release: dashboard
    cargo build --release --locked --bin karb

# Container image for this machine's architecture.
image:
    docker build -f deploy/Dockerfile -t karb .

# Scaffold a new Karb (module crate) and add it to the binary: just new-karb crm
new-karb name:
    scripts/new-karb {{name}}
