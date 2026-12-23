#!/usr/bin/env bash
# Tests of rollout-backup with stand-ins for systemd and the journal: what it
# refuses, what makes it take itself back, and the way back.
# Needs GNU tools (Linux) and git. No root, no systemd, no network.
set -uo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
T=$(mktemp -d)
trap 'rm -rf "${T:?}"' EXIT
fails=0
ok() { echo "ok   $*"; }
bad() { echo "FAIL $*" >&2; fails=$((fails + 1)); }
check() { local what=$1; shift; if "$@"; then ok "$what"; else bad "$what"; fi; }
not() { ! "$@"; }

export KARB_ETC=$T/etc/karb KARB_LIB=$T/lib/karb KARB_STATE=$T/var/private SBIN_DIR=$T/sbin
export SYSTEMD_DIR=$T/systemd RUN_SYSTEMD=$T/run CGROUP_ROOT=$T/cgroup DRILL_UNDO=$T/root/drill-undo.sh
export SYSTEMCTL=$T/bin/systemctl JOURNALCTL=$T/bin/journalctl DF=$T/bin/df
export REQUIRE_ROOT=0 STUB=$T MODE='' HOUR=12

mkdir -p "$T/bin"
cat >"$T/bin/systemctl" <<'EOF'
#!/usr/bin/env bash
case $1 in
daemon-reload) echo "reload script=$(head -n 1 "$SBIN_DIR/karb-ctl") unit=$(cat "$SYSTEMD_DIR/karb-backup@.service")" >>"$STUB/reloads" ;;
is-enabled) [[ $MODE != timer-off ]] || [[ $3 != karb-backup@shop2.timer ]] || exit 1 ;;
list-units) [[ $MODE != failed-unit ]] || echo "karb-backup@shop1.service loaded failed failed x" ;;
start)
	s=${2#karb-backup@}; s=${s%.service}; B=$KARB_STATE/karb-backups/$s
	[[ $MODE != unit-fails ]] || exit 1
	if [[ $MODE == slow ]]; then touch "$STUB/in-backup"; sleep 3; fi
	mkdir -p "$B"; n=karb-20260102T000000Z
	echo db >"$B/$n.db"; echo tar >"$B/$n.files.tar"
	(cd "$B" && sha256sum "$n.db" "$n.files.tar" >"$n.sha256")
	[[ $MODE != bad-sums ]] || echo changed >>"$B/$n.files.tar"
	peak=30000000 oom=0
	[[ $MODE != at-limit ]] || peak=100663296
	[[ $MODE != oom ]] || oom=1
	{ [[ $MODE == no-archive ]] || echo "== files: $B/$n.files.tar"; [[ $MODE == no-peak ]] || echo "PEAK $peak low 0 oom_kill $oom "; } >"$STUB/journal"
	echo "$s" >"$STUB/backed-up" ;;
esac
exit 0
EOF
# shellcheck disable=SC2016 # expanded by the stand-in
printf '#!/bin/sh\ncat "$STUB/journal"\n' >"$T/bin/journalctl"
# shellcheck disable=SC2016 # expanded by the stand-in
printf '#!/bin/sh\necho h; echo "x 1 1 ${FREE_KB:-9000000} 1%% /"\n' >"$T/bin/df"
chmod +x "$T/bin/"*

g() { git -C "$T/release" -c user.name=t -c user.email=t@t -c tag.gpgSign=false -c commit.gpgSign=false "$@"; }
# A release checkout: this script beside a new karb-ctl and new units.
release() { # the new karb-ctl's command line
	rm -rf "${T:?}/release"
	mkdir -p "$T/release/deploy"
	cp "$root/deploy/rollout-backup" "$T/release/deploy/"
	printf '#new\ncase x in\n%s) ;;\nesac\n' "${1:-status | upgrade | backup-files | restore}" >"$T/release/deploy/karb-ctl"
	echo new-service >"$T/release/deploy/karb-backup@.service"
	echo new-timer >"$T/release/deploy/karb-backup@.timer"
	g init -q && g add -A && g commit -qm release && g tag v1.2.3
}
# A host with two sites and the old tooling.
host() {
	rm -rf "${T:?}/etc" "${T:?}/lib" "${T:?}/var" "${T:?}/sbin" "${T:?}/systemd" "${T:?}/run" "${T:?}/root" "${T:?}/cgroup"
	rm -f "$T/reloads" "$T/backed-up" "$T/in-backup"
	mkdir -p "$KARB_ETC" "$KARB_LIB/sites" "$KARB_LIB/units" "$KARB_STATE" "$SBIN_DIR" "$SYSTEMD_DIR" "$RUN_SYSTEMD" "$T/root" "$CGROUP_ROOT"
	echo memory >"$CGROUP_ROOT/cgroup.controllers"
	printf '#old\ncase x in\nstatus | upgrade | restore) ;;\nesac\n' >"$SBIN_DIR/karb-ctl"
	local u s
	for u in karb-backup@.service karb-backup@.timer; do
		echo "old ${u##*.}" >"$SYSTEMD_DIR/$u"; echo "old staged ${u##*.}" >"$KARB_LIB/units/$u"
	done
	printf 'shop1 shop1.invalid 8081\nshop2 shop2.invalid 8082\n' >"$KARB_ETC/instances"
	for s in shop1 shop2; do
		mkdir -p "$KARB_STATE/karb/$s/storage" "$KARB_STATE/karb-backups/$s"
		ln -s /bin/true "$KARB_LIB/sites/$s"
	done
	echo x >"$KARB_STATE/karb/shop1/storage/f"
	head -c 200000 /dev/zero >"$KARB_STATE/karb/shop2/storage/f"
}
# The installed tooling and everything beside it, without what is kept.
tree() {
	(cd "$T" && find etc lib sbin systemd run \( -type f -exec sha256sum {} + \) -o -printf '%p %y %l\n' |
		grep -vE '/\.lock' | sort)
}
run() { bash "$T/release/deploy/rollout-backup" "$@" >"$T/out" 2>&1; }
left_as_found() { [[ $(tree) == "$found" ]] || { diff <(echo "$found") <(tree) >&2; return 1; }; }
says() { grep -q -- "$1" "$T/out"; }
new_installed() {
	grep -qx '#new' "$SBIN_DIR/karb-ctl" && grep -qx new-service "$SYSTEMD_DIR/karb-backup@.service" &&
		grep -qx new-service "$KARB_LIB/units/karb-backup@.service" && grep -qx new-timer "$SYSTEMD_DIR/karb-backup@.timer"
}

# --- refusals ------------------------------------------------------------------
refused() { # name, message
	found=$(tree)
	check "refuses $1: --check" not run --check
	check "refuses $1: says why" says "$2"
	check "refuses $1: --check changed nothing" left_as_found
	check "refuses $1: install" not run
	check "refuses $1: install changed nothing" left_as_found
}
release; host
g commit -qm later --allow-empty
refused "a commit past the tag" 'no release tag was found'
release; g tag -d v1.2.3 >/dev/null; g tag nightly
refused "a tag that is no release" 'no release tag was found'
release; echo '#edit' >>"$T/release/deploy/karb-ctl"
refused "changed files" 'checkout of v1.2.3 .* has changed files'
release 'status | upgrade | restore'
refused "a karb-ctl without backup-files" 'no backup-files command'
release 'status | backup-files | restore'
refused "a karb-ctl that drops a command" "lacks 'upgrade'"
release; host; export HOUR=03
refused "the hour of the nightly backup" 'nightly backup runs'
export HOUR=12
host; export FREE_KB=1000
refused "a full disk" '3 GB'
unset FREE_KB
host; rm "$CGROUP_ROOT/cgroup.controllers"
refused "cgroup v1" 'cgroup v2'
host; echo x >"$SYSTEMD_DIR/karb-backup@shop1.service"
refused "a unit for one site" 'overrides the shared unit'
host; echo x >"$DRILL_UNDO"
refused "an unfinished drill" 'drill is not finished'
host; rm "$KARB_LIB/sites/shop2"
refused "a site without a program" 'no program link'
host; export MODE=timer-off
refused "a site whose nightly backup is off" 'shop2 has no nightly backup'
export MODE=''

host; found=$(tree)
check "--check passes" run --check
check "--check: names the tag" says 'release v1.2.3'
check "--check: nothing changed" left_as_found

# --- install, and the way back ---------------------------------------------------
check "install" run
check "install: script and units are the release's" new_installed
check "install: the biggest site was backed up" [ "$(cat "$T/backed-up")" = shop2 ]
check "install: reports the peak" says 'shop2: memory peak 30000000 bytes'
check "install: the measuring file is gone" [ -z "$(find "$RUN_SYSTEMD" -type f)" ]
check "install: again" run
check "install: again says it is done" says 'already installed'
rm "$T/reloads"
check "--back" run --back
check "--back: everything as before" left_as_found
check "--back: says how to restore a set with files" says 'karb-ctl restore <site>'
check "--back: the unit was back before the script" grep -qx 'reload script=#new unit=old service' "$T/reloads"
check "--back: twice" run --back
check "--back: says there is nothing left" says 'nothing to take back'
check "install after --back" run
check "install after --back: installed" new_installed
run --back

host
export MODE=at-limit
check "at the limit: installed, not taken back" run
MODE=''
check "at the limit: says to report" says 'REPORT THIS'
check "at the limit: installed" new_installed

# --- after a finished rollout ----------------------------------------------------
next_release() { # tag: a release with another karb-ctl and unit
	echo '#newer' >>"$T/release/deploy/karb-ctl"
	echo newer-service >"$T/release/deploy/karb-backup@.service"
	g commit -qam next && g tag "$1"
}
for changed in "$SBIN_DIR/karb-ctl" "$SYSTEMD_DIR/karb-backup@.service" "$KARB_LIB/units/karb-backup@.timer"; do
	release; host; run
	echo '#later' >>"$changed"
	found=$(tree)
	check "replaced $(basename "$changed"): --back is refused" not run --back
	check "replaced $(basename "$changed"): and names it" says "^rollout-backup: $changed is no longer what that rollout installed"
	check "replaced $(basename "$changed"): nothing changed" left_as_found
done
release; host; run; found=$(tree)
next_release v1.2.4
check "next release: installs over a finished rollout" run
check "next release: installed" grep -qx '#newer' "$SBIN_DIR/karb-ctl"
check "next release: --back" run --back
check "next release: --back goes back one release" left_as_found
check "next release: the first can still be taken back" run --back
check "next release: to the old tooling" grep -qx '#old' "$SBIN_DIR/karb-ctl"
check "next release: then nothing is left" run --back
check "next release: says so" says 'nothing to take back'
release; host; run; found=$(tree)
next_release v1.2.4
export MODE=oom
check "next release fails: taken back" not run
MODE=''
check "next release fails: the first is as it was" left_as_found
check "next release fails: and can still be taken back" run --back
check "next release fails: to the old tooling" grep -qx '#old' "$SBIN_DIR/karb-ctl"
# Unfinished (no result recorded), and then replaced by something else.
release; host; run
rm "$(cat "$KARB_LIB/rollout-kept")/checked"
next_release v1.2.4
check "unfinished, files still its own: the next one is refused" not run
check "unfinished, files still its own: says --back" says 'run --back first'
echo '#by hand' >>"$SBIN_DIR/karb-ctl"
check "unfinished, then replaced: the next one is not held up" run
release

# --- the stop rule takes it back -----------------------------------------------
stops_at() { # mode, sentence
	host; found=$(tree)
	export MODE=$1
	check "$1: fails" not run
	MODE=''
	check "$1: says what" says "^STOPPED: .*$2"
	check "$1: taken back" says '^BACK:'
	check "$1: as before" left_as_found
}
stops_at unit-fails 'backup of shop2 failed'
stops_at oom 'out of memory'
stops_at no-archive 'no files archive'
stops_at no-peak 'peak .* could not be read'
stops_at bad-sums 'does not match its checksums'

# --- signals and kill -9 -------------------------------------------------------
for sig in INT TERM HUP KILL; do
	host; found=$(tree)
	MODE=slow python3 -I -c 'import os,signal,sys
signal.signal(signal.SIGINT, signal.SIG_DFL); os.setsid(); os.execvp("bash", ["bash"] + sys.argv[1:])' \
		"$T/release/deploy/rollout-backup" >"$T/out" 2>&1 &
	pid=$!
	for _ in $(seq 200); do [[ -e $T/in-backup ]] && break; sleep 0.1; done
	kill "-$sig" -- "-$pid"
	wait "$pid" 2>/dev/null
	if [[ $sig == KILL ]]; then
		check "kill -9: left installed" new_installed
		# Running again keeps nothing over the old copy, and does not call
		# an unchecked rollout done.
		check "kill -9: running again is refused" not run
		check "kill -9: and says to take it back" says 'did not finish.*run --back first'
		check "kill -9: --back" run --back
	else
		check "$sig: says it stopped" says '^STOPPED: '
		check "$sig: and that it is back" says '^BACK:'
	fi
	check "$sig: as before" left_as_found
done

# --- the next morning -----------------------------------------------------------
host
for s in shop1 shop2; do
	B=$KARB_STATE/karb-backups/$s
	echo db >"$B/karb-20260102T000000Z.db"; echo tar >"$B/karb-20260102T000000Z.files.tar"
	(cd "$B" && sha256sum karb-20260102T000000Z.db karb-20260102T000000Z.files.tar >karb-20260102T000000Z.sha256)
done
check "morning: all well" run --morning
B=$KARB_STATE/karb-backups/shop1
touch -d '2 days ago' "$B/karb-20260102T000000Z.db"
check "morning: an old backup is found" not run --morning
check "morning: and named" says 'MISSING  shop1: the newest backup is older'
touch "$B/karb-20260102T000000Z.db"; echo x >>"$B/karb-20260102T000000Z.files.tar"
check "morning: a changed archive is found" not run --morning
check "morning: and said" says 'does not match its checksums'
rm "$B/karb-20260102T000000Z.files.tar"
check "morning: a missing archive is found" not run --morning
export MODE=failed-unit
check "morning: a failed unit is shown" not run --morning
check "morning: by name" says 'karb-backup@shop1.service'
MODE=''

if ((fails)); then echo "$fails failed" >&2; exit 1; fi
echo "all passed"
