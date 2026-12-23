# Common tasks. `just` lists them.

default:
    @just --list

# Build the dashboard (the server embeds it, so run this first on a fresh clone).
dashboard:
    pnpm -C web/dashboard install --frozen-lockfile
    pnpm -C web/dashboard build

# The main local checks. CI runs more: the feature variants, the shell tests and the e2e suites (.github/workflows/ci.yml).
check: check-web check-rust

# Frontend only, the same steps as CI's `web` job. Needs node and pnpm, no Rust.
check-web:
    pnpm -C web/dashboard install --frozen-lockfile
    pnpm -C web/dashboard tokens:check
    pnpm -C web/dashboard lint:styles
    pnpm -C web/dashboard check
    pnpm -C web/dashboard test

# Rust only. The server embeds the dashboard build, so it is built first.
check-rust: dashboard
    cargo fmt --all --check
    cargo clippy --all-targets -- -D warnings
    cargo test --workspace

# Test the agent guard hook (scripts/agent-guard).
test-agent-guard:
    bash scripts/test-agent-guard

# Run a site locally. dev.toml is yours to write (gitignored); deploy/site.toml.example lists the keys.
serve config="dev.toml": dashboard
    cargo run --bin karb -- serve --config {{config}}

# Dashboard dev server with hot reload (proxies /v1 to 127.0.0.1:8080).
dev:
    pnpm -C web/dashboard dev

# Release binary for this machine, with the features production ships (leads, no shop).
release: dashboard
    cargo build --release --locked --no-default-features --features leads --bin karb

# Container image for this machine's architecture.
# Carries the version and commit, so the binary does not report the Cargo.toml placeholder version.
image:
    docker build -f deploy/Dockerfile --build-arg KARB_VERSION=$(git describe --tags --always) --build-arg KARB_BUILD=$(git rev-parse --short=12 HEAD) -t karb .

# Scaffold a new Karb (module crate) and add it to the binary: just new-karb crm
new-karb name:
    scripts/new-karb {{name}}
