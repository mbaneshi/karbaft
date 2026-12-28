#!/usr/bin/env bash
# Only the named files build a site. A third engine turns this red: hand the job to
# karb-job-runner instead. To add a builder, say why in deploy/README.md and name it here.
#   karb-job-runner  the engine
#   karb-provision   a site for a country other than Iran, until the runner takes a host and a country
#   restore-drill    builds a throwaway spare to restore into, not a business's site
set -euo pipefail
cd "${1:-$(dirname "$0")/..}"
allowed='deploy/karb-job-runner deploy/karb-provision deploy/restore-drill'
# karb-ctl under any of its names, then the step that makes a site or fills one; comments and messages
# that only print the command do not count.
ctl='(karb-ctl|KARB_CTL[})"]*|\bCTL|\bctl|ctl_said)["'\'',)]*[[:space:]]+'
call="${ctl}[\"']?(provision|pack-apply)([^a-z_-]|\$)|${ctl}[\"']?exec\b.*pack[\"',]*[[:space:]]+[\"']?apply"
found=$(for f in $(find deploy scripts -type f ! -name 'test-*' ! -name '*.md' ! -name karb-ctl | sort); do
	code=$(grep -IvE '^[[:space:]]*#|(die|say|echo|note) "' "$f" || true)
	if grep -qE -e "$call" <<<"$code"; then echo "$f"; fi
done)
extra=$(comm -13 <(tr ' ' '\n' <<<"$allowed" | sort) <(echo "$found") | grep . || true)
missing=$(comm -23 <(tr ' ' '\n' <<<"$allowed" | sort) <(echo "$found") | grep . || true)
if [[ -n $extra ]]; then
	echo "FAIL: another file builds a site: ${extra//$'\n'/ }" >&2
	exit 1
fi
if [[ -n $missing ]]; then
	echo "FAIL: named as a builder and builds nothing (or this test no longer sees it): ${missing//$'\n'/ }" >&2
	exit 1
fi
echo "ok   one engine: $allowed are the only builders"
