#!/usr/bin/env bash
# Tests of restore-drill with stand-ins for systemd, curl and karb-ctl: what
# it refuses, what stops it, and that the undo leaves the host as it was.
# Needs GNU tools (Linux). No root, no systemd, no network.
set -uo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
fails=0
ok() { echo "ok   $*"; }
bad() { echo "FAIL $*" >&2; fails=$((fails + 1)); }
check() { local what=$1; shift; if "$@"; then ok "$what"; else bad "$what"; fi; }
not() { ! "$@"; }

export KARB_ETC=$T/etc/karb KARB_LIB=$T/lib/karb KARB_STATE=$T/var/private VAR_LIB=$T/var
export SBIN_DIR=$T/sbin SYSTEMD_DIR=$T/systemd DRILL_UNDO=$T/root/drill-undo.sh CGROUP_ROOT=$T/cgroup
export SYSTEMCTL=$T/bin/systemctl JOURNALCTL=$T/bin/journalctl CURL=$T/bin/curl SS=$T/bin/ss DF=$T/bin/df
export REQUIRE_ROOT=0 STUB=$T TRAEFIK_DYNAMIC=$T/traefik MODE=''
# The stand-in checkout is no release: the tag is tested on its own below.
export DRILL_ANY_CHECKOUT=1

mkdir -p "$T/bin" "$T/new"
cp "$root/deploy/restore-drill" "$root/deploy/karb-backup@.service" "$T/new/"

