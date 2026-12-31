#!/usr/bin/env bash
# Tests of scripts/ci-gate.sh.
set -euo pipefail
here=$(CDPATH="" cd "$(dirname "$0")" && pwd)

failed=0
is() { # name, wanted, EVENT, MAC_GATE, changed files
	got=$(printf '%s\n' "$5" | EVENT=$3 MAC_GATE=$4 bash "$here/ci-gate.sh")
	if [ "$got" = "gate=$2" ]; then echo "ok   $1"; else
		echo "FAIL $1: $got, not gate=$2"
		failed=1
	fi
}

is "switched on, a pull request: the Mac run is the check" true pull_request true crates/core/src/lib.rs
is "not switched on: as before" false pull_request '' crates/core/src/lib.rs
is "any other word: as before" false pull_request yes crates/core/src/lib.rs
is "a push to dev: never" false push true crates/core/src/lib.rs
is "a change to how risen numbers are explained: as before" false pull_request true scripts/boundary-rises
is "a change to a workflow: as before" false pull_request true .github/workflows/ci.yml
is "a change to a CI script, among others: as before" false pull_request true $'README.md\nscripts/ci-test'
is "no list of files: as before" false pull_request true ''
is "a change to the check script: as before" false pull_request true scripts/mac-check
is "a change to what holds dev means: as before" false pull_request true scripts/check-holds.sh
is "a lowered test count: as before" false pull_request true scripts/check-counts
is "documents only: no verdict asked" docs pull_request true $'README.md\ndocs/a.md'
is "the system map is read by a test" true pull_request true docs/architecture/SYSTEM_MAP.md

# Under load the list can come after the answer is known: that kills no caller (exit 141).
late=$({ sleep 0.2; echo crates/core/src/lib.rs; } | EVENT=push MAC_GATE=true bash "$here/ci-gate.sh") && rc=0 || rc=$?
if [ "$rc $late" = "0 gate=false" ]; then echo "ok   a list that comes late"; else
	echo "FAIL a list that comes late: exit $rc, $late"
	failed=1
fi
exit "$failed"
