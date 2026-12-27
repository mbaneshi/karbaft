#!/usr/bin/env bash
# Is the Mac run (scripts/mac-check) the check before the merge? (job `changes`)
#
#   ci-gate.sh   reads the changed files, one per line, and EVENT and MAC_GATE
#                (the repository variable CI_MAC_GATE); prints gate=true|false
#
# gate=true: this pull request runs nothing on our own runner; the full run
# follows on dev after the merge, and no release goes without it. Only the exact
# word "true" switches this on. A change to CI itself cannot be tried on a Mac,
# and an unreadable list of files is not guessed about: both run as before.
set -euo pipefail

gate=false
if [ "${MAC_GATE:-}" = true ] && [ "${EVENT:-}" = pull_request ]; then
	n=0
	ci=false
	while IFS= read -r f; do
		[ -n "$f" ] || continue
		n=$((n + 1))
		case "$f" in
		.github/* | scripts/ci* | scripts/test-ci* | scripts/mac-* | scripts/check-* | scripts/test-mac-* | scripts/test-check-*) ci=true ;;
		esac
	done
	if [ "$n" -gt 0 ] && [ "$ci" = false ]; then gate=true; fi
fi
echo "gate=$gate"