cat >"$T/bin/systemctl" <<'EOF'
#!/usr/bin/env bash
case $1 in
show)
	if [[ $3 == FragmentPath ]]; then
		u=${!#}
		if [[ -f $SYSTEMD_DIR/$u ]]; then echo "$SYSTEMD_DIR/$u"; else echo "$SYSTEMD_DIR/karb-backup@.service"; fi
	else echo "ActiveEnterTimestampMonotonic=1"; fi ;;
start)
	s=${2#karb-backup@}; s=${s%.service}; B=$KARB_STATE/karb-backups/$s; D=$KARB_STATE/karb/$s
	[[ $MODE != unit-fails ]] || exit 1
	# The unit runs as the site's own user: it must reach the side folder.
	[[ $(stat -c %a "$KARB_LIB/drill") == 755 && $(stat -c %a "$KARB_LIB/drill/karb-ctl") == 755 ]] || exit 1
	if [[ $MODE == slow ]]; then touch "$STUB/in-backup"; sleep 3; fi
	mkdir -p "$B"; n=karb-20260101T000000Z
	cp "$D/karb.db" "$B/$n.db"
	tar -cf "$B/$n.files.tar" -C "$D" storage
	(cd "$B" && sha256sum "$n.db" "$n.files.tar" >"$n.sha256")
	peak=26000000 oom=0
	[[ $MODE != peak ]] || peak=100663296
	[[ $MODE != oom ]] || oom=1
	{ [[ $MODE == no-archive ]] || echo "== files: $B/$n.files.tar"; echo "PEAK $peak low 0 high 0 max 0 oom 0 oom_kill $oom "; } >"$STUB/journal" ;;
esac
exit 0
EOF
cat >"$T/bin/journalctl" <<'EOF'
#!/usr/bin/env bash
cat "$STUB/journal"
# A change the drill did not make.
[[ $MODE != meddle ]] || echo changed >>"$KARB_STATE/karb/shop2/storage/f"
EOF
cat >"$T/bin/curl" <<'EOF'
#!/usr/bin/env bash
url=${!#}
case $url in
*/auth/login) cat >/dev/null; printf 204 ;;
*/storage/small*) echo '{"id":"pic1"}' ;;
*/media/*) if [[ -d $KARB_STATE/karb/spare/storage/objects ]]; then printf 200; else printf 404; fi ;;
esac
EOF
printf '#!/bin/sh\necho "LISTEN 0 1 127.0.0.1:8081 0.0.0.0:*"\n' >"$T/bin/ss"
# shellcheck disable=SC2016 # expanded by the stand-in
printf '#!/bin/sh\necho h; echo "x 1 1 ${FREE_KB:-9000000} 1%% /"\n' >"$T/bin/df"
# The new karb-ctl as far as the drill uses it. MODE makes it misbehave.
cat >"$T/new/karb-ctl" <<'EOF'
#!/usr/bin/env bash
# The drill looks for this command line in the script it is given.
case x in
status | backup-files) ;;
esac
cmd=$1 s=$2 D=$KARB_STATE/karb/$2
case $cmd in
provision)
	[[ $MODE != provision-fails ]] || exit 1
	if [[ $MODE == slow-provision ]]; then touch "$STUB/in-backup"; sleep 3; fi
	mkdir -p "$D/storage/objects" "$KARB_ETC/$s.d" "$KARB_LIB/sites" "$VAR_LIB/karb"
	printf 'SQLite format 3\nspare data\n' >"$D/karb.db"
	ln -s "$3" "$KARB_LIB/sites/$s"; ln -s "../private/karb/$s" "$VAR_LIB/karb/$s"
	echo route >"$TRAEFIK_DYNAMIC/karb-$s.yml" ;;
exec)
	if [[ $4 == user ]]; then cat >/dev/null; fi
	[[ $MODE != audit-fails || $4 != audit ]] ;;
restore)
	f=$3 flag=${4:-}
	if [[ $f == */drill-damaged/* ]]; then
		[[ $MODE != accepts-damaged ]] || exit 0
		if [[ -f ${f%.db}.sha256 ]]; then echo "karb-ctl: its checksum differs" >&2; else echo "karb-ctl: integrity check failed" >&2; fi
		exit 1
	fi
	[[ $MODE != restore-fails ]] || exit 1
	if [[ -z $flag ]] && grep -q broken "$D/karb.db"; then echo "karb-ctl: run: restore $s $f --damaged" >&2; exit 1; fi
	[[ $MODE == files-stay-lost ]] || tar -xf "${f%.db}.files.tar" -C "$D"
	cp "$f" "$D/karb.db" ;;
esac
EOF
chmod +x "$T/bin/"* "$T/new/karb-ctl"

# A host: two listed sites and, unless told not to, a leftover named spare.
host() {
	rm -rf "${T:?}/etc" "${T:?}/lib" "${T:?}/var" "$T/sbin" "$T/systemd" "$T/traefik" "$T/root" "$T/cgroup" "$T/journal" "$T/in-backup"
	mkdir -p "$VAR_LIB/karb" "$KARB_STATE/karb-backups"
	mkdir -p "$KARB_ETC" "$KARB_LIB/sites" "$KARB_LIB/versions" "$KARB_STATE" "$SBIN_DIR" "$SYSTEMD_DIR" "$TRAEFIK_DYNAMIC" "$T/root" "$CGROUP_ROOT"
	echo memory >"$CGROUP_ROOT/cgroup.controllers"
	echo old-ctl >"$SBIN_DIR/karb-ctl"
	echo shared-unit >"$SYSTEMD_DIR/karb-backup@.service"
	echo program >"$KARB_LIB/versions/karb-v1"
	printf 'shop1 shop1.invalid 8081\nshop2 shop2.invalid 8082\n' >"$KARB_ETC/instances"
	local s
	for s in shop1 shop2; do
		mkdir -p "$KARB_ETC/$s.d" "$KARB_STATE/karb/$s/storage" "$KARB_STATE/karb-backups/$s"
		chmod 700 "$KARB_ETC/$s.d"
		ln -s "$KARB_LIB/versions/karb-v1" "$KARB_LIB/sites/$s"
		echo "$s file" >"$KARB_STATE/karb/$s/storage/f"
		echo "$s db" >"$KARB_STATE/karb-backups/$s/karb-20250101T000000Z.db"
		echo "$s route" >"$TRAEFIK_DYNAMIC/karb-$s.yml"
	done
	if [[ ${1:-} != no-leftover ]]; then
		mkdir -p "$KARB_STATE/karb/spare/storage" "$KARB_STATE/karb-backups/spare"
		echo old >"$KARB_STATE/karb/spare/karb.db"; echo old >"$KARB_STATE/karb/spare/storage/old"
		echo old >"$KARB_STATE/karb-backups/spare/karb-20240101T000000Z.db"
		echo 'old config' >"$KARB_ETC/spare.toml"
		find "$KARB_STATE/karb/spare" -exec touch -d '30 days ago' {} +
	fi
}
# Everything on the stand-in host.
tree() {
	(cd "$T" && find etc lib var sbin systemd traefik \( -type f -exec sha256sum {} + \) -o -printf '%p %y %l\n' |
		grep -vE 'drill-kept|/\.lock' | sort)
}
drill() { bash "$T/new/restore-drill" "$@" >"$T/out" 2>&1; }
left_as_found() { [[ $(tree) == "$found" ]] || { diff <(echo "$found") <(tree) >&2; return 1; }; }
says() { grep -q -- "$1" "$T/out"; }
kept() { compgen -G "$KARB_STATE/drill-kept-*" >/dev/null; }
no_traces() { [[ ! -e $DRILL_UNDO ]] && ! kept; }

# --- refusals: nothing is changed ---------------------------------------------
refused() { # name, message, arguments...
	local name=$1 msg=$2; shift 2
	found=$(tree)
	check "refuses $name" not drill "$@"
	check "refuses $name: says why" says "$msg"
	check "refuses $name: nothing changed" left_as_found
	check "refuses $name: no undo file, nothing kept" no_traces
}
host
refused "a listed site as the spare" 'a name no site uses' shop2 8099 shop1
refused "the live site as the spare" 'a name no site uses' shop1 8099 shop1
refused "a bad name" 'site must match' '../x' 8099 shop1
refused "a bad port" 'bad port' spare 80 shop1
refused "a listed site's port" 'belongs to a listed site' spare 8082 shop1
refused "a live site that is not listed" 'is not in' spare 8099 nobody
refused "too few arguments" 'usage' spare 8099
# shellcheck disable=SC2016
echo 'Host(`spare.example`)' >"$TRAEFIK_DYNAMIC/other.yml"
refused "a name a route mentions" 'a route names' spare 8099 shop1
host; chmod 755 "$KARB_ETC/shop2.d"
refused "a key folder that is not 0700" 'key folder' spare 8099 shop1
host; touch "$KARB_STATE/karb/spare/karb.db"
refused "a leftover written today" 'written in the last day' spare 8099 shop1
host; rm "$CGROUP_ROOT/cgroup.controllers"
refused "cgroup v1" 'cgroup v2' spare 8099 shop1
host; printf 'shop3 shop3.invalid 8083' >>"$KARB_ETC/instances"
refused "an inventory without a last newline" 'newline' spare 8099 shop1
host; export FREE_KB=1000
refused "a full disk" '3 GB' spare 8099 shop1
unset FREE_KB

host; found=$(tree)
check "--check passes" drill --check spare 8099 shop1
check "--check: says so" says 'check passed'
check "--check: nothing changed" left_as_found
check "--check: nothing kept" no_traces

# --- only from a clean release tag ----------------------------------------------
g() { git -C "$T/release" -c user.name=t -c user.email=t@t -c tag.gpgSign=false -c commit.gpgSign=false "$@"; }
mkdir -p "$T/release/deploy"
cp "$T/new/restore-drill" "$T/new/karb-ctl" "$T/new/karb-backup@.service" "$T/release/deploy/"
tagged() { env -u DRILL_ANY_CHECKOUT bash "$T/release/deploy/restore-drill" "$@" --check spare 8099 shop1 >"$T/out" 2>&1; }
host; found=$(tree)
check "tag: refused outside a checkout" not tagged
check "tag: says none was found" says 'no release tag was found'
g init -q; g add -A; g commit -qm one
check "tag: refused without a tag" not tagged
g tag nightly
check "tag: a tag that is no release does not count" not tagged
check "tag: says none was found" says 'no release tag was found'
g tag v1.2.3
check "tag: a clean release tag passes" tagged
check "tag: and is named" says '^release v1.2.3$'
echo '# edit' >>"$T/release/deploy/karb-ctl"
check "tag: changed files are refused" not tagged
check "tag: names the tag it found" says 'checkout of v1.2.3 .* has changed files'
check "tag: one sentence" [ "$(wc -l <"$T/out")" = 1 ]
g checkout -q -- deploy/karb-ctl; echo x >"$T/release/deploy/extra"
check "tag: a file added beside the script is refused" not tagged
rm "$T/release/deploy/extra"; g commit -qm two --allow-empty
check "tag: a commit past the tag is refused" not tagged
# shellcheck disable=SC2016 # expanded by the inner bash
check "tag: the drill too, not only --check" not env -u DRILL_ANY_CHECKOUT bash -c 'bash "$0" spare 8099 shop1 >"$1" 2>&1' "$T/release/deploy/restore-drill" "$T/out"
check "tag: nothing changed" left_as_found

# --- a drill that passes ------------------------------------------------------
for leftover in yes no-leftover; do
	host "$leftover"; found=$(tree)
	check "pass ($leftover): the drill" drill spare 8099 shop1
	check "pass ($leftover): UNCHANGED" grep -qx UNCHANGED "$T/out"
	check "pass ($leftover): the host is as found" left_as_found
	check "pass ($leftover): the undo file is gone" [ ! -e "$DRILL_UNDO" ]
	check "pass ($leftover): every step says yes" [ "$(grep -cE ' yes +[0-9]+s$' "$T/out")" = 6 ]
	check "pass ($leftover): the peak is reported" says 'memory peak 26000000 bytes'
	check "pass ($leftover): no password or cookie in the output or log" not grep -qiE 'password|cookie|[0-9a-f]{36}' "$T/out" "$KARB_STATE"/drill-kept-*/drill.log
	check "pass ($leftover): the shared unit is as it was" grep -qx shared-unit "$SYSTEMD_DIR/karb-backup@.service"
