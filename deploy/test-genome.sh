#!/usr/bin/env bash
# Exercises `karb-ctl genome-commit` in a temporary root, with a stub
# systemctl that plays the export unit and the real git. Touches no real
# unit or host. Run: bash deploy/test-genome.sh
set -euo pipefail
root=$(CDPATH='' cd -- "$(dirname "$0")/.." && pwd)
ctl=$root/deploy/karb-ctl
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT

export KARB_ETC=$T/etc/karb KARB_LIB=$T/lib/karb KARB_STATE=$T/var/lib/private
export KARB_GENOME=$T/var/lib/karb-genome SYSTEMCTL=$T/bin/systemctl REQUIRE_ROOT=0 STUB=$T
mkdir -p "$T/bin" "$KARB_ETC" "$KARB_LIB/sites" "$T/shape/pages"
printf 'alpha alpha.example 18081\n' >"$KARB_ETC/instances"
ln -s "$T/v1.bin" "$KARB_LIB/sites/alpha"

# The export unit: copies $STUB/shape to the site's scratch folder, the way
# `karb genome export --out` replaces its tree, and bumps the lock.
cat >"$T/bin/systemctl" <<'EOF'
#!/usr/bin/env bash
set -eu
echo "systemctl $*" >>"$STUB/log"
[[ $1 == start && $2 == karb-genome@alpha.service ]] || exit 1
[[ ! -f $STUB/fail ]] || exit 1
out=$KARB_STATE/karb-genome-export/alpha/tree
rm -rf "$out"
mkdir -p "$(dirname "$out")"
cp -R "$STUB/shape" "$out"
n=$(cat "$STUB/seq" 2>/dev/null || echo 0)
echo $((n + 1)) >"$STUB/seq"
printf 'event_seq = %s\n' "$((n + 1))" >"$out/cell.lock"
EOF
chmod +x "$T/bin/systemctl"

fail() { echo "FAIL: $*" >&2; exit 1; }
commits() { git -C "$KARB_GENOME/alpha" rev-list --count HEAD; }
printf 'format = 1\n' >"$T/shape/cell.toml"
printf '{}\n' >"$T/shape/pages/a.json"

"$ctl" genome-commit alpha 2>"$T/err" || fail "first run: $(cat "$T/err")"
[[ $(commits) == 1 ]] || fail "the first run makes one commit"
subject=$(git -C "$KARB_GENOME/alpha" log -1 --format=%s)
[[ $subject == "alpha: 3 files changed, event 1" ]] || fail "commit message: $subject"
[[ -z $(git -C "$KARB_GENOME/alpha" remote) ]] || fail "no remote may be configured"

# Only the lock moved: no commit, and the tree is left clean.
"$ctl" genome-commit alpha 2>"$T/err" || fail "second run: $(cat "$T/err")"
grep -q 'no commit' "$T/err" || fail "an unchanged shape must say so: $(cat "$T/err")"
[[ $(commits) == 1 ]] || fail "an unchanged shape makes no commit"
[[ -z $(git -C "$KARB_GENOME/alpha" status --porcelain) ]] || fail "the repository is left dirty"

# A changed file, a new one and a removed one make one commit.
printf '{"title": "x"}\n' >"$T/shape/pages/a.json"
"$ctl" genome-commit alpha 2>/dev/null
rm "$T/shape/pages/a.json"
printf '{}\n' >"$T/shape/pages/b.json"
"$ctl" genome-commit alpha 2>/dev/null
[[ $(commits) == 3 ]] || fail "each changed shape makes one commit, got $(commits)"
[[ ! -e $KARB_GENOME/alpha/pages/a.json && -f $KARB_GENOME/alpha/pages/b.json ]] || fail "a removed file must leave the repository"

# A link in the exported tree is refused, and nothing is committed.
ln -s /etc/passwd "$T/shape/pages/link.json"
if "$ctl" genome-commit alpha 2>"$T/err"; then fail "a link in the tree must be refused"; fi
grep -q 'not a plain file' "$T/err" || fail "the refusal must say why: $(cat "$T/err")"
[[ $(commits) == 3 && ! -e $KARB_GENOME/alpha/pages/link.json ]] || fail "a refused tree must change nothing"
rm "$T/shape/pages/link.json"

# A failed export, an unknown site and a bad site name change nothing.
touch "$T/fail"
if "$ctl" genome-commit alpha 2>/dev/null; then fail "a failed export must fail the command"; fi
rm "$T/fail"
if "$ctl" genome-commit nosuch 2>/dev/null; then fail "an unknown site must be refused"; fi
if "$ctl" genome-commit '../alpha' 2>/dev/null; then fail "a bad site name must be refused"; fi
[[ $(commits) == 3 ]] || fail "a refused run must make no commit"

# Without git the command stops before it exports.
: >"$T/log"
if GIT=$T/bin/no-such-git "$ctl" genome-commit alpha 2>"$T/err"; then fail "a host without git must be refused"; fi
grep -q 'git is not installed' "$T/err" || fail "the refusal must say git is missing"
[[ ! -s $T/log ]] || fail "nothing may be exported without git"

echo "ok: genome-commit"
