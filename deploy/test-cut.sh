#!/usr/bin/env bash
# Cuts `karb-ctl rollback` and `karb-ctl restore` before and after every
# command that changes something, then boots as karb@ would (karb-recover@
# first, and no start over a half-done swap). Invented data in a temporary
# root; no unit, port or host is touched. Run: bash deploy/test-cut.sh
# KARB_CTL=<another karb-ctl> runs the same cuts against it.
# shellcheck disable=SC2016
set -euo pipefail
root=$(CDPATH='' cd -- "$(dirname "$0")/.." && pwd)
ctl=${KARB_CTL:-$root/deploy/karb-ctl}
top=$(mktemp -d)
trap 'rm -rf "$top"' EXIT
fails=0
bad() { echo "FAIL $*" >&2; fails=$((fails + 1)); }

# A step of the script: with CUT=N:before|after it is killed there, as by a
# power cut.
mkdir -p "$top/shim" "$top/bin"
for name in mv cp ln sync; do
	cat >"$top/shim/$name" <<EOF2
#!/usr/bin/env bash
n=\$((\$(cat "$top/step" 2>/dev/null || echo 0) + 1)); echo \$n >"$top/step"
echo "\$n $name \$*" >>"$top/steps"
[[ \${CUT:-} != \$n:before ]] || { kill -9 \$(cat "$top/pid"); exit 137; }
$(command -v $name) "\$@"; rc=\$?
[[ \${CUT:-} != \$n:after ]] || { kill -9 \$(cat "$top/pid"); exit 137; }
exit \$rc
EOF2
	chmod +x "$top/shim/$name"
done
printf '#!/bin/sh\nexit 0\n' >"$top/bin/systemctl"
printf '#!/bin/sh\nprintf 200\n' >"$top/bin/curl"
chmod +x "$top/bin/"*

export KARB_ETC=$top/w/etc KARB_LIB=$top/w/lib KARB_STATE=$top/w/state/private
# The old program, asked whether it reads the config, says yes.
printf '#!/bin/sh\necho "overall healthy"\n' >"$top/bin/systemd-run"
chmod +x "$top/bin/systemd-run"
export SYSTEMD_DIR=$top/w/systemd SYSTEMCTL=$top/bin/systemctl CURL=$top/bin/curl SYSTEMD_RUN=$top/bin/systemd-run
export REQUIRE_ROOT=0 READY_TIMEOUT=2 READY_INTERVAL=0 KARB_PYTHON=true FILES_RESERVE_KB=0
data=$KARB_STATE/karb/alpha
backups=$KARB_STATE/karb-backups/alpha
dirs="storage engine themes apps brand"

# Real SQLite. `crash` leaves the last record only in karb.db-wal, as a program
# killed before a checkpoint does. `rows` opens the database as a start does.
cat >"$top/db.py" <<'PY'
import os, shutil, sqlite3, sys, tempfile
def open_(path):
    db = sqlite3.connect(path)
    db.execute("PRAGMA journal_mode=WAL")
    db.execute("PRAGMA wal_autocheckpoint=0")
    return db
def add(db, word):
    db.execute("CREATE TABLE IF NOT EXISTS t (x)")
    db.execute("INSERT INTO t VALUES (?)", (word,))
    db.commit()
def read(path):
    db = open_(path)
    try:
        return " ".join(r[0] for r in db.execute("SELECT x FROM t ORDER BY x"))
    finally:
        db.close()
what, path = sys.argv[1], sys.argv[2]
if what == "make":
    db = open_(path); add(db, sys.argv[3]); db.close()
elif what == "crash":
    db = open_(path); add(db, "now1"); db.execute("PRAGMA wal_checkpoint(TRUNCATE)")
    add(db, "now2"); os._exit(0)
elif what == "rows":
    print(read(path))
elif what == "aside":  # a copy of what was set aside, opened as it lies
    d = tempfile.mkdtemp()
    for s in ("", "-wal"):
        if os.path.exists(path + s):
            shutil.copy(path + s, d + "/x.db" + s)
    print(read(d + "/x.db")); shutil.rmtree(d)
PY
sql() { python3 -I "$top/db.py" "$@" 2>&1 | tail -1; }

fresh() {
	local d v
	rm -rf "$top/w" "$top/steps" "$top/step"
	mkdir -p "$KARB_ETC" "$KARB_LIB/sites" "$KARB_LIB/versions" "$KARB_LIB/units" "$SYSTEMD_DIR" "$data" "$backups"
	echo 'alpha alpha.example 18081' >"$KARB_ETC/instances"
	for v in karb.service:karb@.service karb-recover@.service:karb-recover@.service \
		karb-backup@.service:karb-backup@.service karb-backup@.timer:karb-backup@.timer; do
		cp "$root/deploy/${v%:*}" "$KARB_LIB/units/${v#*:}"
		cp "$root/deploy/${v%:*}" "$SYSTEMD_DIR/${v#*:}"
	done
	for v in v1 v2; do
		printf '#!/bin/sh\n# %s\n' "$v" >"$KARB_LIB/versions/karb-$v"
		chmod +x "$KARB_LIB/versions/karb-$v"
	done
	ln -s "$KARB_LIB/versions/karb-v2" "$KARB_LIB/sites/alpha"
	python3 -I "$top/db.py" crash "$data/karb.db"
	[[ -s $data/karb.db-wal ]] || { echo "no -wal after the crash" >&2; exit 1; }
	python3 -I "$top/db.py" make "$backups/karb-20261201T000000Z.db" 'then'
	printf '%s\n' "$KARB_LIB/versions/karb-v1" "$backups/karb-20261201T000000Z.db" \
		"$KARB_LIB/versions/karb-v2" >"$KARB_LIB/sites/alpha.previous"
	mkdir -p "$top/w/files"
	for d in $dirs; do
		mkdir -p "$data/$d" "$top/w/files/$d"
		echo now >"$data/$d/mark"
		echo 'then' >"$top/w/files/$d/mark"
	done
	# shellcheck disable=SC2086 # a list of words
	(cd "$top/w/files" && tar -cf "$backups/karb-20261201T000000Z.files.tar" $dirs)
}