done

# --- something differs: stop, undo, one sentence ------------------------------
fails_at() { # mode, sentence
	host; found=$(tree)
	export MODE=$1
	check "$1: the drill fails" not drill spare 8099 shop1
	MODE=''
	check "$1: says what differed" says "^STOPPED: .*$2"
	check "$1: one sentence" [ "$(grep -c '^STOPPED:' "$T/out")" = 1 ]
	check "$1: UNCHANGED" grep -qx UNCHANGED "$T/out"
	check "$1: the host is as found" left_as_found
	check "$1: the undo file is gone" [ ! -e "$DRILL_UNDO" ]
}
fails_at provision-fails 'did not start'
fails_at unit-fails 'backup unit failed'
fails_at peak 'memory limit'
fails_at oom 'out of memory'
fails_at no-archive 'no files archive'
fails_at restore-fails 'restore failed'
fails_at files-stay-lost 'after the restore'
fails_at audit-fails 'audit chain'
fails_at accepts-damaged 'accepted a database cut in half'

# A change the drill did not make is named, and the undo stays.
host
export MODE=meddle
check "meddle: the drill fails" not drill spare 8099 shop1
MODE=''
check "meddle: not reported as unchanged" not grep -qx UNCHANGED "$T/out"
check "meddle: names the file" says 'shop2/storage/f'
check "meddle: the undo file stays" [ -f "$DRILL_UNDO" ]

