#!/usr/bin/env bash
# Tests of scripts/ci-trim on a made-up target folder.
set -euo pipefail
here=$(CDPATH="" cd "$(dirname "$0")" && pwd)
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
d=$dir/debug
mkdir -p "$d/deps" "$d/incremental/x" "$d/.fingerprint/karb-core-1"

gone="deps/kernel_invariants-1a deps/kernel_invariants-1a.d deps/karb-2b deps/karb_core-3c.d
deps/libkarb_core-3c.rlib deps/libkarb_core-3c.rmeta karb libkarb_server.rlib karb.d incremental/x/y"
kept="deps/libserde-4d.rlib deps/serde-4d.d deps/libserde_derive-5e.so deps/libsqlite3_sys-6f.rmeta
.fingerprint/karb-core-1/lib-karb_core"
for f in $gone $kept; do echo x >"$d/$f"; done
chmod +x "$d/deps/kernel_invariants-1a" "$d/deps/karb-2b" "$d/karb" "$d/deps/libserde_derive-5e.so"

bash "$here/ci-trim" "$dir"
failed=0
for f in $gone; do
	[ ! -e "$d/$f" ] || { echo "FAIL still there: $f"; failed=1; }
done
for f in $kept; do
	[ -e "$d/$f" ] || { echo "FAIL removed: $f"; failed=1; }
done
bash "$here/ci-trim" "$dir/empty" || { echo "FAIL a folder with no build in it"; failed=1; }
[ "$failed" = 1 ] || echo "ok   our outputs go, foreign libraries and records stay"
exit "$failed"
