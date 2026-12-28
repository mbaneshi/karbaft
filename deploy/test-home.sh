#!/usr/bin/env bash
# The home repository: `karb-ctl home init|status` and the two units' steps,
# with real git and a bare repository in a temporary folder. `karb`, curl,
# ssh-keygen and systemctl are stubs. Run: bash deploy/test-home.sh
# shellcheck disable=SC2016 # stubs expand their own variables
set -euo pipefail
root=$(CDPATH='' cd -- "$(dirname "$0")/.." && pwd)
ctl=$root/deploy/karb-ctl
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT

mkdir -p "$T/run"
export KARB_RUN=$T/run KARB_ETC=$T/etc/karb KARB_LIB=$T/lib/karb KARB_STATE=$T/state
export SYSTEMD_DIR=$T/systemd SYSTEMCTL=$T/bin/systemctl CURL=$T/bin/curl
export SSH_KEYGEN=$T/bin/ssh-keygen SYSTEMD_RUN=$T/bin/systemd-run REQUIRE_ROOT=0 STUB=$T
mkdir -p "$T/bin" "$KARB_ETC" "$KARB_LIB/units" "$KARB_LIB/sites"
printf 'alpha alpha.example 18081\nbeta beta.example 18082\n' >"$KARB_ETC/instances"
cp "$root"/deploy/karb-home-* "$KARB_LIB/units/"