run() { # run <cut> <command...>
	local cut=$1
	shift
	CUT=$cut PATH=$top/shim:$PATH bash -c 'echo $$ >"$0"; exec bash "$@"' "$top/pid" "$ctl" "$@" >"$top/out" 2>&1
}

# What the next boot serves: "now", "then", "refused" or what is wrong.
boot() {
	bash "$ctl" upgrade-recover alpha --pre-start >"$top/boot" 2>&1 || true
	if grep -qx 'AssertPathExists=!/usr/local/lib/karb/sites/%i.swap' "$SYSTEMD_DIR/karb@.service" &&
		[[ -e $KARB_LIB/sites/alpha.swap ]]; then
		echo refused
		return
	fi
	[[ -f $data/karb.db ]] || { echo 'an empty database'; return; }
	case $(sql rows "$data/karb.db") in
	"now1 now2") echo now ;;
	'then') echo 'then' ;;
	*) echo "a database holding: $(sql rows "$data/karb.db")" ;;
	esac
}

files() {
	local d all='' one
	for d in $dirs; do
		one=$(cat "$data/$d/mark" 2>/dev/null || echo gone)
		[[ " $all " == *" $one "* ]] || all+="${all:+ }$one"
	done
	echo "$all"
}

cuts() { # cuts <name> <files after> <command...>
	local name=$1 after=$2 n total when db f prog aside
	shift 2
	fresh
	run none "$@" || { bad "$name: uncut run: $(tail -1 "$top/out")"; return; }
	total=$(cat "$top/step")
	for ((n = 1; n <= total; n++)); do
		for when in before after; do
			fresh
			run "$n:$when" "$@" && continue
			# Every program that opens the database is held back the same way.
			[[ ! -e $KARB_LIB/sites/alpha.swap ]] || { ! bash "$ctl" exec alpha -- status >/dev/null 2>&1 ||
				bad "$name cut $when step $n: exec runs over a half-done swap"; }
			db=$(boot) f=$(files) prog=$(basename "$(readlink "$KARB_LIB/sites/alpha")")
			local at
			at="$name cut $when step $n ($(sed -n "s/^$n //p" "$top/steps" | sed "s|$top/w/||g"))"
			case $db in
			# The boot after a cut finishes what was begun: a site still held back is down.
			refused) bad "$at: the site stays down after the boot" ;;
			now) [[ $f == now && ($name != rollback || $prog == karb-v2) ]] || bad "$at: old database, files '$f', $prog" ;;
			then)
				[[ $f == "$after" && ($name != rollback || $prog == karb-v1) ]] || bad "$at: restored database, files '$f', $prog"
				# What was set aside opens as it lies: the log beside its database.
				aside=$(compgen -G "$data/karb.db.before-*Z" | head -1)
				[[ -n $aside && $(sql aside "$aside") == "now1 now2" ]] ||
					bad "$at: what was set aside lacks records: ${aside:+$(sql aside "$aside")}"
				;;
			*) bad "$at: the site starts on $db" ;;
			esac
		done
	done
	echo "$name: $total steps, $((total * 2)) cuts"
}

# The way over the backup, by its name where the script has one.
named=()
! grep -q -- '--with-backup' "$ctl" || named=(--with-backup)
cuts rollback now rollback alpha ${named[@]+"${named[@]}"}
cuts restore 'then' restore alpha "$backups/karb-20261201T000000Z.db" --damaged

for u in karb.service karb-backup@.service karb-home-commit@.service; do
	grep -qx 'AssertPathExists=!/usr/local/lib/karb/sites/%i.swap' "$root/deploy/$u" || bad "$u starts over a half-done swap"
done

# The usual way back keeps the database: cut anywhere, every record is there,
# and running it again finishes it.
prove() {
	local o n
	o=$(sha256sum "$KARB_LIB/versions/karb-v1" | cut -c1-64) n=$(sha256sum "$KARB_LIB/versions/karb-v2" | cut -c1-64)
	mkdir -p "$KARB_LIB/proofs"
	printf 'there-and-back 1\nold %s\nnew %s\n' "$o" "$n" >"$KARB_LIB/proofs/$o-$n"
}
if ((${#named[@]})); then
	fresh
	prove
	run none rollback alpha || bad "keep: uncut run: $(tail -1 "$top/out")"
	total=$(cat "$top/step")
	for ((n = 1; n <= total; n++)); do
		for when in before after; do
			fresh
			prove
			run "$n:$when" rollback alpha && continue
			[[ $(boot) == now && $(files) == now ]] || bad "keep cut $when step $n: $(boot), files $(files)"
			[[ ! -f $KARB_LIB/sites/alpha.previous ]] || bash "$ctl" rollback alpha >"$top/out" 2>&1 ||
				bad "keep cut $when step $n: cannot be run again: $(tail -1 "$top/out")"
			[[ $(readlink "$KARB_LIB/sites/alpha") == */karb-v1 && $(boot) == now ]] ||
				bad "keep cut $when step $n: does not end on the old program with every record"
		done
	done
	echo "keep: $total steps, $((total * 2)) cuts"
else
	bad "keep: this script has no way back that keeps the database"
fi

echo "failures: $fails"
((fails == 0))
