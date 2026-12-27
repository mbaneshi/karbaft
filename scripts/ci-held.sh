#!/usr/bin/env bash
# Is this run held back? (job `changes`, step `diff`)
#
#   ci-held.sh   reads EVENT, AUTHOR (who opened the pull request) and ATTEMPT;
#                prints held=true|false
#
# A pull request opened by Dependabot is not tested by itself: a weekly batch of
# them took the test machine while other work waited. Somebody asks for its tests
# with "Re-run all jobs" (ATTEMPT past 1), or puts it in a bundle, which is an
# ordinary pull request. A held run tests nothing, and `check` says so.
set -euo pipefail

held=false
if [ "${EVENT:-}" = pull_request ] && [ "${AUTHOR:-}" = 'dependabot[bot]' ] && [ "${ATTEMPT:-1}" = 1 ]; then
	held=true
fi
echo "held=$held"
