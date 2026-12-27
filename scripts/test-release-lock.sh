#!/usr/bin/env bash
# The release lock of FD-72 stays locked. Runs promote in a throwaway repository, then takes the lock out
# three ways (promote stops asking; a pack is left out; "not run" counts as passed) and demands that the
# same tests turn red each time.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
top=$(mktemp -d)
trap 'rm -rf "$top"' EXIT
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@example.invalid GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@example.invalid
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1

# suite SCRIPTS_DIR: 0 when the lock behaves
suite() {
	local from=$1 bad=0 w
	w=$(mktemp -d "$top/w.XXXXXX")
	git init -q --bare "$w/origin.git"
	git init -q -b dev "$w/repo"
	(
		cd "$w/repo"
		mkdir -p scripts packs/a packs/b
		cp "$from/promote" "$from/release-gate" "$from/release-check" scripts/
		echo '{}' >packs/a/pack.json
		echo '{}' >packs/b/pack.json
		git add . && git commit -qm one
		git tag v0.1.0
		git branch main
		git remote add origin "$w/origin.git"
		git push -q origin dev main v0.1.0

		# verdict PACKS_JSON_EDIT: a green verdict for HEAD, then one change to it
		verdict() {
			python3 - "$1" <<'PY'
import json, subprocess, sys
g = lambda *a: subprocess.run(["git", *a], capture_output=True, text=True, check=True).stdout.strip()
tree, ok = g("rev-parse", "HEAD^{tree}"), {"result": "passed", "why": ""}
v = {"tree": tree, "old_tag": "v0.1.0", "old_commit": g("rev-parse", "v0.1.0^{commit}"),
     "packs": {p: {"upgrade": dict(ok), "there_and_back": dict(ok)} for p in ("a", "b")}, "site": {"rehearsal": dict(ok)}}
exec(sys.argv[1])
import pathlib
d = pathlib.Path(".git/release-check"); d.mkdir(exist_ok=True)
(d / f"{tree}.json").write_text(json.dumps(v))
PY
		}
		n=1
		# refused WHAT: promote must say no and move nothing
		refused() {
			n=$((n + 1))
			if scripts/promote "v0.1.$n" >/dev/null 2>&1; then
				echo "  red: released although $1"
				git tag -d "v0.1.$n" >/dev/null
				exit 1
			fi
		}
		refused "there is no verdict"
		verdict 'del v["packs"]["b"]'
		refused "a pack of the tree is not in the verdict"
		verdict 'v["packs"]["b"]["upgrade"]["result"] = "not run"'
		refused "a part did not run"
		verdict 'v["packs"]["a"]["there_and_back"]["result"] = "failed"'
		refused "a part failed"
		verdict 'del v["site"]["rehearsal"]'
		refused "the rehearsal is missing"
		verdict 'v["old_tag"] = "v0.0.9"'
		refused "the verdict is against an older release"
		verdict ''
		echo x >packs/a/more && git add . && git commit -qm two && git push -q origin dev
		refused "the verdict is for the tree before the last commit"
		verdict ''
		scripts/promote v0.2.0 >/dev/null 2>&1 || {
			echo "  red: a green verdict was refused"
			exit 1
		}
		# what release-check calls a part that gave no report, or skipped what the pack has
		python3 - <<'PY' || exit 1
import runpy, sys
m = runpy.run_path("scripts/release-check")
j = m["judge"]
wrong = [j(None, False, [], set()), j(0, False, [], set()), j(0, True, ["SKIP bookings (no page)"], {"booking"}),
         j(1, True, [], set())]
if any(r == "passed" for r, _ in wrong) or j(0, True, ["SKIP orders (no shop)"], {"form"})[0] != "passed":
    print("  red: a part that did not run, or failed, counts as passed")
    sys.exit(1)
PY
	) || bad=1
	return $bad
}

echo "== the lock as it is"
suite "$here" || {
	echo "FAIL: the release lock does not hold"
	exit 1
}

# plant NAME FILE SED: the suite must turn red with this change
plant() {
	local d=$top/plant-${1// /-}
	mkdir "$d"
	cp "$here/promote" "$here/release-gate" "$here/release-check" "$d/"
	sed -i "$3" "$d/$2"
	if cmp -s "$here/$2" "$d/$2"; then
		echo "FAIL: the planted fault \"$1\" changed nothing; update this test"
		exit 1
	fi
	echo "== planted: $1"
	if suite "$d"; then
		echo "FAIL: stayed green with \"$1\""
		exit 1
	fi
}
# shellcheck disable=SC2016 # the dollar is matched as written
plant "promote no longer asks" promote '/release-gate" "\$dev_sha"/,+1d'
plant "a pack is left out" release-gate 's/for p in packs for n in PACK_PARTS/for p in packs[:1] for n in PACK_PARTS/'
plant "not run counts as passed" release-gate 's/part\["result"\] != "passed"/part["result"] == "failed"/'

grep -qE '^[[:space:]]+run: .*scripts/test-release-lock\.sh' "$here/../.github/workflows/ci.yml" || {
	echo "FAIL: CI no longer runs this test"
	exit 1
}
echo "PASS: the lock holds, and each planted fault turns it red"
