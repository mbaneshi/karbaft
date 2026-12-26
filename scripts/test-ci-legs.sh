#!/usr/bin/env bash
# Tests of scripts/ci-legs.sh with a stand-in for `gh` and a repository of its own.
set -euo pipefail
here=$(CDPATH="" cd "$(dirname "$0")" && pwd)
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
mkdir -p "$dir/bin" "$dir/repo/web/dashboard/e2e-site/__screenshots__/a" "$dir/repo/web/dashboard/e2e/fixtures"

# Answers from $dir/marks, "<key> <ref>" per line; pull request 7 comes from a fork.
cat >"$dir/bin/gh" <<'EOF'
#!/usr/bin/env bash
[ -e "$MARKS.down" ] && exit 1
case "$2" in
*/pulls/7) echo '{"head":{"repo":{"id":2}},"base":{"repo":{"id":1}}}' ;;
*/pulls/8) echo '{"head":{"repo":null},"base":{"repo":{"id":1}}}' ;;
*/pulls/*) echo '{"head":{"repo":{"id":1}},"base":{"repo":{"id":1}}}' ;;
*/actions/caches*)
	key=${2#*key=}
	awk -v k="${key%%&*}" 'BEGIN { printf "{\"actions_caches\":[" }
		index($1, k) == 1 { printf "%s{\"key\":\"%s\",\"ref\":\"%s\"}", s, $1, $2; s = "," }
		END { print "]}" }' "$MARKS"
	;;
esac | jq -r "$4"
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
is "the light set: lint and test" "$(SCOPE=light sets true true)" '["lint","test"]'
is "docs only: none" "$(sets false false)" '[]'

first=$(tree)
for l in lint test without-leads release cad; do echo "passed-$l-$first refs/pull/5/merge"; done >"$MARKS"
is "all passed on these files: none" "$(sets true true)" '[]'
is "a second attempt runs everything" "$(sets true true 2)" "$all"
sed -i.bak '/passed-test-/d' "$MARKS"
is "one leg has no mark: that one" "$(sets true true)" '["test"]'
echo "passed-test-$first refs/pull/7/merge" >>"$MARKS"
is "a mark from a fork does not count" "$(sets true true)" '["test"]'
echo "passed-test-$first refs/pull/8/merge" >>"$MARKS"
is "a mark from a deleted fork does not count" "$(sets true true)" '["test"]'
echo "passed-test-${first}0 refs/heads/dev" >>"$MARKS"
is "a longer key is another mark" "$(sets true true)" '["test"]'
echo "passed-test-$first refs/tags/v1" >>"$MARKS"
is "a mark of another kind of ref does not count" "$(sets true true)" '["test"]'
echo "passed-test-$first refs/heads/dev" >>"$MARKS"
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

# The documents left out of the key.
before=$(tree)
mkdir -p docs/superpowers docs/releases .claude
echo 2 >PRINCIPLES.md
echo 2 >docs/superpowers/plan.md
echo 2 >.claude/CLAUDE.md
save
is "documents no rust reads: the same files" "$(tree)" "$before"
echo 2 >docs/releases/v1.md
save
is "a release note, built into the server: other files" "$([ "$(tree)" = "$before" ] && echo same || echo other)" other

# Lines of code (not comments) under crates/ that mention a left-out path.
mentions() {
	git -C "$1" grep -n -E '(KERNEL|PARKING|PRINCIPLES|SECURITY|VISION)\.md|\.claude|docs/(adr|api|business|guides|legal|operations|research|roadmap|runbooks|superpowers)|"docs"' \
		-- 'crates/*.rs' 'crates/*Cargo.toml' |
		grep -v -E '^[^:]*:[0-9]+:[[:space:]]*(//|#)' |
		grep -v -F 'is kernel (KERNEL.md)' || true
}
mkdir -p crates/x/tests
echo '// see docs/superpowers/specs/a.md' >crates/x/tests/t.rs
save
is "a comment is not a read" "$(mentions .)" ""
echo 'include_str!("../../../PRINCIPLES.md");' >>crates/x/tests/t.rs
save
is "a read of a left-out file is found" "$(mentions . | wc -l | tr -d ' ')" 1
is "no code mentions a left-out file" "$(mentions "$here/..")" ""

# web, deploy and the two browser suites: a key over every file, and the run.
: >"$MARKS"
out() { legs true true ${2+"$2"} | sed -n "s/^$1=//p"; }
proven() { out proven ${1+"$1"}; }
whole=$(out whole)
four='["web","deploy","dashboard-e2e","site-e2e"]'
mark() { echo "passed-$1-$whole-$2 ${3:-refs/pull/5/merge}" >>"$MARKS"; }
is "no job passed before" "$(proven)" '[]'
mark web 11
mark deploy 11
is "after a light run: only what it ran" "$(proven)" '["web","deploy"]'
mark dashboard-e2e 12
mark site-e2e 12 refs/heads/dev
is "the same files, every job passed: none runs again" "$(proven)" "$four"
is "and each names its run" "$(out proof)" "web:11 deploy:11 dashboard-e2e:12 site-e2e:12"
is "a second attempt runs the jobs too" "$(proven 2)" '[]'
touch "$MARKS.down"
is "no answer from GitHub: the jobs run" "$(proven)" '[]'
rm "$MARKS.down"
: >"$MARKS"
mark web 13 refs/pull/7/merge
is "a job mark from a fork does not count" "$(proven)" '[]'
echo "passed-web-$whole refs/heads/dev" >"$MARKS"
is "a mark without a run does not count" "$(proven)" '[]'
echo "passed-web-$whole-abc refs/heads/dev" >"$MARKS"
is "a mark whose end is not a number does not count" "$(proven)" '[]'
echo "passed-test-$whole-14 refs/heads/dev" >"$MARKS"
is "a rust leg's mark proves no job" "$(proven)" '[]'
: >"$MARKS"
for j in web deploy dashboard-e2e site-e2e; do mark "$j" 15; done
is "marked again" "$(proven)" "$four"
echo 3 >web/dashboard/e2e-site/__screenshots__/a/p.png && save
is "one picture changed: the jobs run, both browser suites with them" "$(proven)" '[]'

# The workflow asks about each job and leaves its mark under the same name.
yml=$here/../.github/workflows/ci.yml
for j in web deploy dashboard-e2e site-e2e; do
	is "ci.yml skips $j only when proven" "$(grep -c -F "!contains(fromJSON(needs.changes.outputs.proven), '$j')" "$yml")" 1
	is "ci.yml marks $j" "$(grep -c -F "key: passed-$j-\${{ needs.changes.outputs.whole }}-" "$yml")" 1
done

exit $failed
