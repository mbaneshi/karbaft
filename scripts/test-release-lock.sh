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
		cp "$from/promote" "$from/release-gate" "$from/release-check" "$from/release-steps.txt" scripts/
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
     "packs": {p: {"upgrade": dict(ok), "there_and_back": dict(ok)} for p in ("a", "b")}, "site": {"rehearsal": dict(ok), "assistant": dict(ok)}}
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
		verdict 'del v["site"]["assistant"]'
		refused "the assistant tests are missing"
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
		# how release-check reads what the parts print
		python3 -B - <<'PY' || exit 1
import runpy, sys
m = runpy.run_path("scripts/release-check")
rehearse, pack, kinds = m["read_rehearsal"], m["read_pack"], {"booking", "form"}

def red(what):
    print(f"  red: {what}")
    sys.exit(1)

good = [f"STEP {n} PASS  x" for n, times in m["REHEARSAL_STEPS"].items() for _ in range(times)] + [
    "STEP 3 yes                  appointment: taken", "STEP 3 can't be tested here order: the site has no shop",
    "STEP 3 yes                  enquiry: sent", "STEP 7 LOST  nothing", "== 41 passed, 0 failed, 1 skipped; folder kept at /x"]
if rehearse(0, good, kinds)[0] != "passed":
    red(f"a whole rehearsal is refused: {rehearse(0, good, kinds)}")
silent = [x for i, x in enumerate(good) if i != good.index("STEP 8 PASS  x")]
for what, lines in {"STEP 8 FAIL": good + ["STEP 8 FAIL  the owner's page change is there"],
                    "STEP 7 LOST": [x.replace("LOST  nothing", "LOST  booking: 1 made after the update") for x in good],
                    "a silent step": silent,
                    "a line it does not know": good + ["STEP 9 BROKEN  x"],
                    "new words for a failure": good + ["the restore did not work"],
                    "no word on what was lost": [x for x in good if "LOST" not in x],
                    "the visitor's enquiry refused": good + ["STEP 3 no                   enquiry: not seen"],
                    "a failed step of the deeper tests": good + ["FAIL the pages answer 200 again"]}.items():
    if rehearse(0, lines, kinds)[0] == "passed":
        red(f"the rehearsal passed with {what}")

told = [f"test {n} ... ok" for n in m["ASSISTANT_TESTS"]]
if m["read_assistant"](0, told)[0] != "passed":
    red("whole assistant tests are refused")
for what, code, lines in (("a test not run", 0, told[:1]), ("a test ignored", 0, told[:1] + [told[1].replace("ok", "ignored")]),
                          ("a failed test", 0, told + ["test x ... FAILED"]), ("a bad exit", 101, told)):
    if m["read_assistant"](code, lines)[0] == "passed":
        red(f"the assistant part passed with {what}")

req = m["steps_file"]("scripts/release-steps.txt")
for part in ("upgrade", "there_and_back"):
    names = req[part]["*"] + req[part].get("booking", [])
    whole = [f"PASS {n}" for n in names] + ["== 99 passed, 0 failed, 0 skipped"]
    if pack(0, whole, req[part], {"booking"})[0] != "passed":
        red(f"a whole {part} log is refused: {pack(0, whole, req[part], {'booking'})}")
    for what, lines in {"a silent step": whole[1:], "a skip nobody knows": whole + ["SKIP the rollback  [no backup was made]"],
                        "a skip of what the pack has": whole + ["SKIP bookings  [no page]"],
                        "a FAIL line and exit 0": whole + ["FAIL something new"], "a loss": whole + ["INFO LOST: a booking"],
                        "a line it does not know": whole + ["BROKEN x"], "no closing count": whole[:-1]}.items():
        if pack(0, lines, req[part], {"booking"})[0] == "passed":
            red(f"{part} passed with {what}")
    if pack(None, whole, req[part], {"booking"})[0] == "passed" or pack(1, whole, req[part], {"booking"})[0] == "passed":
        red(f"{part} passed although it did not end well")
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
	cp "$here/promote" "$here/release-gate" "$here/release-check" "$here/release-steps.txt" "$d/"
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
plant "a silent rehearsal step is accepted" release-check 's/if passed.get(n, 0) != times:/if False:/'
plant "a STEP FAIL is not read" release-check 's/(FAIL|LOST)  ", line)/(LOST)  ", line)/; s/unsure.append("a step line the lock does not know: " + line\[:120\])/pass/'
plant "the assistant tests are not asked for" release-gate 's/^SITE_PARTS = .*/SITE_PARTS = ("rehearsal",)/'
plant "a silent assistant test is accepted" release-check 's/ if f"test {n} ... ok" not in lines\]/ if False]/'
plant "a silent pack step is accepted" release-check 's/^    if missing:$/    if False:/'

grep -qE '^[[:space:]]+run: .*scripts/test-release-lock\.sh' "$here/../.github/workflows/ci.yml" || {
	echo "FAIL: CI no longer runs this test"
	exit 1
}
echo "PASS: the lock holds, and each planted fault turns it red"