cat >"$T/bin/systemctl" <<'E'
#!/usr/bin/env bash
echo "systemctl $*" >>"$STUB/log"
[[ $1 != is-enabled || ! -f $STUB/suspended ]] || exit 1
E
cat >"$T/bin/curl" <<'E'
#!/usr/bin/env bash
echo "curl ${!#}" >>"$STUB/log"
printf '%s' "$(cat "$STUB/code" 2>/dev/null || echo 401)"
E
cat >"$T/bin/ssh-keygen" <<'E'
#!/usr/bin/env bash
f=${!#}
echo private >"$f"
echo "ssh-ed25519 PUBLIC $f" >"$f.pub"
E
cat >"$T/bin/systemd-run" <<'E'
#!/usr/bin/env bash
while (($#)); do case $1 in -p) shift 2 ;; --*) shift ;; *) break ;; esac; done
if [[ $1 == /bin/sh ]]; then # karb as the site's user
	shift 7
	echo "karb $*" >>"$STUB/log"
	[[ $* != *--help ]] || { echo "--edited" && exit 0; }
	dir=${!#}
	(cd "$dir" && find . -type f | sort) >"$STUB/applied"
	exit 0
fi
exec "$@"
E
# `home export --dir d` writes $STUB/page as the site's one page.
cat >"$T/bin/karb" <<'E'
#!/usr/bin/env bash
set -eu
[[ $1 == home && $2 == export ]] || exit 1
[[ ${3:-} != --help ]] || exit 0
echo "export" >>"$STUB/log"
dir=${!#}
mkdir -p "$dir/records/page"
printf '{"title":"%s"}\n' "$(cat "$STUB/page")" >"$dir/records/page/p1.json"
echo '[]' >"$dir/modules.json"
E
chmod +x "$T"/bin/*
ln -s "$T/bin/karb" "$KARB_LIB/sites/alpha"
ln -s "$T/bin/karb" "$KARB_LIB/sites/beta"

fail() { echo "FAIL: $*" >&2; exit 1; }
has() { grep -qF -- "$2" <<<"$1" || fail "expected '$2' in: $1"; }
hasnt() { ! grep -qF -- "$2" <<<"$1" || fail "did not expect '$2' in: $1"; }

data=$T/data/alpha home=$KARB_STATE/karb-home/alpha state=$KARB_STATE/karb-home-push/alpha
out_dir=$KARB_STATE/karb-home-out/alpha
mkdir -p "$data" "$T/creds"
event() { # <actor kind>
	python3 - "$data/karb.db" "$1" <<'E'
import sqlite3, sys
db = sqlite3.connect(sys.argv[1])
db.execute("CREATE TABLE IF NOT EXISTS event_log (seq INTEGER PRIMARY KEY, at TEXT, actor_kind TEXT)")
db.execute("INSERT INTO event_log (at, actor_kind) VALUES ('2026-01-02T03:04:05Z', ?)", (sys.argv[2],))
db.commit()
E
}
commit() { bash "$ctl" home-commit alpha "$KARB_LIB/sites/alpha" "$T/cfg" "$data" "$home" "$out_dir"; }
push() { bash "$ctl" home-push alpha "$out_dir" "$state" "$T/creds" 2>&1; }
# What a site's user could put in the push unit's way: any bundle.
bundle() { g bundle create -q "$out_dir/head.bundle" main; }
g() { git -C "$home/repo" "$@"; }
exports() { grep -c '^export$' "$T/log" || true; }

echo "one value" >"$T/page"
event human

echo "== init without a remote"
out=$(bash "$ctl" home status alpha)
has "$out" "no home repository"
out=$(bash "$ctl" home init alpha 2>&1)
has "$out" "this backs up the definition, not your data"
has "$(cat "$T/log")" "enable --now karb-home-commit@alpha.timer"
hasnt "$(cat "$T/log")" "karb-home-push@alpha.timer"
[[ -f $SYSTEMD_DIR/karb-home-push@.service ]] || fail "units not installed"

echo "== commit: once, and only when the site changed"
commit
[[ $(g rev-list --count HEAD) == 1 ]] || fail "no commit"
msg=$(g log -1 --format=%B)
has "$msg" "records/page/p1.json"
hasnt "$msg" "one value"
commit
[[ $(exports) == 1 ]] || fail "exported an unchanged site"
event visitor
commit
[[ $(exports) == 1 ]] || fail "exported after a visitor's event"
event human
commit
[[ $(exports) == 2 && $(g rev-list --count HEAD) == 1 ]] || fail "an empty commit"
echo "two value" >"$T/page"
event human
commit
[[ $(g rev-list --count HEAD) == 2 ]] || fail "the change is not committed"
has "$(bash "$ctl" home status alpha)" "no remote: commits stay on this host"

echo "== init with a remote"
git init -q --bare -b main "$T/remote.git"
if out=$(bash "$ctl" home init alpha --remote "$T/remote.git" 2>&1); then fail "took an unaskable address without the word"; fi
has "$out" "--unchecked"
for address in git@github.com:o/r.git/ ssh://git@example.test/o/r/; do
	if bash "$ctl" home init alpha --remote "$address" >/dev/null 2>&1; then fail "took $address"; fi
done
out=$(bash "$ctl" home init alpha --remote "$T/remote.git" --unchecked 2>&1)
has "$out" "ssh-ed25519 PUBLIC"
has "$(cat "$T/log")" "enable --now karb-home-push@alpha.timer"
if out=$(bash "$ctl" home init beta --remote "$T/remote.git" --unchecked 2>&1); then fail "two sites, one repository"; fi
has "$out" "one repository per site"
if bash "$ctl" home init beta --remote "https://example.test/x" >/dev/null 2>&1; then fail "took an https remote"; fi
cp "$KARB_ETC/alpha.home/"{remote,key,known_hosts} "$T/creds/"

echo "== push"
push
[[ $(git -C "$T/remote.git" rev-parse main) == "$(g rev-parse HEAD)" ]] || fail "not pushed"
has "$(bash "$ctl" home status alpha)" "on the operator's word"
push

echo "== a public repository gets nothing"
echo "git@github.com:someone/alpha.git" >"$T/creds/remote"
echo 200 >"$T/code"
if out=$(push); then fail "pushed to a public repository"; fi
has "$out" "public"
has "$(cat "$T/log")" "curl https://github.com/someone/alpha.git/info/refs"
cp "$T/creds/remote" "$KARB_ETC/alpha.home/remote"
out=$(bash "$ctl" home status alpha)
has "$out" "PUBLIC"
has "$out" "NOT SENT"
echo 000 >"$T/code"
if out=$(push); then fail "pushed without knowing whether GitHub's repository is private"; fi
has "$out" "could not check"
echo 403 >"$T/code"
printf 'git@github.com:someone/alpha.git\nunchecked\n' >"$T/creds/remote"
if out=$(push); then fail "took 403 for private"; fi
has "$out" "could not check"
rm "$T/code"
printf '%s\nunchecked\n' "$T/remote.git" >"$T/creds/remote"

echo "== a server that cannot be asked gets nothing without the operator's word"
echo "$T/remote.git" >"$T/creds/remote"
if out=$(push); then fail "sent without the word"; fi
has "$out" "could not check"
printf '%s\nunchecked\n' "$T/remote.git" >"$T/creds/remote"

echo "== another site's repository is refused"
git init -q --bare -b main "$T/other.git"
git clone -q "$T/other.git" "$T/other" 2>/dev/null
echo '{"format":1,"site":"beta"}' >"$T/other/cell.json"
git -C "$T/other" add cell.json
git -C "$T/other" -c user.name=t -c user.email=t@x.invalid commit -q -m beta
git -C "$T/other" push -q origin HEAD:main
printf '%s\nunchecked\n' "$T/other.git" >"$T/creds/remote"
if out=$(push); then fail "pushed into another site's repository"; fi
has "$out" "another site"
printf '%s\nunchecked\n' "$T/remote.git" >"$T/creds/remote"

echo "== commits this site does not have are not overwritten"
git clone -q "$T/remote.git" "$T/edit"
echo extra >>"$T/edit/README.md"
git -C "$T/edit" -c user.name=t -c user.email=t@x.invalid commit -q -am outside
git -C "$T/edit" push -q origin main
before=$(git -C "$T/remote.git" rev-parse main)
if out=$(push); then fail "overwrote the remote"; fi
has "$out" "nothing was sent"
[[ $(git -C "$T/remote.git" rev-parse main) == "$before" ]] || fail "the remote moved"

echo "== a path outside the layout is not sent"
git init -q --bare -b main "$T/fresh.git"
printf '%s\nunchecked\n' "$T/fresh.git" >"$T/creds/remote"
echo x >"$home/repo/karb.db"
g add karb.db
g -c user.name=t -c user.email=t@x.invalid commit -q -m stray
g rm -q karb.db
g -c user.name=t -c user.email=t@x.invalid commit -q -m gone
bundle
if out=$(push); then fail "sent a stray file"; fi
has "$out" "karb.db"
[[ -z $(git -C "$T/fresh.git" for-each-ref) ]] || fail "something was sent"

echo "== an unreachable remote changes nothing and is tried again"
printf '%s\nunchecked\n' "$T/missing.git" >"$T/creds/remote"
head=$(g rev-parse HEAD)
if push >/dev/null; then fail "pushed nowhere"; fi
[[ $(g rev-parse HEAD) == "$head" ]] || fail "the repository changed"
g reset -q --hard HEAD~2
bundle
printf '%s\nunchecked\n' "$T/fresh.git" >"$T/creds/remote"
push
[[ ! -f $state/problem ]] || fail "the old problem stays"

# Each case below starts from the site's good head and an empty repository.
good=$(g rev-parse HEAD)
g config user.name t && g config user.email t@x.invalid
start() {
	g reset -q --hard "$good"
	g clean -qfd
	g for-each-ref --format='delete %(refname)' refs/replace refs/heads/side refs/heads/side2 | g update-ref --stdin
	rm -rf "$T/new.git"
	git init -q --bare -b main "$T/new.git"
	printf '%s\nunchecked\n' "$T/new.git" >"$T/creds/remote"
}
refused() { # <what> <word of the refusal>
	bundle
	local said
	if said=$(push); then fail "sent $1"; fi
	has "$said" "$2"
	[[ -z $(git -C "$T/new.git" for-each-ref) ]] || fail "$1 reached the remote"
}

echo "== git does not run in the site's repository: its config moves nothing"
start
git init -q --bare "$T/elsewhere.git"
g config "url.$T/elsewhere.git.insteadOf" "$T/new.git"
g config "url.$T/elsewhere.git.pushInsteadOf" "$T/new.git"
bundle
push >/dev/null
[[ $(git -C "$T/new.git" rev-parse main) == "$good" ]] || fail "not sent to the address on file"
[[ -z $(git -C "$T/elsewhere.git" for-each-ref) ]] || fail "sent elsewhere"
g config --remove-section "url.$T/elsewhere.git"
grep -q '^ExecStart=.* /run/karb-home-in/%i ' "$root/deploy/karb-home-push@.service" || fail "the push unit reads something else"

echo "== over ssh, with the site's key and known hosts"
start
cat >"$T/bin/ssh" <<'E'
#!/usr/bin/env bash
echo "ssh $*" >>"$STUB/log"
exec sh -c "${!#}"
E
chmod +x "$T/bin/ssh"
echo "git@example.test:$T/new.git" >"$T/creds/remote"
bundle
PATH=$T/bin:$PATH push >/dev/null
[[ $(git -C "$T/new.git" rev-parse main) == "$good" ]] || fail "not sent over ssh"
has "$(cat "$T/log")" "-i $T/creds/key"
has "$(cat "$T/log")" "StrictHostKeyChecking=yes"

echo "== a merge commit is refused"
start
g checkout -q -b side
echo '{}' >"$home/repo/records/page/p2.json"
g add -A && g commit -qm side
g checkout -q main
g merge -q --no-ff -m merge side
refused "a merge" "merge commit"

echo "== a replace ref hides nothing"
start
echo x >"$home/repo/extra.db"
g add -A && g commit -qm stray
stray=$(g rev-parse HEAD)
g rm -q extra.db && g commit -qm gone
g replace "$stray" "$(g commit-tree "HEAD^{tree}" -p "$good" -m clean)"
refused "a hidden file" "extra.db"

echo "== the push unit has its own user"
grep -qx 'User=kh-%i' "$root/deploy/karb-home-push@.service" || fail "not its own user"
grep -qx 'User=karb-%i' "$root/deploy/karb-home-commit@.service" || fail "the commit unit is not the site's user"
! grep -q 'home/key' "$root/deploy/karb-home-commit@.service" || fail "the commit unit holds the key"
! grep -Eq '^(StateDirectory|ReadWritePaths)=.*karb-home/' "$root/deploy/karb-home-push@.service" || fail "the push unit can write the repository"

echo "== a changed cell.json never reaches the remote"
start
echo '{"format":1,"site":"beta"}' >"$home/repo/cell.json"
g commit -qam cell
refused "another site's cell.json" "cell.json"
start
cp "$home/repo/cell.json" "$T/cell"
echo '{"format":1,"site":"beta"}' >"$home/repo/cell.json"
g commit -qam cell
cp "$T/cell" "$home/repo/cell.json"
g commit -qam back
refused "another site's cell.json in history" "cell.json"

echo "== files are JSON and within the size limit"
start
echo 'not json' >"$home/repo/records/page/p1.json"
g commit -qam junk
refused "a file that is not JSON" "not JSON"
start
printf '"%s"\n' "$(head -c 5000000 /dev/zero | tr '\0' a)" >"$home/repo/records/page/p1.json"
g commit -qam big
refused "a large file" "size limit"
start

echo "== the push reads every file through one git process"
start
for i in $(seq 40); do echo "{\"n\":$i}" >"$home/repo/records/page/n$i.json"; done
g add -A && g commit -qm many
bundle
cat >"$T/bin/git-log" <<E
#!/usr/bin/env bash
echo "\$*" >>"$T/gitlog"
exec $(command -v git) "\$@"
E
chmod +x "$T/bin/git-log"
GIT=$T/bin/git-log push >/dev/null
[[ $(git -C "$T/new.git" rev-parse main) == "$(g rev-parse HEAD)" ]] || fail "not sent"
n=$(grep -c ' cat-file ' "$T/gitlog")
((n <= 4)) || fail "$n cat-file processes for 40 files"
start

echo "== home off stops both timers and keeps the repository"
cp "$T/creds/remote" "$KARB_ETC/alpha.home/remote"
: >"$T/log"
out=$(bash "$ctl" home off alpha 2>&1)
has "$(cat "$T/log")" "disable --now karb-home-commit@alpha.timer karb-home-push@alpha.timer"
has "$out" "deploy key"
[[ -d $home/repo/.git && -f $KARB_ETC/alpha.home/key ]] || fail "off removed something"
has "$(bash "$ctl" home status alpha)" "switched off"
if bash "$ctl" home off beta >/dev/null 2>&1; then fail "off without a home repository"; fi

echo "== init again without --remote turns the push off"
: >"$T/log"
out=$(bash "$ctl" home init alpha 2>&1)
has "$out" "push is off"
has "$(cat "$T/log")" "disable --now karb-home-push@alpha.timer"
has "$(cat "$T/log")" "enable --now karb-home-commit@alpha.timer"
hasnt "$(cat "$T/log")" "enable --now karb-home-push@alpha.timer"
[[ ! -f $KARB_ETC/alpha.home/remote ]] || fail "the address is still there"
out=$(bash "$ctl" home status alpha)
has "$out" "no remote"
hasnt "$out" "switched off"

echo "== a suspended site's status says so, and init starts no timer"
touch "$T/suspended"
has "$(bash "$ctl" home status alpha)" "suspended: timers stopped"
: >"$T/log"
out=$(bash "$ctl" home init alpha 2>&1)
has "$out" "suspended"
hasnt "$(cat "$T/log")" "enable --now"
rm "$T/suspended"

echo "== status does not follow a link a unit's user made"
echo "secret-text" >"$T/secret"
ln -sf "$T/secret" "$home/commit"
hasnt "$(bash "$ctl" home status alpha)" "secret-text"

echo "== status without a site is one line for each"
out=$(bash "$ctl" home status)
[[ $(wc -l <<<"$out") -eq 2 ]] || fail "not one line per site: $out"
has "$out" "alpha: last change"
has "$out" "beta: no home repository"
printf 'alpha alpha.example 18081\nbeta beta.example 18081\ngamma gamma.example 18083\n' >"$KARB_ETC/instances"
out=$(bash "$ctl" home status 2>/dev/null)
has "$out" "beta: status not readable"
has "$out" "gamma: no home repository"
printf 'alpha alpha.example 18081\nbeta beta.example 18082\n' >"$KARB_ETC/instances"

echo "== deploy.sh stages every home unit and the host keys"
for f in "$root"/deploy/karb-home-*; do
	grep -qF -- "\$root/deploy/${f##*/}" "$root/deploy/deploy.sh" || fail "deploy.sh does not ship ${f##*/}"
done
grep -qF 'karb-home-* /usr/local/lib/karb/units/' <(sed 's/"$stage"\///' "$root/deploy/deploy.sh") || fail "not staged"

echo "== restore: a new, empty site only, from its own repository"
rm -rf "$T/clone"
git -C "$home/repo" reset -q --hard "$good"
git clone -q "$home/repo" "$T/clone"
echo secret >"$T/clone/notes.txt"
ln -s "$T/secret" "$T/clone/records/page/link.json"
db=$KARB_STATE/karb/alpha/karb.db
mkdir -p "${db%/*}"
tables() { # <rows in document>
	python3 - "$db" "$1" <<'E'
import sqlite3, sys
db = sqlite3.connect(sys.argv[1])
for t in ("document", "settings", "storage_object"):
    db.execute("DROP TABLE IF EXISTS %s" % t)
    db.execute('CREATE TABLE %s (x, "group" TEXT, updated_by TEXT)' % t)
for _ in range(int(sys.argv[2])):
    db.execute("INSERT INTO document (x) VALUES (1)")
db.commit()
E
}
tables 1
: >"$T/log"
if out=$(bash "$ctl" home restore alpha "$T/clone" 2>&1); then fail "restored over content"; fi
has "$out" "already has content"
hasnt "$(cat "$T/log")" "--pack"
tables 0
python3 -c 'import sqlite3, sys; db = sqlite3.connect(sys.argv[1]); db.execute("INSERT INTO settings (\"group\") VALUES (?)", ("currency",)); db.commit()' "$db"
if out=$(bash "$ctl" home restore beta "$T/clone" 2>&1); then fail "another site's repository"; fi
has "$out" "is not beta's"
bash "$ctl" home restore alpha "$T/clone" >/dev/null 2>&1 || fail "restore"
has "$(cat "$T/applied")" "./records/page/p1.json"
for f in cell.json README.md notes.txt link.json .git; do hasnt "$(cat "$T/applied")" "$f"; done
[[ -z $(find "$KARB_RUN" -maxdepth 1 -name 'karb-restore.*') ]] || fail "the copy stays"

echo "== remove stops the timers"
bash "$ctl" remove alpha >/dev/null 2>&1
has "$(cat "$T/log")" "disable --now karb-home-commit@alpha.timer karb-home-push@alpha.timer"

echo "all home tests passed"
