#!/usr/bin/env bash
# Tests of scripts/ci-held.sh, and of what ci.yml does with its answer.
set -euo pipefail
here=$(CDPATH="" cd -- "$(dirname "$0")" >/dev/null && pwd)
yml=$here/../.github/workflows/ci.yml

failed=0
ok() { echo "ok   $1"; }
bad() {
	echo "FAIL $1"
	failed=1
}
is() { # name, wanted, EVENT, AUTHOR, ATTEMPT
	got=$(EVENT=$3 AUTHOR=$4 ATTEMPT=$5 bash "$here/ci-held.sh")
	if [ "$got" = "held=$2" ]; then ok "$1"; else bad "$1: $got, not held=$2"; fi
}

is "a Dependabot pull request: held" true pull_request 'dependabot[bot]' 1
is "the same, somebody re-ran it: tested" false pull_request 'dependabot[bot]' 2
is "an ordinary pull request" false pull_request someone 1
is "a bundle that holds Dependabot's commits, opened by a person" false pull_request someone 1
is "dev after the merge of Dependabot's work" false push '' 1

# The workflow: a held run needs no code check (so no job on our runner starts),
# and `check` fails before anything else it does.
has() { if grep -qF -- "$2" <<<"$3"; then ok "$1"; else bad "$1"; fi; }
changes=$(awk '/^  changes:/ {on = 1; next} on && /^  [a-z]/ {exit} on' "$yml")
check=$(awk '/^  check:/ {on = 1; next} on && /^  [a-z]/ {exit} on' "$yml")
# shellcheck disable=SC2016 # the workflow's own words, not to be expanded
has "the diff step asks, by the author of the pull request" 'AUTHOR: ${{ github.event.pull_request.user.login }}' "$changes"
# shellcheck disable=SC2016
has "a held run needs no code check" '[ "$held" != held=true ] || code=false' "$changes"
# shellcheck disable=SC2016
has "the answer reaches check" 'held: ${{ steps.diff.outputs.held }}' "$changes"
has "check says it was not run" "if: needs.changes.outputs.held == 'true'" "$check"
has "and fails" 'exit 1' "$(grep -A6 'NOT RUN' <<<"$check")"
# No code check means: no long jobs.
got=$(CODE=false EVENT=pull_request DRAFT=false bash "$here/ci-full.sh")
if [ "$got" = full=false ]; then ok "no code check, no long jobs"; else bad "no code check, no long jobs: $got"; fi

exit "$failed"
