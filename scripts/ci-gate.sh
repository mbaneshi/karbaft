#!/usr/bin/env bash
# Is the Mac run (scripts/mac-check) the check before the merge? (job `changes`)
#
#   ci-gate.sh   reads the changed files, one per line, and EVENT and MAC_GATE
#                (the repository variable CI_MAC_GATE); prints gate=true|false|docs
#
# gate=docs: only documents changed, so there is nothing to test either way.
# gate=true: this pull request runs nothing on our own runner; the full run
# follows on dev after the merge, and no release goes without it. Only the exact
# word "true" switches this on. A change to CI itself cannot be tried on a Mac,
# and an unreadable list of files is not guessed about: both run as before.
set -euo pipefail

gate=false
if [ "${MAC_GATE:-}" = true ] && [ "${EVENT:-}" = pull_request ]; then
	n=0
	ci=false
	code=false
	while IFS= read -r f; do
		[ -n "$f" ] || continue
		n=$((n + 1))
		case "$f" in
		.github/* | scripts/ci* | scripts/test-ci* | scripts/mac-* | scripts/check-* | scripts/boundary-rises | scripts/test-mac-* | scripts/test-check-*) ci=true ;;
		esac
		case "$f" in
		docs/architecture/SYSTEM_MAP.md) code=true ;;
		docs/*) ;;
		*/*) code=true ;;
		*.md) ;;
		*) code=true ;;
		esac
	done
	if [ "$n" -gt 0 ] && [ "$ci" = false ]; then
		gate=true
		[ "$code" = true ] || gate=docs
	fi
else
	# The list is read to its end all the same: a writer that comes late to a closed pipe
	# dies of it (exit 141), and with it a caller under pipefail.
	[ -t 0 ] || cat >/dev/null
fi
echo "gate=$gate"
