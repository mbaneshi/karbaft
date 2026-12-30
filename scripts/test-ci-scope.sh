#!/usr/bin/env bash
# Tests of scripts/ci-scope.sh with example file lists.
set -euo pipefail
here=$(CDPATH="" cd "$(dirname "$0")" && pwd)
failed=0
# is <what> <full|light> <event> <head ref> <file>...
is() {
	local what=$1 want=$2 event=$3 ref=$4 got
	shift 4
	got=$(printf '%s\n' "$@" | EVENT=$event HEAD_REF=$ref bash "$here/ci-scope.sh" | sed -n 's/^set=//p')
	if [ "$got" = "$want" ]; then echo "ok   $what"; else
		echo "FAIL $what: $got, not $want"
		failed=1
	fi
}
is "a single pull request" light pull_request fix/x crates/server/src/app.rs web/dashboard/src/a.ts
is "a batch carrier" full pull_request batch/v9 crates/server/src/app.rs
is "a release branch" full pull_request release/v9-notes docs/releases/v9.md
is "a pull request that changes the workflow" full pull_request fix/x crates/a.rs .github/workflows/ci.yml
is "a pull request that changes a CI script" full pull_request fix/x scripts/ci-test
is "a pull request that changes a CI test" full pull_request fix/x scripts/test-ci-legs.sh
is "a dashboard browser test" full pull_request fix/x web/dashboard/e2e/login.spec.ts
is "a dashboard browser picture" full pull_request fix/x web/dashboard/e2e/__screenshots__/a/b.png
is "a site browser test" full pull_request fix/x web/dashboard/e2e-site/pages.spec.ts
is "a site browser picture" full pull_request fix/x web/dashboard/e2e-site/__screenshots__/a.png
is "the dashboard browser config" full pull_request fix/x web/dashboard/playwright.config.ts
is "the site browser config" full pull_request fix/x web/dashboard/playwright.site.config.ts
is "the dashboard browser docker script" full pull_request fix/x web/dashboard/scripts/e2e-docker.sh
is "the site browser docker script" full pull_request fix/x web/dashboard/scripts/e2e-site-docker.sh
is "a push to dev" full push "" crates/a.rs
is "a run started by hand" full workflow_dispatch "" crates/a.rs
HEAVY=true is "a single pull request with CI_HEAVY on" full pull_request fix/x crates/a.rs
is "an unknown event" full merge_group fix/x crates/a.rs
is "no event" full "" fix/x crates/a.rs
is "no branch name" full pull_request "" crates/a.rs
is "no changed files" full pull_request fix/x ""
# A list longer than a pipe holds, decided before it is read: the writer ends well.
if seq 100000 | EVENT=push bash "$here/ci-scope.sh" >/dev/null; then echo "ok   a long list"; else
	echo "FAIL a long list"
	failed=1
fi

says() {
	local out
	out=$(HEAVY=${HEAVY-true} CODE=$2 FULL=$3 SCOPE=$4 WHY=why SETS='["test"]' bash "$here/ci-scope.sh" summary)
	if [[ $out == *"$5"* ]]; then echo "ok   $1"; else
		echo "FAIL $1: no '$5' in the summary"
		failed=1
	fi
}
says "a light run says it is not full" true true light "not a full green"
says "a light run names what it left out" true true light "rust (cad), dashboard-e2e, site-e2e"
says "a full run says so" true true full "Full set."
says "a draft says so" true false light "Draft"
says "documents only says so" false false full "only documents"
PROOF="web:11 site-e2e:12" says "a proven job names its run" true true full "site-e2e passed on exactly these files in run 12"
HEAVY=false says "a run nobody started by hand says it is light" true true full "this green is not a test of the code"
HEAVY='' says "not knowing means light" true true full "Light checks only"
exit "$failed"