# --- signals: the undo still runs ---------------------------------------------
# Its own process group, signalled whole, as a terminal does.
start_slow() {
	MODE=slow setsid bash "$T/new/restore-drill" spare 8099 shop1 >"$T/out" 2>&1 &
	pid=$!
	for _ in $(seq 200); do [[ -e $T/in-backup ]] && break; sleep 0.1; done
}
# A background job ignores INT and cannot trap it: python restores it first.
# In the backup, and in a command whose output goes to the log.
for run in INT:slow TERM:slow HUP:slow INT:slow-provision TERM:slow-provision HUP:slow-provision; do
	sig=${run%:*} mode=${run#*:}
	host; found=$(tree)
	MODE=$mode python3 -I -c 'import os,signal,sys
signal.signal(signal.SIGINT, signal.SIG_DFL); os.setsid(); os.execvp("bash", ["bash"] + sys.argv[1:])' \
		"$T/new/restore-drill" spare 8099 shop1 >"$T/out" 2>&1 &
	pid=$!
	for _ in $(seq 200); do [[ -e $T/in-backup ]] && break; sleep 0.1; done
	kill "-$sig" -- "-$pid"
	wait "$pid"
	check "$sig ($mode): the report ends UNCHANGED" grep -qx UNCHANGED "$T/out"
	check "$sig ($mode): and says what happened" says '^STOPPED: '
	check "$sig ($mode): the host is as found" left_as_found
	check "$sig ($mode): the undo file is gone" [ ! -e "$DRILL_UNDO" ]
done

host; found=$(tree)
start_slow
kill -9 -- "-$pid"; wait "$pid" 2>/dev/null
check "kill -9: the spare is still there" grep -q '^spare ' "$KARB_ETC/instances"
check "kill -9: the next run refuses" not drill spare 8099 shop1
check "kill -9: and says to run the undo" says "run  bash $DRILL_UNDO"
undo() { bash "$DRILL_UNDO" >"$T/out" 2>&1; }
check "kill -9: the undo" undo
check "kill -9: UNCHANGED" grep -qx UNCHANGED "$T/out"
check "kill -9: the host is as found" left_as_found
check "kill -9: the undo twice" undo
check "kill -9: still as found" left_as_found
rm "$DRILL_UNDO"
check "kill -9: then the drill runs again" drill spare 8099 shop1

if ((fails)); then echo "$fails failed" >&2; exit 1; fi
echo "all passed"
