#!/usr/bin/env bash
# How much does CI run? (job `changes`; `summary` in job `check`)
#
#   ci-scope.sh          reads the changed files, one per line, and EVENT,
#                        HEAD_REF and HEAVY (CI_HEAVY is on); prints set=full|light and why=
#   ci-scope.sh summary  reads HEAVY, CODE, FULL, SCOPE, WHY, SETS, PROOF; prints
#                        what was left out, for the run's summary page
#
# The heavy jobs run only in a run started by hand or while the repository variable
# CI_HEAVY is `true` (HEAVY=true), and that is the full set. Every other run is light, whatever this prints for its files.
#
# A single pull request gets the light set: lint, test, web and deploy. The full
# set runs on a push to dev, on a release carrier (batch/*, release/*), on a
# change to CI itself and on a change to the browser suites, which the light set
# leaves out and would otherwise first try on dev. Whenever this cannot decide, the answer is full.
#
# Nothing is merged or released on a light run: scripts/ci-merge and
# scripts/wait-verdict ask for the whole result of exactly that tree.
set -euo pipefail

if [ "${1:-}" = summary ]; then
	echo "### What this run covered"
	if [ "${HEAVY:-}" != true ]; then
		echo "**Light checks only: this green is not a test of the code.** Run here: changes, boundary, deploy."
		echo "The heavy tests (web, rust, both browser suites) run elsewhere: branches check-results/<tree>, judged by scripts/ci-verdict."
		echo "To run them here, start the workflow \`ci\` by hand on the branch."
		exit 0
	fi
	if [ "${CODE:-}" = false ]; then
		echo "No code checks: only documents changed."
		exit 0
	fi
	for p in ${PROOF:-}; do
		echo "Not run again: ${p%%:*} passed on exactly these files in run ${p##*:}."
	done
	if [ "${FULL:-}" = false ]; then
		echo "**Draft: lint and web only.** The rest runs when the pull request is marked ready."
		exit 0
	fi
	if [ "${SCOPE:-}" = light ]; then
		echo "**Light set, not a full green.** Why: ${WHY:-}."
		echo "Left out: rust (without-leads), rust (release), rust (cad), dashboard-e2e, site-e2e. They run on dev after the merge."
	else
		echo "Full set. Why: ${WHY:-}."
		echo "dashboard-e2e and site-e2e report on their own, outside this check."
	fi
	echo "Rust legs run now: ${SETS:-}. A leg of this set that is not listed passed on the same files before."
	exit 0
fi

full() {
	cat >/dev/null # whoever writes the list must not end on a closed pipe
	printf 'set=full\nwhy=%s\n' "$1"
	exit 0
}
[ "${HEAVY:-}" != true ] || full "the repository variable CI_HEAVY is on"
case "${EVENT:-}" in
pull_request) ;;
push) full "a push to dev" ;;
workflow_dispatch) full "started by hand" ;;
*) full "an event this rule does not know" ;;
esac
case "${HEAD_REF:-}" in
'') full "the branch name is unknown" ;;
batch/* | release/*) full "a release carrier" ;;
esac
n=0
while IFS= read -r f; do
	[ -n "$f" ] || continue
	n=$((n + 1))
	case "$f" in
	.github/* | scripts/ci* | scripts/test-ci*) full "it changes CI itself" ;;
	web/dashboard/e2e/* | web/dashboard/e2e-site/* | web/dashboard/playwright*.config.ts | web/dashboard/scripts/e2e*-docker.sh)
		full "it changes the browser tests" ;;
	esac
done
[ "$n" -gt 0 ] || full "the changed files are unknown"
printf 'set=light\nwhy=a single pull request\n'
