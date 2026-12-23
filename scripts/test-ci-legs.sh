#!/usr/bin/env bash
# Tests of scripts/ci-legs.sh with a stand-in for `gh` and a repository of its own.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
mkdir -p "$dir/bin" "$dir/repo/web/dashboard/e2e-site/__screenshots__/a" "$dir/repo/web/dashboard/e2e/fixtures"

# Answers from $dir/marks: "<name> <expired> <head repository> <repository>" per line.
cat >"$dir/bin/gh" <<'EOF'
#!/usr/bin/env bash
[ -e "$MARKS.down" ] && exit 1
name=${2#*name=}; name=${name%%&*}
awk -v n="$name" 'BEGIN { printf "{\"artifacts\":[" }
	$1 == n { printf "%s{\"expired\":%s,\"workflow_run\":{\"head_repository_id\":%s,\"repository_id\":%s}}", s, $2, $3, $4; s = "," }
	END { print "]}" }' "$MARKS" | jq "$4"
EOF
chmod +x "$dir/bin/gh"
export PATH="$dir/bin:$PATH" MARKS="$dir/marks" REPO=o/r
: >"$MARKS"

cd "$dir/repo"
git init -q
git config user.email t@example.invalid
git config user.name t
git config core.hooksPath /dev/null
echo 1 >code.rs
echo 1 >web/dashboard/e2e-site/__screenshots__/a/p.png
echo 1 >web/dashboard/e2e/fixtures/answer.json
save() { git add -A && git commit -qm x; }
save

failed=0
legs() { CODE=$1 FULL=$2 ATTEMPT=${3:-1} GITHUB_OUTPUT=/dev/null bash "$here/ci-legs.sh"; }
sets() { legs "$@" | sed -n 's/^sets=//p'; }
tree() { legs true true | sed -n 's/^tree=//p'; }
is() {
	if [ "$2" = "$3" ]; then echo "ok   $1"; else
		echo "FAIL $1: $2, not $3"
		failed=1
	fi
}
all='["lint","test","without-leads","release","cad"]'

is "nothing passed before: every leg" "$(sets true true)" "$all"
is "a draft: lint only" "$(sets true false)" '["lint"]'
is "docs only: none" "$(sets false false)" '[]'

first=$(tree)
for l in lint test without-leads release cad; do echo "passed-$l-$first false 1 1"; done >"$MARKS"
is "all passed on these files: none" "$(sets true true)" '[]'
is "a second attempt runs everything" "$(sets true true 2)" "$all"
sed -i.bak '/passed-test-/d' "$MARKS"
is "one leg has no mark: that one" "$(sets true true)" '["test"]'
echo "passed-test-$first false 2 1" >>"$MARKS"
is "a mark from a fork does not count" "$(sets true true)" '["test"]'
echo "passed-test-$first true 1 1" >>"$MARKS"
is "an old mark does not count" "$(sets true true)" '["test"]'
echo "passed-test-$first false null null" >>"$MARKS"
is "a mark of no known run does not count" "$(sets true true)" '["test"]'
echo "passed-test-$first false 1 1" >>"$MARKS"
is "a good mark beside bad ones counts" "$(sets true true)" '[]'
touch "$MARKS.down"
is "no answer from GitHub: every leg" "$(sets true true)" "$all"
rm "$MARKS.down"

echo 2 >web/dashboard/e2e-site/__screenshots__/a/p.png && save
is "another picture: the same files" "$(tree)" "$first"
echo 2 >web/dashboard/e2e/fixtures/answer.json && save
is "another fixture: other files" "$([ "$(tree)" = "$first" ] && echo same || echo other)" other
is "and every leg runs" "$(sets true true)" "$all"
git revert --no-edit HEAD >/dev/null
is "taken back: the same files again" "$(tree)" "$first"
chmod +x code.rs && save
is "another mode: other files" "$([ "$(tree)" = "$first" ] && echo same || echo other)" other

exit $failed
