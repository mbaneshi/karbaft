#!/usr/bin/env bash
# Tests of scripts/ci-full.sh with a stand-in for `gh`.
set -euo pipefail
here=$(CDPATH="" cd "$(dirname "$0")" && pwd)
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT

# Answers with $NOW for pull request 5 of o/r; NOW=down is a request that fails.
cat >"$dir/gh" <<'STUB'
#!/usr/bin/env bash
[ "$2" = repos/o/r/pulls/5 ] || exit 1
if [ "$NOW" = down ]; then echo '{"message":"Server Error"}'; exit 1; fi
echo "$NOW"
STUB
chmod +x "$dir/gh"
export PATH="$dir:$PATH" REPO=o/r PR=5

failed=0
is() { # name, wanted, CODE, EVENT, DRAFT of the payload, draft now
	got=$(CODE=$3 EVENT=$4 DRAFT=$5 NOW=$6 bash "$here/ci-full.sh")
	if [ "$got" = "full=$2" ]; then echo "ok   $1"; else
		echo "FAIL $1: $got, not full=$2"
		failed=1
	fi
}

is "the payload says draft, the pull request is ready now: the full set" true true pull_request true false
is "a real draft: lint and web only" false true pull_request true true
is "the answer cannot be read: the full set" true true pull_request true down
is "an empty answer: the full set" true true pull_request true ''
is "an answer with no draft field: the full set" true true pull_request true null
is "ready in the payload: the full set, whatever it is now" true true pull_request false true
is "a push to dev: the full set" true true push '' down
is "documents only: no long jobs" false false pull_request false false

exit "$failed"
