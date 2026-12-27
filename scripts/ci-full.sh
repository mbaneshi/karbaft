#!/usr/bin/env bash
# Do the long jobs run? (job `changes`, step `diff`)
#
#   ci-full.sh   reads CODE, EVENT, DRAFT (as the event's payload has it), REPO
#                and PR; prints full=true|false
#
# The payload is a picture of the moment of the event. A push and "ready for
# review" a few seconds apart start two runs, the concurrency group cancels one
# of them, and the one left may still say "draft" about a pull request that is
# ready. Its short jobs would turn `check` green. So "draft" is only believed
# when GitHub says so now; an answer that cannot be read means "not a draft".
set -euo pipefail

full=${CODE:-true}
if [ "$full" = true ] && [ "${EVENT:-}" = pull_request ] && [ "${DRAFT:-}" = true ]; then
	now=$(gh api "repos/${REPO:-}/pulls/${PR:-}" --jq .draft) || now=
	[ "$now" != true ] || full=false
fi
echo "full=$full"
