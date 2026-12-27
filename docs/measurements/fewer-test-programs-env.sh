# CI's settings (.github/workflows/ci.yml, job `rust`). S: a folder outside the repository.
# Also needed once: mkdir -p .cargo && cp .github/ci-cargo.toml .cargo/config.toml
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_STRIP=symbols CARGO_PROFILE_TEST_STRIP=symbols CARGO_INCREMENTAL=0 CARGO_TERM_COLOR=never
S=${S:?set S to a scratch folder outside the repository}
export CARGO_TARGET_DIR=${T:-$S/target}
cd "$(git rev-parse --show-toplevel)"
