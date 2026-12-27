#!/usr/bin/env bash
# Run the public-site conformance suite (playwright.site.config.ts) in the
# Linux image CI uses, so screenshots match the committed baselines. It needs
# a Linux `karb`: built first in a Rust container (target dir cached in the
# `karb-e2e-target` volume; the dashboard build in web/dashboard/build is
# embedded, so run `pnpm build` before). Extra arguments go to
# `playwright test`, e.g. --update-snapshots. Baselines and results are
# copied back.
set -euo pipefail
cd "$(dirname "$0")/../../.."
root=$PWD
channel=$(sed -n 's/^channel = "\(.*\)"/\1/p' rust-toolchain.toml)
docker run --rm -v "$root":/src -v karb-e2e-target:/target -e CARGO_TARGET_DIR=/target \
	"rust:${channel}-bookworm" bash -c 'cd /src && cargo build -p karb-server --locked && cp /target/debug/karb /target/karb-linux'
version=$(node -p "require('./web/dashboard/node_modules/@playwright/test/package.json').version")
exec docker run --rm --ipc=host -e CI=1 -e E2E_HALF -e KARB_BIN=/target/karb-linux -v "$root":/src -v karb-e2e-target:/target:ro \
	"mcr.microsoft.com/playwright:v${version}-noble" bash -c '
	set -u
	mkdir -p /work
	cd /src
	tar --exclude=./web/dashboard/node_modules --exclude=./web/dashboard/.svelte-kit --exclude=./web/dashboard/build \
		--exclude=./web/dashboard/test-results-site -cf - packs crates/server/tests/fixtures/packs-before-stage5 crates/server/tests/fixtures/proof themes web/dashboard | tar -xf - -C /work
	cd /work/web/dashboard && npx --yes pnpm@9.15.4 install --frozen-lockfile >/dev/null
	npx --yes pnpm@9.15.4 exec playwright test -c playwright.site.config.ts "$@"; status=$?
	rm -rf /src/web/dashboard/e2e-site/__screenshots__ /src/web/dashboard/test-results-site
	cp -r e2e-site/__screenshots__ /src/web/dashboard/e2e-site/ 2>/dev/null || true
	cp -r test-results-site /src/web/dashboard/ 2>/dev/null || true
	exit $status' _ "$@"
