#!/usr/bin/env bash
# Run the dashboard Playwright suite in the same Linux image CI uses, so
# screenshots match the committed baselines (fonts render differently on
# macOS). Extra arguments go to `playwright test`, e.g. --update-snapshots.
# The dashboard source and the public theme's static files (the icon sprite)
# are copied into the container (host node_modules hold native binaries for
# the host); baselines and results are copied back.
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(node -p "require('./node_modules/@playwright/test/package.json').version")
exec docker run --rm --ipc=host -e CI=1 -v "$PWD":/src -v "$PWD/../../themes/default/static":/theme-static:ro "mcr.microsoft.com/playwright:v${version}-noble" bash -c '
	set -u
	mkdir -p /work/web/dashboard /work/themes/default && cp -r /theme-static /work/themes/default/static
	cd /src
	tar --exclude=./node_modules --exclude=./.svelte-kit --exclude=./build --exclude=./test-results -cf - . | tar -xf - -C /work/web/dashboard
	# Node 26 images ship without corepack: fall back to the standalone pnpm binary
	if ! corepack enable >/dev/null 2>&1; then
		arch=$(uname -m); [ "$arch" = aarch64 ] && arch=arm64; [ "$arch" = x86_64 ] && arch=x64
		curl -fsSL -o /usr/local/bin/pnpm "https://github.com/pnpm/pnpm/releases/download/v9.15.4/pnpm-linuxstatic-$arch" && chmod +x /usr/local/bin/pnpm || exit 1
	fi
	cd /work/web/dashboard && pnpm install --frozen-lockfile 2>&1 | tail -15; [ ${PIPESTATUS[0]} -eq 0 ] || exit 1
	pnpm exec playwright test "$@"; status=$?
	rm -rf /src/e2e/__screenshots__ /src/test-results
	cp -r e2e/__screenshots__ /src/e2e/ 2>/dev/null || true
	cp -r test-results /src/ 2>/dev/null || true
	exit $status' _ "$@"
