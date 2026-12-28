#!/usr/bin/env bash
# Exercises every karb-ctl command in a temporary root, with stub
# systemctl, systemd-run and curl and stub `karb` binaries. Touches no
# real unit, port or host. Run: bash deploy/test-ctl.sh
# shellcheck disable=SC2016 # greps match literal Traefik text (backticks, ${1})
set -euo pipefail
root=$(CDPATH='' cd -- "$(dirname "$0")/.." && pwd)
ctl=$root/deploy/karb-ctl
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT

export KARB_ETC=$T/etc/karb KARB_LIB=$T/lib/karb KARB_STATE=$T/var/lib/private
export SYSTEMD_DIR=$T/etc/systemd/system SYSTEMCTL=$T/bin/systemctl SYSTEMD_RUN=$T/bin/systemd-run
export CURL=$T/bin/curl READY_TIMEOUT=3 READY_INTERVAL=0 REQUIRE_ROOT=0 STUB=$T
export HUB_LEGACY_BIN=$T/legacy/karb-hub HUB_SETTLE=0
# The backup unit's second step; no free space is kept back in the tests.
export CTL=$ctl FILES_RESERVE_KB=0
# The stand-in databases are text behind the SQLite header: the check of a
# restore passes them and reads only real ones (their header ends in a NUL).
export KARB_PYTHON=$T/dbcheck
cat >"$T/dbcheck" <<'EOF'
#!/usr/bin/env bash
db=${!#}
if [[ $(head -c 16 "$db" | od -An -tx1 | tr -d ' \n') != *00 ]]; then
	# Asked what was written since a backup, it finds nothing in a text one,
	# unless a test says it cannot be read.
	[[ $* != *'MAY = '* || -e $STUB/unreadable ]] || echo same
	exit 0
fi
exec python3 "$@"
EOF
chmod +x "$T/dbcheck"
mkdir -p "$T/bin" "$T/ready" "$KARB_ETC" "$T/traefik" "$KARB_LIB/units"
cp "$root/deploy/karb.service" "$KARB_LIB/units/karb@.service"
cp "$root/deploy/karb-backup@.service" "$root/deploy/karb-backup@.timer" "$root/deploy/karb-recover@.service" "$KARB_LIB/units/"

printf '# site host port\nalpha alpha.example 18081\nbeta beta.example 18082\n' >"$KARB_ETC/instances"
printf 'TRAEFIK_DYNAMIC=%s\nPAUSED_URL=http://127.0.0.1:18999\n' "$T/traefik" >"$KARB_ETC/ctl.env"

# A stub `karb` per build: mkbin <name> [reported version] [broken|badaudit|crash]
# (`nomaint` added for a program without maintenance mode).
# `serve` "migrates" by appending a line to the database, then reports ready
# unless the build is broken; `audit verify` fails for a badaudit build.
mkbin() {
	printf '#!/usr/bin/env bash\nset -eu\nname=%s version=%s mode=%s\n' "$1" "${2:-$1}" "${3:-}" >"$T/$1.bin"
	[[ ${3:-} == *nomaint ]] || echo '# knows x-karb-maintenance' >>"$T/$1.bin"
	cat >>"$T/$1.bin" <<'EOF'
# A credential path is <dir named for the site>/config.
site_of() { local b; b=$(basename "$1" .toml); [[ $b != config ]] || b=$(basename "$(dirname "$1")"); echo "$b"; }
case $1 in
serve)
	db=$KARB_STATE/karb/$2/karb.db
	mkdir -p "$(dirname "$db")"
	[[ -f $db ]] || echo "SQLite format 3" >"$db"
	if [[ $(head -c 16 "$db" | od -An -tx1 | tr -d ' \n') == *00 ]]; then
		[[ ! -f $STUB/writes-$name ]] || python3 -I -c 'import sqlite3, sys, uuid
c = sqlite3.connect(sys.argv[1]); t = sys.argv[2]
if t.startswith("change:"): c.execute("UPDATE %s SET %s = ?" % (t[7:], "day" if t[7:] == "pageview_daily" else "id"), (str(uuid.uuid4()),))
else: c.execute("INSERT INTO %s VALUES (?)" % t, (str(uuid.uuid4()),))
c.commit()' "$db" "$(cat "$STUB/writes-$name")"
	else
		echo "migrated by $name" >>"$db"
	fi
	[[ $mode != crash* ]] || exit 1
	[[ $mode == broken* ]] || touch "$STUB/ready/$2" ;;
--version) echo "karb ${version#v}" ;;
health) [[ -f $STUB/ready/$(site_of "$3") ]] ;;
audit) [[ $mode != badaudit* ]] && echo "ok: 1 events" ;;
status)
	# v0.2.0 does not know the `currency` key, as v0.18.35 does not.
	n=$(grep -n -m1 '^currency' "$3" | cut -d: -f1 || true)
	if [[ -n $n && $version == v0.2.0 ]]; then
		echo "Error: parsing config $3: line $n: unknown field \`currency\`, expected one of \`data_dir\`" >&2
		exit 1
	fi
	echo "overall    healthy" ;;
keycheck) [[ $(cat "$CREDENTIALS_DIRECTORY/keys_kavenegar.key") == KEY ]] ;;
pack)
	if [[ $2 == directions ]]; then
		[[ -f $4/pack.json ]] || exit 1
		printf 'default\tپیش‌فرض\t\ncalm\tآرام\tرنگ‌های ملایم\n'
	else
		echo "karb $name $*"; [[ ${*: -2:1} != --vars ]] || { echo "vars:"; cat "${*: -1}"; }
		# A release that knows the demo flags says so in its help.
		[[ $mode != flags || ${*: -1} != --help ]] || echo "--demo --primary <PRIMARY> --accent <ACCENT>"
	fi ;;
*) echo "karb $name $*" ;;
esac
EOF
	chmod +x "$T/$1.bin"
}
# What there-and-back writes when an old and a new program passed: prove <old> <new>.
prove() {
	local o n
	o=$(sha256sum "$1" | cut -c1-64) n=$(sha256sum "$2" | cut -c1-64)
	mkdir -p "$KARB_LIB/proofs"
	printf 'there-and-back 1\nold %s\nnew %s\nunread %s\n' "$o" "$n" 'the currency row' >"$KARB_LIB/proofs/$o-$n"
}
mkbin v1
mkbin v2
mkbin v3-broken v3 broken
mkbin t020 v0.2.0
mkbin t030 v0.3.0 broken
mkbin t040 v0.4.0 badaudit
mkbin t050 v0.5.0 flags
# Without maintenance mode: checked open, so the backup goes back only when
# nothing was written.
mkbin o040 v0.4.0 badaudit-nomaint

# systemctl: logs every call; start/restart runs the site's pinned binary;
# the backup unit copies the database like `karb backup --dir` would (an
# unreadable one fails; $STUB/rotate names a file rotation removes), then
# runs the unit's second step, `karb-ctl backup-files`.
cat >"$T/bin/systemctl" <<'EOF'
#!/usr/bin/env bash
set -eu
echo "systemctl $*" >>"$STUB/log"
# A visitor tries to write before and after every step.
"$STUB/bin/visitor"; trap '"$STUB/bin/visitor"' EXIT
unit=${2:-}
case $1 in
start | restart)
	case $unit in
	karb-backup@*.service)
		s=${unit#karb-backup@}; s=${s%.service}
		n=$(($(cat "$STUB/backups" 2>/dev/null || echo 0) + 1)); echo "$n" >"$STUB/backups"
		d=$KARB_STATE/karb-backups/$s; mkdir -p "$d"
		[[ $(head -c 15 "$KARB_STATE/karb/$s/karb.db") == "SQLite format 3" ]] || exit 1
		cp "$KARB_STATE/karb/$s/karb.db" "$d/karb-20261208T$(printf %06d "$n")Z.db"
		if [[ -f $STUB/rotate ]]; then rm -f "$(cat "$STUB/rotate")" "$STUB/rotate"; fi
		# Like systemd with DynamicUser: the unit names both directories
		# through symlinks into private/.
		lib=${KARB_STATE%/private}
		for kind in karb karb-backups; do
			mkdir -p "$lib/$kind"
			[[ -L $lib/$kind/$s ]] || ln -s "../private/$kind/$s" "$lib/$kind/$s"
		done
		bash "$CTL" backup-files "$lib/karb/$s" "$lib/karb-backups/$s" ;;
	karb@*.service)
		s=${unit#karb@}; s=${s%.service}
		# Test hooks: one restart that fails, or one that never gets ready.
		if [[ -f $STUB/failrestart ]]; then rm -f "$STUB/failrestart"; exit 1; fi
		# The restart after this one fails.
		if [[ -f $STUB/failnext ]]; then mv "$STUB/failnext" "$STUB/failrestart"; fi
		# Test hook: whoever asked for this restart is killed in the middle.
		if [[ -f $STUB/killonrestart ]]; then rm -f "$STUB/killonrestart"; kill -9 "$PPID"; exit 1; fi
		rm -f "$STUB/ready/$s"; touch "$STUB/running-$s"
		# Like the units: karb-recover@ first (Wants=, so its failure is
		# ignored), then the program. A recovery that waits for the lock of the
		# script calling us hangs.
		if grep -qsx 'Wants=karb-recover@%i.service' "$SYSTEMD_DIR/karb@.service" &&
			grep -qs '^ExecStart=.*upgrade-recover %i --pre-start$' "$SYSTEMD_DIR/karb-recover@.service"; then
			rc=0
			timeout 20 bash "$CTL" upgrade-recover "$s" --pre-start >>"$STUB/prestart" 2>&1 || rc=$?
			echo "prestart $s $rc" >>"$STUB/log"
		fi
		"$KARB_LIB/sites/$s" serve "$s"
		if [[ -f $STUB/unreadyonce ]]; then rm -f "$STUB/unreadyonce" "$STUB/ready/$s"; fi ;;
	karb-hub.service)
		# Like the unit: ExecStartPre `check`, then the hub through the
		# symlink. A manual restart resets NRestarts, as systemd does.
		rm -f "$STUB/running-karb-hub"; echo 0 >"$STUB/hub-nrestarts"
		"$KARB_LIB/hub/current" check || exit 1
		"$KARB_LIB/hub/current" mode >"$STUB/hub-mode"
		touch "$STUB/running-karb-hub" ;;
	esac ;;
show)
	# `status --json` asks for every site's counters in one call.
	if [[ ${3:-} == Id,* ]]; then cat "$STUB/show-usage" 2>/dev/null || true; exit 0; fi
	# A crash-looping hub is restarted by systemd between two reads.
	n=$(cat "$STUB/hub-nrestarts" 2>/dev/null || echo 0)
	if [[ $(cat "$STUB/hub-mode" 2>/dev/null) == crashloop ]]; then n=$((n + 1)); echo "$n" >"$STUB/hub-nrestarts"; fi
	echo "$n" ;;
stop)
	s=${unit#karb@}; s=${s%.service}; rm -f "$STUB/ready/$s" "$STUB/running-$s" ;;
disable)
	unit=${3:-}; s=${unit#karb@}; s=${s%.service}; rm -f "$STUB/ready/$s" "$STUB/running-$s" ;;
is-active)
	s=${unit#karb@}; s=${s%.service}
	if [[ -f $STUB/running-$s ]]; then echo active; else echo inactive; exit 3; fi ;;
list-units) cat "$STUB/units-listed" 2>/dev/null || true ;;
esac
EOF
# systemd-run: logs, then runs the command after the options.
cat >"$T/bin/systemd-run" <<'EOF'
#!/usr/bin/env bash
echo "systemd-run $*" >>"$STUB/log"
"$STUB/bin/visitor"
while (($#)); do
	case $1 in
	-p) case $2 in
		LoadCredential=config:*) cred=${2#LoadCredential=config:} ;;
		LoadCredential=keys:*) keys=${2#LoadCredential=keys:} ;;
		LoadCredential=vars:*) vars=${2#LoadCredential=vars:} ;;
		esac; shift 2 ;;
	-*) shift ;;
	*) break ;;
	esac
done
# Like systemd: a private credentials directory holding the file.
if [[ -n ${cred:-} ]]; then
	CREDENTIALS_DIRECTORY=$(mktemp -d)/$(basename "$cred" .toml); export CREDENTIALS_DIRECTORY
	mkdir -p "$CREDENTIALS_DIRECTORY"
	cp "$cred" "$CREDENTIALS_DIRECTORY/config"
	echo "credential $cred" >>"$STUB/log"
	# A directory credential: each file arrives as keys_<file>.
	if [[ -n ${keys:-} ]]; then
		[[ -d $keys ]] || { echo "keys credential $keys missing" >&2; exit 1; }
		for f in "$keys"/*; do [[ -f $f ]] && cp "$f" "$CREDENTIALS_DIRECTORY/keys_$(basename "$f")"; done
	fi
	if [[ -n ${vars:-} ]]; then cp "$vars" "$CREDENTIALS_DIRECTORY/vars"; fi
fi
exec "$@"
EOF
# curl: the site behind the port answers when it reports ready. /readyz
# prints the code (-w); any other page fails like `curl -f` when not ready. A
# closed site of a build that knows maintenance mode turns away a request
# without the file's value (read from stdin, as -K - does).
cat >"$T/bin/curl" <<'EOF'
#!/usr/bin/env bash
url=${*: -1}; port=${url#http://127.0.0.1:}; path=/${port#*/}; port=${port%%/*}
s=$(awk -v p="$port" '$3 == p { print $1 }' "$KARB_ETC/instances")
if [[ $path == /readyz ]]; then
	if [[ -f $STUB/ready/$s ]]; then printf 200; else printf 503; fi
	exit
fi
echo "curl $*" >>"$STUB/log"
"$STUB/bin/visitor"
sent=''
if [[ " $* " == *' -K - '* ]]; then sent=$(sed -n 's/^header = "x-karb-maintenance: \(.*\)"$/\1/p'); fi
[[ -f $STUB/ready/$s ]] || exit 22
f=$KARB_STATE/karb/$s/maintenance
if [[ -f $f ]] && grep -q x-karb-maintenance "$KARB_LIB/sites/$s"; then
	stat -c %a "$f" >>"$STUB/modes"
	if [[ -n $sent && $sent == "$(head -1 "$f")" ]]; then
		echo "$sent" >>"$STUB/values"
	else
		[[ ! -f $STUB/letsin ]] || exit 0
		[[ " $* " != *' -D - '* ]] || printf 'HTTP/1.1 503\r\nx-karb-maintenance: on\r\n'
		[[ " $* " != *' -fsS '* ]] || exit 22
	fi
fi
EOF
# A visitor of the site `rel`, while $STUB/visitors is there: writes to the
# live database when the site is up and open, and keeps a list of what it wrote.
cat >"$T/bin/visitor" <<'EOF'
#!/usr/bin/env bash
[[ -f $STUB/visitors ]] || exit 0
if [[ ! -f $STUB/running-rel || ! -f $STUB/ready/rel ]] ||
	{ [[ -e $KARB_STATE/karb/rel/maintenance ]] && grep -q x-karb-maintenance "$KARB_LIB/sites/rel"; }; then
	echo "visitor refused" >>"$STUB/log"
	exit 0
fi
n=$(($(wc -l <"$STUB/visitors") + 1))
echo "visit $n" >>"$STUB/visitors"
echo "visit $n" >>"$KARB_STATE/karb/rel/karb.db"
echo "visitor wrote" >>"$STUB/log"
EOF
chmod +x "$T/bin/"*

fails=0
ok() { echo "ok   $*"; }
bad() { echo "FAIL $*" >&2; fails=$((fails + 1)); }
check() { local what=$1; shift; if "$@"; then ok "$what"; else bad "$what"; fi; }
not() { ! "$@"; }
run() { bash "$ctl" "$@" >"$T/out" 2>&1; }
link() { readlink "$KARB_LIB/sites/$1" 2>/dev/null || true; }
db() { cat "$KARB_STATE/karb/$1/karb.db"; }

# --- provision ---------------------------------------------------------------
check "provision alpha" run provision alpha "$T/v1.bin" v1
check "alpha pinned to v1" [ "$(link alpha)" = "$KARB_LIB/versions/karb-v1" ]
check "alpha ready" [ -f "$T/ready/alpha" ]
check "config written" grep -q 'bind = "127.0.0.1:18081"' "$KARB_ETC/alpha.toml"
check "config is root-only 0600" [ "$(stat -c %a "$KARB_ETC/alpha.toml" 2>/dev/null || stat -f %Lp "$KARB_ETC/alpha.toml")" = 600 ]
check "service unit loads the config as a credential" grep -q '^LoadCredential=config:/etc/karb/%i.toml' "$SYSTEMD_DIR/karb@.service"
# shellcheck disable=SC2016 # the literal unit text, not an expansion
check "service reads the credential" grep -q -- '--config ${CREDENTIALS_DIRECTORY}/config' "$SYSTEMD_DIR/karb@.service"
check "backup unit loads the config as a credential" grep -q '^LoadCredential=config:/etc/karb/%i.toml' "$SYSTEMD_DIR/karb-backup@.service"
# shellcheck disable=SC2016
check "backup reads the credential" grep -q -- '--config ${CREDENTIALS_DIRECTORY}/config' "$SYSTEMD_DIR/karb-backup@.service"
check "service unit loads the key directory as a credential" grep -q '^LoadCredential=keys:/etc/karb/%i.d$' "$SYSTEMD_DIR/karb@.service"
check "provision creates the key directory" [ -d "$KARB_ETC/alpha.d" ]
check "key directory is root-only 0700" [ "$(stat -c %a "$KARB_ETC/alpha.d" 2>/dev/null || stat -f %Lp "$KARB_ETC/alpha.d")" = 700 ]
check "provision creates every listed site's key directory" [ -d "$KARB_ETC/beta.d" ]
check "units installed" cmp -s "$KARB_LIB/units/karb@.service" "$SYSTEMD_DIR/karb@.service"
check "unit runs the site's symlink" grep -q '^ExecStart=/usr/local/lib/karb/sites/%i serve' "$SYSTEMD_DIR/karb@.service"
check "backup timer enabled" grep -q 'enable --now karb-backup@alpha.timer' "$T/log"
# The generated route equals the documented template with the values filled in.
sed -e '/^#/d' -e '/regex:/s/HOST/alpha\\\\.example/' -e 's/SITE/alpha/g' -e 's/HOST/alpha.example/g' -e 's/PORT/18081/g' \
	"$root/deploy/traefik/karb-instance.yml.example" >"$T/want.yml"
check "traefik route matches the template" diff <(sed 1d "$T/traefik/karb-alpha.yml") "$T/want.yml"
check "provision twice refused" not run provision alpha "$T/v1.bin" v1
echo 'custom = 1' >>"$KARB_ETC/alpha.toml"

check "provision beta" run provision beta "$T/v1.bin" v1
check "beta shares the v1 file" [ "$(link beta)" = "$KARB_LIB/versions/karb-v1" ]

echo "# hand-written" >"$T/traefik/karb-gamma.yml"
printf 'gamma gamma.example 18083\n' >>"$KARB_ETC/instances"
check "foreign route blocks provision" not run provision gamma "$T/v1.bin" v1
check "foreign route kept" grep -q 'hand-written' "$T/traefik/karb-gamma.yml"

# --- inventory -----------------------------------------------------------------
check "unknown site refused" not run backup nope
check "bad site name refused" not run backup 'Bad_Name'
printf 'delta delta.example 18081\n' >>"$KARB_ETC/instances"
check "duplicate port refused" not run backup alpha
sed -i.bak '/^delta /d' "$KARB_ETC/instances"

# --- status --------------------------------------------------------------------
check "status" run status
check "status shows alpha on v1, ready" grep -Eq '^alpha +alpha.example +active +karb-v1 +200' "$T/out"
check "status --json" run status --json
check "json lists alpha ready on karb-v1" jq -e '.[] | select(.site=="alpha") | .ready==true and .version=="karb-v1" and .domain=="alpha.example"' "$T/out"
check "json is one array" jq -e 'type=="array"' "$T/out"
check "status --json filters to one site" run status --json alpha
check "json filter yields only alpha" jq -e 'length==1 and .[0].site=="alpha"' "$T/out"

# --- usage (metering) ------------------------------------------------------------
export CGROUP_ROOT=$T/cgroup
mkdir -p "$CGROUP_ROOT/karb/alpha"
printf 'low 0\nhigh 7\nmax 0\noom 0\n' >"$CGROUP_ROOT/karb/alpha/memory.events"
cat >"$T/show-usage" <<'SHOW'
Id=karb@alpha.service
MemoryCurrent=10485760
MemoryPeak=31457280
MemoryHigh=67108864
MemoryMax=100663296
CPUUsageNSec=1500000000
CPUQuotaPerSecUSec=500ms
NRestarts=2
InvocationID=0123456789abcdef0123456789abcdef
ControlGroup=/karb/alpha

Id=karb@beta.service
MemoryCurrent=[not set]
MemoryPeak=18446744073709551615
MemoryHigh=infinity
MemoryMax=infinity
CPUUsageNSec=[not set]
CPUQuotaPerSecUSec=infinity
NRestarts=0
InvocationID=
ControlGroup=
SHOW
mkdir -p "$KARB_STATE/karb/alpha/storage"
head -c 40000 /dev/zero >"$KARB_STATE/karb/alpha/storage/blob"
ln -s / "$KARB_STATE/karb/alpha/themes"
: >"$T/log"
check "status --json with usage" run status --json
usage() { jq -e ".[] | select(.site==\"$1\") | .usage | $2" "$T/out" >/dev/null; }
check "memory, limits and processor time" usage alpha '.memory_bytes==10485760 and .memory_peak_bytes==31457280 and .memory_high_bytes==67108864 and .memory_max_bytes==100663296 and .cpu_nsec==1500000000 and .cpu_quota_percent==50'
check "restarts, slowed count and the run" usage alpha '.restarts==2 and .memory_slowed==7 and .run=="0123456789abcdef0123456789abcdef"'
check "disk: files counted, a planted link not followed" usage alpha '.files_bytes>=40000 and .files_bytes<1000000 and .data_bytes>=.files_bytes and .database_bytes>0'
check "what systemd does not know is left out, not zero" usage beta 'has("memory_bytes") or has("memory_peak_bytes") or has("memory_high_bytes") or has("cpu_nsec") or has("cpu_quota_percent") or has("run") or has("memory_slowed") | not'
check "one systemctl show for all sites" [ "$(grep -c '^systemctl show -p Id,' "$T/log")" = 1 ]
check "out of time: disk is left out, not zero" env DU_BUDGET=0 bash "$ctl" status --json alpha
DU_BUDGET=0 run status --json alpha
check "no disk numbers without time" usage alpha 'has("data_bytes") or has("files_bytes") or has("database_bytes") | not'
rm -rf "$KARB_STATE/karb/alpha/storage" "$KARB_STATE/karb/alpha/themes"
rm -f "$T/show-usage"

# --- upgrade keeps keys, recreates a missing key directory -------------------------
printf 'KEY\n' >"$KARB_ETC/alpha.d/kavenegar.key"
chmod 0600 "$KARB_ETC/alpha.d/kavenegar.key"
rm -r "$KARB_ETC/beta.d"

# --- backup --------------------------------------------------------------------
check "backup" run backup alpha
first=$(tail -1 "$T/out")
check "backup prints the new file" [ -f "$first" ]

# --- upgrade -------------------------------------------------------------------
check "upgrade alpha to v2" run upgrade alpha "$T/v2.bin" v2
check "alpha on v2" [ "$(link alpha)" = "$KARB_LIB/versions/karb-v2" ]
check "beta still on v1" [ "$(link beta)" = "$KARB_LIB/versions/karb-v1" ]
check "alpha database migrated by v2" grep -q 'migrated by v2' "$KARB_STATE/karb/alpha/karb.db"
check "config never overwritten" grep -q 'custom = 1' "$KARB_ETC/alpha.toml"
check "upgrade keeps the keys" [ "$(cat "$KARB_ETC/alpha.d/kavenegar.key")" = KEY ]
check "upgrade recreates a missing key directory" [ -d "$KARB_ETC/beta.d" ]
check "keys never printed" not grep -q KEY "$T/out"
check "versions are immutable" not run upgrade alpha "$T/v1.bin" v2
check "same version is a no-op" run upgrade alpha "$T/v2.bin" v2

# --- failed upgrade rolls back the binary and the database ----------------------
before=$(db alpha)
check "upgrade to a broken build fails" not run upgrade alpha "$T/v3-broken.bin" v3-broken
check "it says it rolled back" grep -q 'rolled back' "$T/out"
check "alpha back on v2" [ "$(link alpha)" = "$KARB_LIB/versions/karb-v2" ]
check "alpha ready again" [ -f "$T/ready/alpha" ]
# The pre-upgrade database came back; v2 restarting on it adds one line.
check "pre-upgrade database restored" [ "$(db alpha)" = "$(printf '%s\nmigrated by v2' "$before")" ]
check "broken database kept aside" grep -lq 'migrated by v3-broken' "$KARB_STATE/karb/alpha/"karb.db.before-*
check "beta untouched" [ "$(link beta)" = "$KARB_LIB/versions/karb-v1" ]

# --- restore -------------------------------------------------------------------
check "restore refuses a non-database" not run restore alpha "$KARB_ETC/instances"
check "restore alpha" run restore alpha "$first"
check "restored database is the backup" [ "$(db alpha)" = "$(printf '%s\nmigrated by v2' "$(cat "$first")")" ]
check "restore took a safety backup first" grep -q 'safety backup' "$T/out"

# --- exec ----------------------------------------------------------------------
check "exec" run exec alpha -- audit verify --config /etc/karb/alpha.toml
check "exec runs as the site's user" grep -q 'systemd-run .*User=karb-alpha ' "$T/log"
check "exec runs the site's pinned binary" grep -q '/sites/alpha audit verify --config /etc/karb/alpha.toml$' "$T/log"
check "exec passes the config as a credential" grep -q 'systemd-run .*-p LoadCredential=config:.*/alpha.toml' "$T/log"
check "exec passes the command's output" grep -q '^ok: 1 events' "$T/out"
check "exec passes the key directory as a credential" grep -q 'systemd-run .*-p LoadCredential=keys:.*/alpha.d' "$T/log"
check "exec sees the key as keys_<file>" run exec alpha -- keycheck

# --- units guard ---------------------------------------------------------------
echo "# changed" >>"$KARB_LIB/units/karb@.service"
printf 'karb@legacy.service loaded active running karb site legacy\n' >"$T/units-listed"
check "new units refused while a site has no pinned binary" not run upgrade beta "$T/v2.bin" v2
check "beta still on v1 after the refusal" [ "$(link beta)" = "$KARB_LIB/versions/karb-v1" ]
rm "$T/units-listed"
check "new units installed once every site is pinned" run upgrade beta "$T/v2.bin" v2
check "changed unit installed" grep -q '# changed' "$SYSTEMD_DIR/karb@.service"

# --- H0-14: deploy by tag, smoke, rollback -------------------------------------
check "upgrade beta to tag v0.2.0" run upgrade beta "$T/t020.bin" v0.2.0
check "smoke with the right version" run smoke beta v0.2.0
check "smoke checked the home page" grep -q 'curl .*Host: beta.example.*http://127.0.0.1:18082/' "$T/log"
check "smoke fails on a wrong version" not run smoke beta v0.1.9
before=$(db beta)
check "upgrade to a broken tag fails" not run upgrade beta "$T/t030.bin" v0.3.0
check "broken tag rolled back to v0.2.0" [ "$(link beta)" = "$KARB_LIB/versions/karb-v0.2.0" ]
check "broken tag: pre-upgrade database back" [ "$(db beta)" = "$(printf '%s\nmigrated by t020' "$before")" ]
check "deploy of a broken tag fails" not run deploy beta "$T/t030.bin" v0.3.0 v0.3.0
check "deploy of a broken tag leaves v0.2.0" [ "$(link beta)" = "$KARB_LIB/versions/karb-v0.2.0" ]
before=$(db beta)
# No proof for the pair: an automatic call takes no backup, it closes the site.
touch "$T/unreadable"
check "deploy that fails its smoke, no proof" not run deploy beta "$T/o040.bin" v0.4.0 v0.4.0
check "no proof, unreadable log: not taken for unwritten" grep -q 'what was written since the backup could not be read' "$T/out"
rm -f "${T:?}/unreadable"
check "no proof: says the site is closed and why" grep -q 'beta is CLOSED: it cannot go back by itself: there is no there-and-back proof' "$T/out"
check "no proof: the database is as the new program left it" [ "$(db beta)" = "$(printf '%s\nmigrated by o040' "$before")" ]
check "no proof: the site is off" grep -q 'disable --now karb@beta.service' "$T/log"
check "no proof: a person's rollback changes nothing" not run rollback beta
check "no proof: and says so" grep -q 'nothing was changed and beta is not running (this command did not stop it): there is no there-and-back proof' "$T/out"
check "no proof: says where a written proof goes" grep -q "beside the new program.*copy that to the same place" "$T/out"
check "no proof: nor did it" [ "$(link beta)" = "$KARB_LIB/versions/karb-v0.4.0" ]
# The named way: over the backup, after saying what that loses.
check "rollback over the backup, named" run rollback beta --with-backup
check "it says what is newer than the backup" grep -q 'Newer than it, and gone from the site after this:' "$T/out"
check "over the backup: back on v0.2.0" [ "$(link beta)" = "$KARB_LIB/versions/karb-v0.2.0" ]
check "over the backup: the database from before" [ "$(db beta)" = "$(printf '%s\nmigrated by t020' "$before")" ]
check "over the backup: the newer one kept aside" grep -lq 'migrated by o040' "$KARB_STATE/karb/beta/"karb.db.before-*
check "rollback is used once" not run rollback beta
check "resume after it" run resume beta

# There, back and there again, with a proof: nothing written is lost.
check "upgrade to t050" run upgrade beta "$T/t050.bin" v0.5.0
prove "$KARB_LIB/versions/karb-v0.2.0" "$KARB_LIB/versions/karb-v0.5.0"
echo 'order after the update' >>"$KARB_STATE/karb/beta/karb.db"
check "rollback with a proof" run rollback beta
check "back: on v0.2.0" [ "$(link beta)" = "$KARB_LIB/versions/karb-v0.2.0" ]
check "back: what was written since the update is there" grep -q 'order after the update' "$KARB_STATE/karb/beta/karb.db"
check "back: says what the old version will not show" grep -q 'not shown until the next update: the currency row' "$T/out"
echo 'order written by the old version' >>"$KARB_STATE/karb/beta/karb.db"
check "there again" run upgrade beta "$T/t050.bin" v0.5.0
check "there again: both orders are there" [ "$(grep -c '^order ' "$KARB_STATE/karb/beta/karb.db")" = 2 ]
check "there again: and it can go back again" run rollback beta
check "... still with both" [ "$(grep -c '^order ' "$KARB_STATE/karb/beta/karb.db")" = 2 ]
# A config line the old program does not know: said before anything is stopped.
check "upgrade to t050 again" run upgrade beta "$T/t050.bin" v0.5.0
cp "$KARB_ETC/beta.toml" "$T/beta.toml.keep"
echo 'currency = "IRR"' >>"$KARB_ETC/beta.toml"
line=$(grep -c '' "$KARB_ETC/beta.toml")
for how in '' --with-backup; do
	: >"$T/log"
	before=$(db beta)
	check "config ${how:-rollback}: refused" not run rollback beta $how
	check "config ${how:-rollback}: names the line" grep -q "nothing was changed: karb-v0.2.0 cannot read .*beta.toml: line $line: unknown field .currency." "$T/out"
	check "config ${how:-rollback}: not stopped" not grep -qE '(stop|disable).* karb@beta' "$T/log"
	check "config ${how:-rollback}: program and database as they were" [ "$(link beta)" = "$KARB_LIB/versions/karb-v0.5.0" -a "$(db beta)" = "$before" ]
done
cp "$T/beta.toml.keep" "$KARB_ETC/beta.toml"
check "config: with the line out it goes back" run rollback beta
# The same when a deploy would go back by itself: closed, for a person.
echo 'currency = "IRR"' >>"$KARB_ETC/beta.toml"
prove "$KARB_LIB/versions/karb-v0.2.0" "$T/o040.bin"
check "config: a failed deploy does not go back" not run deploy beta "$T/o040.bin" v0.4.0 v0.4.0
check "config: closed, and says why" grep -q 'beta is CLOSED: .*cannot read .*currency' "$T/out"
check "config: still the new program" [ "$(link beta)" = "$KARB_LIB/versions/karb-v0.4.0" ]
cp "$T/beta.toml.keep" "$KARB_ETC/beta.toml"
check "config: resume" run resume beta
check "config: and back by hand" run rollback beta --with-backup
# The refusal: nothing changed and running, where a proof comes from, the backup last.
check "upgrade to t050 for the refusal" run upgrade beta "$T/t050.bin" v0.5.0
p=$KARB_LIB/proofs/$(sha256sum "$KARB_LIB/versions/karb-v0.2.0" | cut -c1-64)-$(sha256sum "$KARB_LIB/versions/karb-v0.5.0" | cut -c1-64)
rm -f "$p"
check "refusal: refused" not run rollback beta
check "refusal: first that nothing changed and the site runs" grep -q 'nothing was changed and beta is running' "$T/out"
check "refusal: then how to get the proof" grep -q 'there-and-back --old=.*karb-v0.2.0 --new=.*karb-v0.5.0' "$T/out"
check "refusal: the backup last, and its cost" eval 'tail -n 1 "$T/out" | grep -q -- "rollback beta --with-backup .* loses everything entered since [0-9-]* [0-9:]* UTC"'
check "refusal: the named way works" run rollback beta --with-backup
# A proof that came with the release is installed with the program.
o=$(sha256sum "$KARB_LIB/versions/karb-v0.2.0" | cut -c1-64)
cp "$T/t020.bin" "$T/rel.bin"; echo '# a release' >>"$T/rel.bin"
n=$(sha256sum "$T/rel.bin" | cut -c1-64)
printf 'there-and-back 1\nold %s\nnew %s\n' "$o" "$n" >"$T/rel.bin.proof-$o"
printf 'there-and-back 1\nold %s\nnew 0000\n' "$n" >"$T/rel.bin.proof-$n"
check "release proof: upgrade" run upgrade beta "$T/rel.bin" v0.6.0
check "release proof: installed where rollback looks" cmp -s "$T/rel.bin.proof-$o" "$KARB_LIB/proofs/$o-$n"
check "release proof: one for another program is not installed" [ ! -e "$KARB_LIB/proofs/$n-$n" ]
check "release proof: rollback takes it" run rollback beta
# A migration the old program does not know refuses, proof or no proof.
prove "$KARB_LIB/versions/karb-v0.2.0" "$KARB_LIB/versions/karb-v0.5.0"
cp "$KARB_STATE/karb/beta/karb.db" "$T/beta.db.keep"
realdb() { # realdb <file> <migration>...
	rm -f "${1:?}"
	python3 -I -c 'import sqlite3, sys
c = sqlite3.connect(sys.argv[1])
c.execute("CREATE TABLE _sqlx_migrations (version INTEGER)"); c.execute("CREATE TABLE event_log (id TEXT)")
c.execute("CREATE TABLE outbox (id TEXT, status TEXT, attempts INTEGER)")
for t in ("a_table_nobody_named", "sessions", "visit_session", "backup_mark"): c.execute("CREATE TABLE %s (id TEXT)" % t)
c.execute("CREATE TABLE pageview_daily (day TEXT PRIMARY KEY) WITHOUT ROWID")
for t in ("a_table_nobody_named", "heartbeat", "job_state", "subscription_bookmark"):
    c.execute("CREATE TABLE IF NOT EXISTS %s (id TEXT)" % t); c.execute("INSERT INTO %s VALUES (?)" % t, ("before",))
c.execute("INSERT INTO outbox VALUES (\"m\", \"new\", 0)")
c.executemany("INSERT INTO _sqlx_migrations VALUES (?)", [(int(v),) for v in sys.argv[2:]]); c.commit()' "$@"
}
check "upgrade to t050, newer migration" run upgrade beta "$T/t050.bin" v0.5.0
pre=$(sed -n 2p "$KARB_LIB/sites/beta.previous")
realdb "$pre" 1
realdb "$KARB_STATE/karb/beta/karb.db" 1 2
: >"$T/log"
check "newer migration with a valid proof: refused" not run rollback beta
check "newer migration: says which" grep -q 'carries migrations karb-v0.2.0 does not know (2)' "$T/out"
check "newer migration: no proof is promised to help" not grep -q 'there-and-back --old' "$T/out"
check "newer migration: not stopped" not grep -qE '(stop|disable).* karb@beta' "$T/log"
# Whatever holds newer rows is named, a table this script never heard of too.
python3 -I -c 'import sqlite3, sys
c = sqlite3.connect(sys.argv[1])
for t in ("zz_added_later", "crm_note", "users", "ledger_entry", "payment_intent"):
    c.execute("CREATE TABLE %s (id TEXT)" % t); c.execute("INSERT INTO %s VALUES (\"new\")" % t)
c.execute("DELETE FROM a_table_nobody_named"); c.commit()' "$KARB_STATE/karb/beta/karb.db"
check "back from it" run rollback beta --with-backup
check "it names every table with newer rows, money first" grep -qF 'gone from the site after this: payments started: 1, wallet entries: 1, users: 1, crm_note: 1, zz_added_later: 1' "$T/out"
check "it names a table added later" grep -q 'gone from the site after this: .*zz_added_later: 1' "$T/out"
check "it names what comes back" grep -q 'removed since, and back after this: a_table_nobody_named: 1' "$T/out"
# A deploy whose smoke fails, without a proof: back by itself when nothing was written.
realdb "$KARB_STATE/karb/beta/karb.db" 1
rm -f "${KARB_LIB:?}"/proofs/*
check "deploy, nothing written: fails" not run deploy beta "$T/o040.bin" v0.4.0 v0.4.0
check "deploy, nothing written: says so" grep -q 'nothing was written since the backup' "$T/out"
check "deploy, nothing written: back and open" [ "$(link beta)" = "$KARB_LIB/versions/karb-v0.2.0" -a -f "$T/ready/beta" ]
check "deploy, nothing written: not suspended" not grep -q 'CLOSED' "$T/out"
echo event_log >"$T/writes-o040"
check "deploy, an event written: fails" not run deploy beta "$T/o040.bin" v0.4.0 v0.4.0
check "deploy, an event written: closed for a person" grep -q 'beta is CLOSED: .*something was written since the backup' "$T/out"
check "deploy, an event written: still the new program, its event kept" [ "$(link beta)" = "$KARB_LIB/versions/karb-v0.4.0" -a "$(python3 -I -c 'import sqlite3,sys; print(sqlite3.connect(sys.argv[1]).execute("select count(*) from event_log").fetchone()[0])' "$KARB_STATE/karb/beta/karb.db")" = 1 ]
check "deploy, closed: resume" run resume beta
check "deploy, closed: and back by hand" run rollback beta --with-backup
# Any other table that changed stops it, known to this script or not.
for t in a_table_nobody_named change:a_table_nobody_named pageview_daily sessions visit_session change:heartbeat change:job_state change:subscription_bookmark change:outbox; do
	rm -f "${T:?}/writes-o040"
	realdb "$KARB_STATE/karb/beta/karb.db" 1
	echo "$t" >"$T/writes-o040"
	check "deploy, $t written: fails" not run deploy beta "$T/o040.bin" v0.4.0 v0.4.0
	case $t in
	a_table_nobody_named)
		check "deploy, an unknown table written: closed, and names it" grep -q 'beta is CLOSED: .*something was written since the backup (a_table_nobody_named)' "$T/out"
		check "deploy, after it: resume" run resume beta
		check "deploy, after it: back" run rollback beta --with-backup ;;
	change:a_table_nobody_named)
		check "deploy, a row changed in place, no event: closed" grep -q 'beta is CLOSED: .*something was written since the backup (a_table_nobody_named)' "$T/out"
		check "deploy, after the change: resume" run resume beta
		check "deploy, after the change: back" run rollback beta --with-backup ;;
	change:outbox)
		check "deploy, a message's row changed: closed" grep -q 'beta is CLOSED: .*something was written since the backup (outbox)' "$T/out"
		check "deploy, after the message: resume" run resume beta
		check "deploy, after the message: back" run rollback beta --with-backup ;;
	*) check "deploy, only $t written: goes back" grep -q 'nothing was written since the backup' "$T/out" ;;
	esac
done
rm -f "${T:?}/writes-o040"
# `upgrade` itself, when the new program serves but never says it is ready.
realdb "$KARB_STATE/karb/beta/karb.db" 1
touch "$T/unreadyonce"
check "upgrade, not ready, nothing written: fails" not run upgrade beta "$T/o040.bin" v0.4.0
check "upgrade, nothing written: rolled back" grep -q 'upgrade failed and was rolled back' "$T/out"
check "upgrade, nothing written: the old program, ready" [ "$(link beta)" = "$KARB_LIB/versions/karb-v0.2.0" -a -f "$T/ready/beta" ]
echo event_log >"$T/writes-o040"
touch "$T/unreadyonce"
check "upgrade, not ready, written: fails" not run upgrade beta "$T/o040.bin" v0.4.0
rm -f "${T:?}/writes-o040"
check "upgrade, written: closed for a person" grep -q 'beta is CLOSED: .*not ready on karb-v0.4.0.*(event_log)' "$T/out"
check "upgrade, written: says what to run" grep -q 'karb-ctl rollback beta --with-backup' "$T/out"
check "upgrade, written: the data stays" [ "$(python3 -I -c 'import sqlite3, sys; print(sqlite3.connect(sys.argv[1]).execute("SELECT count(*) FROM event_log").fetchone()[0])' "$KARB_STATE/karb/beta/karb.db")" = 1 ]
check "upgrade, written: stopped, on the new program" [ ! -f "$T/running-beta" -a "$(link beta)" = "$KARB_LIB/versions/karb-v0.4.0" ]
check "upgrade, written: resume opens it" run resume beta
check "upgrade, written: and that command goes back" run rollback beta --with-backup
check "upgrade, written: then the old program" [ "$(link beta)" = "$KARB_LIB/versions/karb-v0.2.0" ]
cp "$T/beta.db.keep" "$KARB_STATE/karb/beta/karb.db"
check "upgrade to t050 before the pair tests" run upgrade beta "$T/t050.bin" v0.5.0
check "and back" eval 'prove "$KARB_LIB/versions/karb-v0.2.0" "$KARB_LIB/versions/karb-v0.5.0" && run rollback beta'
# A proof for another pair is none.
check "upgrade to t050 once more" run upgrade beta "$T/t050.bin" v0.5.0
p=$KARB_LIB/proofs/$(sha256sum "$KARB_LIB/versions/karb-v0.2.0" | cut -c1-64)-$(sha256sum "$KARB_LIB/versions/karb-v0.5.0" | cut -c1-64)
sed -i 's/^new .*/new 0000/' "$p"
check "a proof naming other programs is refused" not run rollback beta
check "... and nothing changed" [ "$(link beta)" = "$KARB_LIB/versions/karb-v0.5.0" ]
prove "$KARB_LIB/versions/karb-v0.2.0" "$KARB_LIB/versions/karb-v0.5.0"
check "and back" run rollback beta
# A deploy that fails its smoke, with a proof, goes back and keeps the data.
prove "$KARB_LIB/versions/karb-v0.2.0" "$T/o040.bin"
echo 'order before the deploy' >>"$KARB_STATE/karb/beta/karb.db"
check "deploy that fails its smoke, with a proof" not run deploy beta "$T/o040.bin" v0.4.0 v0.4.0
check "it redeployed the previous version" grep -q 'redeploying the previous version' "$T/out"
check "with a proof: back on v0.2.0, ready" [ "$(link beta)" = "$KARB_LIB/versions/karb-v0.2.0" -a -f "$T/ready/beta" ]
check "with a proof: what the new one wrote stays" grep -q 'migrated by o040' "$KARB_STATE/karb/beta/karb.db"
check "deploy of a good tag" run deploy beta "$T/t020.bin" v0.2.0 v0.2.0

# --- closed until it has passed -------------------------------------------------
# A failure at each step goes back by itself, although the new program changed
# a row as a migration does.
mkbin x-crash v0.6.0 crash
mkbin x-unready v0.6.0 broken
mkbin x-audit v0.6.0 badaudit
mkbin x-open v0.6.0
mkbin x-good v0.6.1
rows() { python3 -I -c 'import sqlite3, sys; print("\n".join(sqlite3.connect(sys.argv[1]).iterdump()))' "$KARB_STATE/karb/beta/karb.db"; }
asbefore() { # asbefore <what failed>
	check "closed, $1: the rows as before the upgrade" [ "$(rows)" = "$before" ]
	check "closed, $1: the old program, up and open" [ "$(link beta)" = "$KARB_LIB/versions/karb-v0.2.0" -a -f "$T/ready/beta" -a ! -e "$KARB_STATE/karb/beta/maintenance" ]
	check "closed, $1: nothing unfinished" [ ! -e "$KARB_LIB/sites/beta.job" -a ! -e "$KARB_LIB/sites/beta.swap" ]
}
realdb "$KARB_STATE/karb/beta/karb.db" 1
before=$(rows)
for x in x-crash:start x-unready:readiness x-audit:smoke x-open:version x-open:letsin; do
	b=${x%:*} step=${x#*:}
	echo change:a_table_nobody_named >"$T/writes-$b"
	want=v0.6.0
	[[ $step != version ]] || want=v0.6.9
	[[ $step != letsin ]] || touch "$T/letsin"
	check "closed, $step: fails" not run deploy beta "$T/$b.bin" "v0.6.0-f.$step" "$want"
	rm -f "${T:?}/letsin" "${T:?}/writes-$b"
	check "closed, $step: it had changed a row" grep -q 'closed to visitors while it is checked' "$T/out"
	case $step in
	start | readiness) reason='not ready' ;;
	smoke | version) reason='its smoke test' ;;
	letsin) reason='it does not turn visitors away' ;;
	esac
	check "closed, $step: says why" grep -qF "failed ($reason)" "$T/out"
	check "closed, $step: nothing more is tried" not grep -q 'redeploying the previous version' "$T/out"
	asbefore "$step"
done
check "closed, smoke: says it rolled back" not run deploy beta "$T/x-audit.bin" v0.6.0-f.again v0.6.0
check "closed, smoke: in words" grep -q 'failed its smoke test and was rolled back' "$T/out"
echo change:a_table_nobody_named >"$T/writes-x-unready"
check "closed, upgrade alone: fails" not run upgrade beta "$T/x-unready.bin" v0.6.0-f.plain
rm -f "${T:?}/writes-x-unready"
check "closed, upgrade alone: rolled back" grep -q 'upgrade failed and was rolled back' "$T/out"
asbefore 'upgrade alone'
echo change:a_table_nobody_named >"$T/writes-x-good"
# Only this run's record counts.
rm -f "${KARB_LIB:?}/sites/beta.previous"
check "closed, a good deploy with a migration" run deploy beta "$T/x-good.bin" v0.6.1 v0.6.1
rm -f "${T:?}/writes-x-good"
check "closed, it passed: open on the new program, its change kept" [ "$(link beta)" = "$KARB_LIB/versions/karb-v0.6.1" -a ! -e "$KARB_STATE/karb/beta/maintenance" -a "$(rows)" != "$before" ]
check "closed, it passed: smoked once, inside" [ "$(grep -c 'smoke: beta ok' "$T/out")" = 1 ]
check "closed, it passed: the way back is recorded" grep -q 'karb-v0.6.1' "$KARB_LIB/sites/beta.previous"
check "back to v0.2.0 for what follows" run rollback beta --with-backup
cp "$T/beta.db.keep" "$KARB_STATE/karb/beta/karb.db"
check "deploy of a good tag, once more" run deploy beta "$T/t020.bin" v0.2.0 v0.2.0

check "alpha untouched by beta's deploys" [ "$(link alpha)" = "$KARB_LIB/versions/karb-v2" ]

# --- suspend and resume (#191) -------------------------------------------------
tree() { find "$KARB_STATE/karb/$1" "$KARB_STATE/karb-backups/$1" -type f -exec cksum {} + | sort; }
check "suspend of an unknown site fails" not run suspend nope
check "suspend of a listed but unprovisioned site fails" not run suspend gamma
check "resume of an unknown site fails" not run resume nope
cp "$KARB_ETC/ctl.env" "$T/ctl.env.keep"
sed -i.bak '/^PAUSED_URL=/d' "$KARB_ETC/ctl.env"
check "suspend without PAUSED_URL is refused" not run suspend beta
check "refused suspend leaves beta running" [ -f "$T/running-beta" ]
echo 'PAUSED_URL=http://example.com/' >>"$KARB_ETC/ctl.env"
check "suspend with a non-loopback PAUSED_URL is refused" not run suspend beta
cp "$T/ctl.env.keep" "$KARB_ETC/ctl.env"
before=$(tree beta)
: >"$T/log"
check "suspend beta" run suspend beta
check "suspend stops and disables the unit" grep -q 'disable --now karb@beta.service' "$T/log"
check "suspended beta is not running" [ ! -f "$T/running-beta" ]
sed -e '/^#/d' -e 's/SITE/beta/g' -e 's/HOST/beta.example/g' -e 's#PAUSED_URL#http://127.0.0.1:18999#g' \
	"$root/deploy/traefik/karb-paused.yml.example" >"$T/want-paused.yml"
check "suspend serves the paused route" diff <(sed 1d "$T/traefik/karb-beta.yml") "$T/want-paused.yml"
check "paused route is still ours" grep -q '^# Generated by karb-ctl' "$T/traefik/karb-beta.yml"
# shellcheck disable=SC2016 # literal backticks in the route
check "paused route keeps the Host() rules" grep -q 'rule: "Host(`beta.example`)"' "$T/traefik/karb-beta.yml"
check "suspend leaves the data dir and backups untouched" [ "$(tree beta)" = "$before" ]
check "suspend leaves the timer alone" not grep -q 'karb-backup@beta.timer' "$T/log"
check "suspend leaves the config" [ -f "$KARB_ETC/beta.toml" ]
check "suspend twice is fine" run suspend beta
check "resume beta" run resume beta
check "resume enables the unit" grep -q 'enable karb@beta.service' "$T/log"
check "resume starts the unit" grep -q 'start karb@beta.service' "$T/log"
check "resumed beta is ready" [ -f "$T/ready/beta" ]
sed -e '/^#/d' -e '/regex:/s/HOST/beta\\\\.example/' -e 's/SITE/beta/g' -e 's/HOST/beta.example/g' -e 's/PORT/18082/g' \
	"$root/deploy/traefik/karb-instance.yml.example" >"$T/want-beta.yml"
check "resume restores the route" diff <(sed 1d "$T/traefik/karb-beta.yml") "$T/want-beta.yml"
check "beta stays on its version" [ "$(link beta)" = "$KARB_LIB/versions/karb-v0.2.0" ]
check "paused page ships, RTL, no foreign asset" grep -q 'dir="rtl"' "$root/deploy/traefik/paused.html"
check "paused page loads nothing from outside" not grep -Eq '(src|href)="(https?:)?//' "$root/deploy/traefik/paused.html"
# A site that does not come back keeps its paused route.
check "suspend alpha" run suspend alpha
mv "$KARB_LIB/sites/alpha" "$T/alpha.link"
ln -s "$T/v3-broken.bin" "$KARB_LIB/sites/alpha"
check "resume of a broken site fails" not run resume alpha
check "a failed resume keeps the paused route" grep -q 'karb-alpha-paused' "$T/traefik/karb-alpha.yml"
rm "$KARB_LIB/sites/alpha"
mv "$T/alpha.link" "$KARB_LIB/sites/alpha"
check "resume alpha" run resume alpha
# The home repository's timers stop and start with the site.
mkdir -p "$KARB_ETC/beta.home"
echo git@example.test:o/r >"$KARB_ETC/beta.home/remote"
: >"$T/log"
check "suspend with a home repository" run suspend beta
check "suspend stops the home timers" grep -q 'disable --now karb-home-commit@beta.timer karb-home-push@beta.timer' "$T/log"
: >"$T/log"
check "resume with a home repository" run resume beta
check "resume starts the commit timer" grep -q 'enable --now karb-home-commit@beta.timer' "$T/log"
check "resume starts the push timer" grep -q 'enable --now karb-home-push@beta.timer' "$T/log"
rm "$KARB_ETC/beta.home/remote"
run suspend beta
: >"$T/log"
check "resume without a remote" run resume beta
check "resume starts the commit timer alone" grep -q 'enable --now karb-home-commit@beta.timer' "$T/log"
check "resume starts no push without a remote" not grep -q 'karb-home-push@beta.timer' "$T/log"
touch "$KARB_ETC/beta.home/off"
run suspend beta
: >"$T/log"
check "resume of a switched-off home" run resume beta
check "resume leaves a switched-off home off" not grep -q 'enable --now karb-home' "$T/log"
rm -rf "$KARB_ETC/beta.home"
run suspend beta
: >"$T/log"
check "resume without a home repository" run resume beta
check "resume touches no home timer without one" not grep -q 'karb-home' "$T/log"

# --- pack-apply: the pack and the vars file, as the site's user (#191) ------------
mkdir -p "$T/packs/pro"
printf 'business_name=Q\n' >"$T/vars"
chmod 0600 "$T/vars"
: >"$T/log"
check "pack-apply with vars" run pack-apply beta "$T/packs/pro" "$T/vars"
check "pack-apply runs as the site's user" grep -q 'systemd-run .*User=karb-beta ' "$T/log"
check "pack-apply loads the vars file as a credential" grep -q 'systemd-run .*-p LoadCredential=vars:.*/vars ' "$T/log"
check "pack-apply passes the credential path, not the file" grep -Eq "^karb t020 pack apply --config .*/beta/config --pack $T/packs/pro --vars .*/beta/vars$" "$T/out"
check "the site's user sees the vars" grep -qx 'business_name=Q' "$T/out"
check "pack-apply without vars" run pack-apply beta "$T/packs/pro"
check "no vars flag without a vars file" grep -Eq "^karb t020 pack apply --config .*/beta/config --pack $T/packs/pro$" "$T/out"
check "pack-apply refuses a missing vars file" not run pack-apply beta "$T/packs/pro" "$T/none"
check "pack-apply refuses an unprovisioned site" not run pack-apply gamma "$T/packs/pro"
# A look goes to the pack as its direction; `-` stands for no vars file.
check "pack-apply with vars and a look" run pack-apply beta "$T/packs/pro" "$T/vars" calm
check "the look is the pack's direction, the vars still a credential" grep -Eq "^karb t020 pack apply --config .*/beta/config --pack $T/packs/pro --direction calm --vars .*/beta/vars$" "$T/out"
check "pack-apply with a look and no vars" run pack-apply beta "$T/packs/pro" - calm
check "a look without a vars flag" grep -Eq "^karb t020 pack apply --config .*/beta/config --pack $T/packs/pro --direction calm$" "$T/out"
check "pack-apply refuses a look that is not an id" not run pack-apply beta "$T/packs/pro" "$T/vars" 'Calm look'
check "pack-apply takes sample data from a release that has no --demo" run pack-apply beta "$T/packs/pro" - - sample
check "that release is applied without it" grep -Eq "^karb t020 pack apply --config .*/beta/config --pack $T/packs/pro$" "$T/out"
check "pack-apply takes colours from a release that cannot set them" run pack-apply beta "$T/packs/pro" - - 'primary=#112233'
check "pack-apply refuses a colour that is not one" not run pack-apply beta "$T/packs/pro" - - 'primary=red'
check "pack-apply refuses a fifth argument that is not sample" not run pack-apply beta "$T/packs/pro" "$T/vars" calm extra
# A release that knows the flags gets all of them.
printf 'chi chi.example 18096\n' >>"$KARB_ETC/instances"
check "provision a site on a release with the demo flags" run provision chi "$T/t050.bin" v0.5.0
check "pack-apply with sample data and both colours" run pack-apply chi "$T/packs/pro" - calm sample 'primary=#112233' 'accent=#aabbcc'
check "--demo and both colours reach the release" grep -Eq "^karb t050 pack apply --config .*/chi/config --pack $T/packs/pro --direction calm --demo --primary[ =]#112233 --accent[ =]#aabbcc$|^karb t050 pack apply --config .*/chi/config --pack $T/packs/pro --direction calm --demo primary=#112233 accent=#aabbcc$" "$T/out"
# A client's site: the runner passes no `sample`, so no --demo, even on a
# release that has it.
: >"$T/out"
check "pack-apply without sample on a release with --demo" run pack-apply chi "$T/packs/pro" - calm 'primary=#112233'
check "no sample data is asked for" not grep -q -- '--demo' "$T/out"
check "the pack itself was applied" grep -q "^karb t050 pack apply " "$T/out"
check "pack-flags: a release that knows both" run pack-flags "$T/t050.bin"
check "both are named" [ "$(cat "$T/out")" = "$(printf 'demo\ncolours')" ]
check "pack-flags: an older release" run pack-flags "$T/t020.bin"
check "nothing is named" [ -z "$(cat "$T/out")" ]
check "pack-flags refuses a missing binary" not run pack-flags "$T/none.bin"
# pack-looks: what the pack offers, read by a throwaway user, no site needed.
: >"$T/log"
echo '{}' >"$T/packs/pro/pack.json"
check "pack-looks lists the pack's looks" run pack-looks "$T/t020.bin" "$T/packs/pro"
check "one id a line, default first" [ "$(cat "$T/out")" = "$(printf 'default\ncalm')" ]
check "the pack was read without privileges" grep -q 'systemd-run .*DynamicUser=yes .*t020.bin pack directions --pack ' "$T/log"
check "no site's user or config was used" not grep -q 'User=karb-\|LoadCredential' "$T/log"
check "pack-looks refuses a directory that holds no pack" not run pack-looks "$T/t020.bin" "$T/packs/none"
check "pack-looks refuses a missing binary" not run pack-looks "$T/none.bin" "$T/packs/pro"
# The pack switches modules, read at boot (#366): a running site restarts.
: >"$T/log"
check "pack-apply on a running site" run pack-apply beta "$T/packs/pro"
check "pack-apply restarts the running site" grep -q 'restart karb@beta.service' "$T/log"
check "the restarted site is ready" [ -f "$T/ready/beta" ]

# --- set-host: a site on its own domain (#579) -----------------------------------
inv() { awk -v s="$1" '$1 == s { print $2 }' "$KARB_ETC/instances"; }
mode_of() { stat -c %a "$1" 2>/dev/null || stat -f %Lp "$1"; }
printf 'sigma sigma.example 18093\ntau tau.example 18094\n' >>"$KARB_ETC/instances"
check "set-host: provision sigma" run provision sigma "$T/v1.bin" v1
check "set-host: provision tau" run provision tau "$T/v1.bin" v1
printf 'extra_key = "keep me"\n' >>"$KARB_ETC/sigma.toml"
cfg_before=$(cat "$KARB_ETC/sigma.toml")
inv_other_before=$(grep -v '^sigma ' "$KARB_ETC/instances")
check "set-host: provisioned route has the default priority" grep -q 'priority: 1000' "$T/traefik/karb-sigma.yml"
check "set-host: unknown site refused" not run set-host nosuch new.example
check "set-host: unknown site says so" grep -q 'not in' "$T/out"
before=$(cksum "$KARB_ETC/instances" "$KARB_ETC/sigma.toml" "$T/traefik/karb-sigma.yml")
check "set-host --dry-run" run set-host sigma dry.example --dry-run
check "set-host --dry-run changes nothing" [ "$(cksum "$KARB_ETC/instances" "$KARB_ETC/sigma.toml" "$T/traefik/karb-sigma.yml")" = "$before" ]
check "set-host: usage without a host" not run set-host sigma
for h in Gamma.Example https://new.example new.example:8443 new.example/path 203.0.113.9 '' localhost -new.example new..example www.new.example 'new example'; do
	check "set-host: bad host '$h' refused" not run set-host sigma "$h"
done
check "set-host: bad hosts changed nothing" [ "$(inv sigma)" = sigma.example ]
check "set-host: host of another site refused" not run set-host sigma tau.example
check "set-host: says it is in use" grep -q 'already used by another site' "$T/out"
check "set-host: www of another site refused" not run set-host sigma www.tau.example
check "set-host: unknown flag refused" not run set-host sigma new.example --bogus
check "set-host: inventory untouched by refusals" [ "$(inv sigma)" = sigma.example ]

: >"$T/log"
check "set-host: happy path" run set-host sigma sigma.ir
check "set-host: inventory moved" [ "$(inv sigma)" = sigma.ir ]
check "set-host: other inventory lines untouched" [ "$(grep -v '^sigma ' "$KARB_ETC/instances")" = "$inv_other_before" ]
check "set-host: base_url rewritten" grep -qx 'base_url = "https://sigma.ir/"' "$KARB_ETC/sigma.toml"
check "set-host: other config keys untouched" [ "$(grep -v '^base_url' "$KARB_ETC/sigma.toml")" = "$(grep -v '^base_url' <<<"$cfg_before")" ]
check "set-host: config mode stays 0600" [ "$(mode_of "$KARB_ETC/sigma.toml")" = 600 ]
check "set-host: route is still ours" [ "$(head -1 "$T/traefik/karb-sigma.yml" | cut -c1-23)" = '# Generated by karb-ctl' ]
check "set-host: exact Host() rules for the apex" grep -q 'rule: "Host(`sigma.ir`)"' "$T/traefik/karb-sigma.yml"
check "set-host: exact Host() rules for www" grep -q 'rule: "Host(`www.sigma.ir`)"' "$T/traefik/karb-sigma.yml"
check "set-host: priority 1002" [ "$(grep -c 'priority: 1002' "$T/traefik/karb-sigma.yml")" = 2 ]
check "set-host: www redirects permanently to the apex" grep -q 'replacement: "https://sigma.ir/${1}"' "$T/traefik/karb-sigma.yml"
check "set-host: same service and port" grep -q 'url: "http://127.0.0.1:18093"' "$T/traefik/karb-sigma.yml"
oldr=$T/traefik/karb-sigma-oldhost.yml
check "set-host: old address still served, ours" [ "$(head -1 "$oldr" | cut -c1-23)" = '# Generated by karb-ctl' ]
check "set-host: old host rule" grep -q 'rule: "Host(`sigma.example`)"' "$oldr"
check "set-host: old www rule" grep -q 'rule: "Host(`www.sigma.example`)"' "$oldr"
check "set-host: old address is served, not redirected yet" grep -q 'service: karb-sigma$' "$oldr"
check "set-host: no redirect before it is asked for" not grep -q redirectRegex "$oldr"
check "set-host: redirect of another name refused" not run set-host sigma other.example --redirect-old
check "set-host: --redirect-old on the new name" run set-host sigma sigma.ir --redirect-old
check "set-host: old host redirects to the new host" grep -q 'replacement: "https://sigma.ir/${2}"' "$oldr"
check "set-host: the redirect is temporary" grep -q 'permanent: false' "$oldr"
check "set-host: old redirect regex escapes the dots" grep -qF 'sigma\\.example' "$oldr"
check "set-host: unit restarted" grep -q 'restart karb@sigma.service' "$T/log"
check "set-host: smoke ran on the new host" grep -q 'curl .*Host: sigma.example\|curl .*127.0.0.1:18093/' "$T/log"
check "set-host: sigma ready" [ -f "$T/ready/sigma" ]
check "set-host: other site not restarted" not grep -q 'restart karb@tau' "$T/log"
check "set-host: prints the DNS records" grep -q 'sigma.ir      A' "$T/out"
check "set-host: prints www record" grep -q 'www.sigma.ir  A' "$T/out"
check "set-host: mentions HTTP-01" grep -q 'HTTP-01' "$T/out"
check "set-host: placeholder address without KARB_PUBLIC_IPV4" grep -q "this host's public IPv4" "$T/out"
check "set-host: no stray temp files" [ -z "$(find "$KARB_ETC" "$T/traefik" -name '*.tmp')" ]
# Idempotent
cp "$KARB_ETC/instances" "$T/inv.snap"; : >"$T/log"
check "set-host: same host again succeeds" run set-host sigma sigma.ir
check "set-host: same host says nothing to do" grep -q 'nothing to do' "$T/out"
check "set-host: same host changes nothing" cmp -s "$KARB_ETC/instances" "$T/inv.snap"
check "set-host: same host does not restart" not grep -q restart "$T/log"
# resume/suspend keep priority 1002 and the new host
check "set-host: suspend keeps the new host and priority" run suspend sigma
check "set-host: paused route priority 1002" grep -q 'priority: 1002' "$T/traefik/karb-sigma.yml"
check "set-host: resume" run resume sigma
check "set-host: resume keeps priority 1002" grep -q 'priority: 1002' "$T/traefik/karb-sigma.yml"
check "set-host: resume uses the new host" grep -q 'Host(`sigma.ir`)' "$T/traefik/karb-sigma.yml"
# KARB_PUBLIC_IPV4 is printed when set and sane
check "set-host: move again, with a public address" env KARB_PUBLIC_IPV4=198.51.100.7 bash "$ctl" set-host sigma sigma.com >"$T/out" 2>&1
check "set-host: prints the given address" grep -q 'sigma.com      A  198.51.100.7' "$T/out"
check "set-host: the old file follows the newest move" grep -q 'Host(`sigma.ir`)' "$oldr"
# While both are served, a paused site's old address still leads to it.
check "set-host: suspend with both served" run suspend sigma
check "set-host: paused before the certificate, the old address shows the paused page" grep -q 'service: karb-sigma-paused' "$oldr"
check "set-host: and is not sent to the name without one" not grep -q redirectRegex "$oldr"
check "set-host: resume with both served" run resume sigma
check "set-host: resumed, both served again" grep -q 'service: karb-sigma$' "$oldr"

# Rollback after a failed restart
snap() { cp -p "$KARB_ETC/instances" "$T/s-inv"; cp -p "$KARB_ETC/sigma.toml" "$T/s-cfg"; cp -p "$T/traefik/karb-sigma.yml" "$T/s-route"; cp -p "$oldr" "$T/s-old"; }
same() { cmp -s "$KARB_ETC/instances" "$T/s-inv" && cmp -s "$KARB_ETC/sigma.toml" "$T/s-cfg" && cmp -s "$T/traefik/karb-sigma.yml" "$T/s-route" && cmp -s "$oldr" "$T/s-old"; }
snap
touch "$T/failrestart"
check "set-host: failed restart exits non-zero" not run set-host sigma later.example
check "set-host: failed restart says rolled back" grep -q 'rolled back' "$T/out"
check "set-host: failed restart restores everything" same
check "set-host: failed restart leaves the site ready on the old values" [ -f "$T/ready/sigma" ]
check "set-host: failed restart leaves no temp files" [ -z "$(find "$KARB_ETC" "$T/traefik" -name '*.tmp')" ]
touch "$T/unreadyonce"
check "set-host: failed readiness exits non-zero" not run set-host sigma later.example
check "set-host: failed readiness restores everything" same
check "set-host: failed readiness restarts on the old values" [ -f "$T/ready/sigma" ]
check "set-host: config mode survives the rollback" [ "$(mode_of "$KARB_ETC/sigma.toml")" = 600 ]
check "set-host: after rollback a retry works" run set-host sigma later.example
check "set-host: retry moved the inventory" [ "$(inv sigma)" = later.example ]

# Killed in the middle (SIGKILL at the restart): the next run puts back what it
# found, does the move again and only then calls it done.
snap
touch "$T/killonrestart"
check "set-host: a killed run does not succeed" not run set-host sigma killed.example
check "set-host: run again after a kill succeeds" run set-host sigma killed.example
check "set-host: after a kill it is not 'nothing to do'" not grep -q 'nothing to do' "$T/out"
check "set-host: after a kill the site is restarted and ready" [ -f "$T/ready/sigma" ]
check "set-host: after a kill the inventory is the new one" [ "$(inv sigma)" = killed.example ]
check "set-host: after a kill the old address is still served" grep -q 'Host(`later.example`)' "$oldr"
snap
touch "$T/killonrestart"
run set-host sigma killed2.example || true
touch "$T/failnext" # the first restart is the one that restores
check "set-host: after a kill, a failing rerun rolls back" not run set-host sigma killed2.example
check "set-host: back to what was there before the kill" same
# Never restarted and not ready, with every file already new: not 'connected'.
rm -f "$T/ready/sigma"; : >"$T/log"
check "set-host: same host, site not ready, is redone" run set-host sigma killed.example
check "set-host: it was restarted" grep -q 'restart karb@sigma.service' "$T/log"
# A rollback that does not come ready has its own exit code.
printf '#!/usr/bin/env bash\nexit 1\n' >"$T/bin/systemctl-norestart"
printf '#!/usr/bin/env bash\ncase $1 in restart) rm -f "%s/ready/sigma"; exit 1 ;; is-active) echo active ;; esac\n' "$T" >"$T/bin/systemctl-norestart"
chmod +x "$T/bin/systemctl-norestart"
rc=0; env SYSTEMCTL="$T/bin/systemctl-norestart" bash "$ctl" set-host sigma never.example >"$T/out" 2>&1 || rc=$?
check "set-host: an unrestored site exits 3" [ "$rc" = 3 ]
touch "$T/ready/sigma"
# Another route that is not ours holds the name.
printf 'http:\n  routers:\n    x:\n      rule: "Host(`held.example`)"\n' >"$T/traefik/other.yml"
check "set-host: a name another route holds is refused" not run set-host sigma held.example
check "set-host: and says so" grep -q 'already routed' "$T/out"
rm -f "$T/traefik/other.yml"
# Busy: a different exit code, nothing changed.
if command -v flock >/dev/null; then
	( exec 9>"$KARB_LIB/.lock"; flock 9; sleep 3 ) & holder=$!
	sleep 0.5
	rc=0; run set-host sigma busy.example || rc=$?
	check "set-host: busy exits 75" [ "$rc" = 75 ]
	wait "$holder"
fi
run set-host sigma later.example

# A killed move is a record of one site: what happened to other sites since
# stays, and a command on this site settles it first.
printf 'rho rho.example 18098\n' >>"$KARB_ETC/instances"
touch "$T/killonrestart"
run set-host sigma between.example || true
check "set-host: between: another site is provisioned" run provision rho "$T/v1.bin" v1
printf 'psi psi.example 18097\n' >>"$KARB_ETC/instances"
check "set-host: between: a second one" run provision psi "$T/v1.bin" v1
check "set-host: between: and one is suspended" run suspend rho
check "set-host: the killed move is run again" run set-host sigma between.example
check "set-host: a site added in between is still in the inventory" [ "$(inv psi)" = psi.example ]
check "set-host: a site suspended in between stays paused" grep -q 'paused' "$T/traefik/karb-rho.yml"
touch "$T/killonrestart"
run set-host sigma halfway.example || true
check "set-host: suspend settles a killed move first" run suspend sigma
check "set-host: the address is the one before it" [ "$(inv sigma)" = between.example ]
check "set-host: and the site is paused" grep -q 'paused' "$T/traefik/karb-sigma.yml"
check "set-host: resume after it" run resume sigma
check "set-host: resumed on the address before" grep -q 'Host(`between.example`)' "$T/traefik/karb-sigma.yml"
check "set-host: nothing is left pending" [ ! -e "$KARB_LIB/set-host/sigma" ]
# A record is for the site it was written for. Removed by hand, or made again on
# another port, it is dropped and nothing is put back.
pending=$KARB_LIB/set-host/sigma
touch "$T/killonrestart"
run set-host sigma gone.example || true
cp "$KARB_ETC/instances" "$T/inst.keep"
sed -i '/^sigma /d' "$KARB_ETC/instances"
cp "$KARB_ETC/instances" "$T/inst.without"
cp "$KARB_ETC/sigma.toml" "$T/cfg.half"
run suspend sigma || true
check "set-host: a site gone from the inventory drops the record" [ ! -e "$pending" ]
check "set-host: and writes nothing for it" cmp -s "$KARB_ETC/instances" "$T/inst.without"
check "set-host: nor its config" cmp -s "$KARB_ETC/sigma.toml" "$T/cfg.half"
cp "$T/inst.keep" "$KARB_ETC/instances"
run set-host sigma later.example
touch "$T/killonrestart"
run set-host sigma again.example || true
sed -i 's/^sigma .*/sigma fresh.example 18071/' "$KARB_ETC/instances"
run suspend sigma || true
check "set-host: a site made again on another port drops the record" [ ! -e "$pending" ]
check "set-host: and its new line is kept" grep -qx 'sigma fresh.example 18071' "$KARB_ETC/instances"
cp "$T/inst.keep" "$KARB_ETC/instances"
run resume sigma
run set-host sigma later.example
check "set-host: no half record is left" not compgen -G "$KARB_LIB/set-host/*"

touch "$T/killonrestart"
run set-host sigma beforeup.example || true
run upgrade-release sigma v9.9.9 || true
check "set-host: upgrade-release settles a killed move first" [ ! -e "$KARB_LIB/set-host/sigma" ]
check "set-host: upgrade-release: the address is the one before it" [ "$(inv sigma)" = later.example ]

# Other ways a route file names a host.
for rule in 'Host(`a.example`, `held.example`)' 'Host("held.example")' 'Host( `www.held.example` )' 'Host(`HELD.example`) && PathPrefix(`/x`)'; do
	printf "http:\n  routers:\n    x:\n      rule: '%s'\n" "$rule" >"$T/traefik/other.yml"
	check "set-host: held by $rule" not run set-host sigma held.example
done
printf 'http:\n  routers:\n    x:\n      rule: "Host(`notheld.example`)"\n' >"$T/traefik/other.yml"
check "set-host: a longer name is another name" run set-host sigma held.example
rm -f "$T/traefik/other.yml"
run set-host sigma later.example

# --drop-old removes the redirect instead of writing one
check "set-host: --drop-old" run set-host sigma final.example --drop-old
check "set-host: --drop-old removes the old redirect" [ ! -e "$oldr" ]
check "set-host: --drop-old still moves the site" [ "$(inv sigma)" = final.example ]
check "set-host: --drop-old new route" grep -q 'Host(`final.example`)' "$T/traefik/karb-sigma.yml"
check "set-host: --drop-old says the old host is unrouted" grep -q 'no longer routed' "$T/out"
# A route file not written by karb-ctl is never touched
printf 'http: {}\n' >"$T/traefik/karb-tau.yml"
check "set-host: a foreign route file is refused" not run set-host tau tau.ir
check "set-host: refusal changed nothing" [ "$(inv tau)" = tau.example ]
# A suspended site is refused
rm -f "$T/traefik/karb-tau.yml"; run provision tau "$T/v1.bin" v1 || true
run suspend tau
check "set-host: a suspended site is refused" not run set-host tau tau.ir
check "set-host: suspended refusal says resume" grep -q 'resume' "$T/out"

# --- a backup carries the files (storage, engine, themes, apps) ------------------
# Its own site, so that nothing above or below depends on it.
printf 'phi phi.example 18095\n' >>"$KARB_ETC/instances"
check "files: provision phi" run provision phi "$T/v1.bin" v1
D=$KARB_STATE/karb/phi B=$KARB_STATE/karb-backups/phi
check "backup unit archives the files after the database" [ "$(grep '^ExecStart=' "$SYSTEMD_DIR/karb-backup@.service" | sed -n 2p)" = 'ExecStart=/usr/local/sbin/karb-ctl backup-files /var/lib/karb/%i /var/lib/karb-backups/%i' ]
check "backup unit names its failure alert" grep -qx 'OnFailure=karb-backup-alert@%i.service' "$SYSTEMD_DIR/karb-backup@.service"
mkdir -p "$D/storage/objects/o" "$D/storage/uploads/u1" "$D/storage/tmp" "$D/engine/agents" "$D/themes/active" "$D/apps/cad"
printf 'PICTURE\n' >"$D/storage/objects/o/picture one"
printf 'key\n' >"$D/storage/signing.key"
chmod 0600 "$D/storage/signing.key"
echo part >"$D/storage/uploads/u1/1"
echo joined >"$D/storage/tmp/u1"
echo half >"$D/storage/objects/o/x.tmp"
echo budget >"$D/engine/agents/drafter.toml"
echo theme >"$D/themes/active/home.html"
echo app >"$D/apps/cad/index.html"
mkdir -p "$D/brand" && echo 'name = "Partner"' >"$D/brand/brand.toml"
ln -s /etc/hostname "$D/apps/cad/outside"
backup_of() { run backup phi && tail -1 "$T/out"; }
arch() { echo "${1%.db}.files.tar"; }
listed() { tar -tf "$(arch "$1")" | grep -x "$2" >/dev/null; }
inode() { stat -c %i "$1" 2>/dev/null || stat -f %i "$1"; }
set1=$(backup_of)
check "files: the archive is beside the database copy" [ -f "$(arch "$set1")" ]
check "files: the archive is 0600" [ "$(mode_of "$(arch "$set1")")" = 600 ]
for f in 'storage/objects/o/picture one' storage/signing.key engine/agents/drafter.toml themes/active/home.html apps/cad/index.html brand/brand.toml; do
	check "files: carries $f" listed "$set1" "$f"
done
check "files: leaves out unfinished uploads and links" not grep -Eq 'uploads/|storage/tmp|x\.tmp|outside' <(tar -tf "$(arch "$set1")")
check "files: nothing half-written is left" [ -z "$(find "$B" -name '.karb-*')" ]
check "files: a link is reported" run backup-files "$D" "$B"
check "files: says it is not carried" grep -q 'links under .* not carried' "$T/out"
check "files: status" run status phi
check "files: the newest backup is still the database" grep -qE "$(basename "$set1") +[0-9-]{10}\$" "$T/out"
set2=$(backup_of)
check "files: unchanged files are stored once" [ "$(inode "$(arch "$set1")")" = "$(inode "$(arch "$set2")")" ]
echo more >"$D/storage/objects/o/second"
set3=$(backup_of)
check "files: changed files get their own archive" [ "$(inode "$(arch "$set2")")" != "$(inode "$(arch "$set3")")" ]
check "files: and the earlier archive is as it was" not listed "$set2" storage/objects/o/second
rm "$set1"
check "files: backup after a database copy is rotated away" run backup phi
check "files: its archive goes too" [ ! -e "$(arch "$set1")" ]
check "files: the others stay" [ -f "$(arch "$set2")" ]

# A short disk, and an archiver that dies: the database is saved, no archive
# appears, and it is reported.
printf '#!/usr/bin/env bash\necho "Filesystem 1024-blocks Used Available Capacity Mounted"\necho "x 100 99 1 99%% /"\n' >"$T/bin/df-full"
printf '#!/usr/bin/env bash\n[[ $1 == -cf ]] || exec tar "$@"\necho half >"$2"; exit 2\n' >"$T/bin/tar-dies"
chmod +x "$T/bin/df-full" "$T/bin/tar-dies"
count() { find "$B" -name "$1" | wc -l | tr -d ' '; }
for broken in "DF=$T/bin/df-full" "TAR=$T/bin/tar-dies" "FILES_RESERVE_KB=999999999999"; do
	dbs=$(count 'karb-*.db') tars=$(count 'karb-*.files.tar')
	rc=0
	env "$broken" bash "$ctl" backup phi >"$T/out" 2>&1 || rc=$?
	check "${broken%%=*}: backup exits 7, database saved" [ "$rc" = 7 ]
	check "${broken%%=*}: says the files are not in it" grep -q 'NOT in this backup' "$T/out"
	check "${broken%%=*}: the database copy landed" [ "$(count 'karb-*.db')" = $((dbs + 1)) ]
	check "${broken%%=*}: no archive, whole or half" [ "$(count 'karb-*.files.tar')" = "$tars" -a -z "$(find "$B" -name '.karb-*')" ]
done
# No database copy at all is not the same answer.
cp "$D/karb.db" "$T/phi.db" && echo broken >"$D/karb.db"
rc=0
run backup phi || rc=$?
check "failed database copy: backup exits 1, not 7" [ "$rc" = 1 ]
cp "$T/phi.db" "$D/karb.db"
check "short disk: an upgrade still goes on" env "DF=$T/bin/df-full" bash "$ctl" upgrade phi "$T/v2.bin" v2 >"$T/out" 2>&1
echo after-upgrade >"$D/storage/objects/o/after-upgrade"
check "rollback: works" run rollback phi --with-backup
check "rollback: leaves newer files where they are" [ -f "$D/storage/objects/o/after-upgrade" ]
check "rollback: says so" grep -q 'files in .* stay as they are' "$T/out"
rm "$D/storage/objects/o/after-upgrade"

# --- upgrade-release: the unattended upgrade -----------------------------------
export BACKUP_WAIT=5
mkbin r100 v1.0.0
mkbin r110 v1.1.0
mkbin r120 v1.2.0 broken
mkbin r130 v1.3.0 badaudit
mkbin r140 v1.4.0
mkbin r160 v1.6.0 nomaint
printf 'rel rel.example 18090\n' >>"$KARB_ETC/instances"
cp "$KARB_ETC/ctl.env" "$T/ctl.env.rel"
check "release: provision rel" run provision rel "$T/r100.bin" v1.0.0-f.leads
for v in 110:v1.1.0 120:v1.2.0 130:v1.3.0 140:v1.4.0; do
	cp "$T/r${v%%:*}.bin" "$KARB_LIB/versions/karb-${v#*:}-f.leads"
done
cp "$T/r140.bin" "$KARB_LIB/versions/karb-v1.5.0-f.leads.shop"
cp "$T/r160.bin" "$KARB_LIB/versions/karb-v1.6.0-f.leads"
R=$KARB_STATE/karb/rel
mkdir -p "$R/storage"
echo file >"$R/storage/a"
job=$KARB_LIB/sites/rel.job
# rel_is <version>: the link, and the site is up
rel_is() { [[ $(link rel) == "$KARB_LIB/versions/karb-$1-f.leads" && -f $T/ready/rel ]]; }
# ends <code> <args...>
ends() { local want=$1 rc=0; shift; run "$@" || rc=$?; [[ $rc == "$want" ]]; }
untouched() { rel_is "$1" && [[ ! -e $job ]] && ! grep -q 'stop karb@rel' "$T/log"; }

: >"$T/log"
check "release: upgraded, exit 0" ends 0 upgrade-release rel v1.1.0
check "release: same feature set" rel_is v1.1.0
check "release: fresh backup with files" grep -q 'karb-backup@rel' "$T/log"
check "release: stop, then backup, then start" awk '/stop karb@rel/ { a = NR } /start karb-backup@rel/ { b = NR } /start karb@rel/ { c = NR } END { exit !(a && a < b && b < c) }' "$T/log"
check "release: job closed" [ ! -e "$job" ]
mm=$R/maintenance
check "release: opened" [ ! -e "$mm" ]
check "release: the recovery unit ran and did not hang" grep -qx 'prestart rel 0' "$T/log"
check "release: ... and left the run alone" not grep -q 'maintenance ended' "$T/prestart"
check "release: the smoke test sent the value" [ -s "$T/values" ]
check "release: ... 64 random characters" grep -qxE '[0-9a-f]{64}' <(head -1 "$T/values")
check "release: ... file for root and the site's user only" [ "$(sort -u "$T/modes")" = 600 ]
check "release: ... never printed or logged" not grep -qF "$(head -1 "$T/values")" "$T/out" "$T/log" "$T/prestart"

# Visitors: none can write from the backup until the site is opened again, and
# whatever they wrote is in the live database, after success and after failure.
# closed_from_backup <end|start: the last start, after which it may be open>
closed_from_backup() {
	awk -v last="$1" '/start karb-backup@rel/ { b = NR } /start karb@rel/ { s = NR }
		/visitor wrote/ { w[NR] = 1 } /visitor refused/ { if (b) r++ }
		END { to = last == "end" ? NR + 1 : s; for (n in w) if (b && n + 0 > b && n + 0 < to) exit 1; exit !(b && r) }' "$T/log"
}
nothing_lost() {
	local v
	[[ -s $T/visitors ]] || return 1
	while IFS= read -r v; do
		grep -qx "$v" "$R/karb.db" || return 1
	done <"$T/visitors"
}
: >"$T/visitors"
: >"$T/log"
check "visitors: upgrade" ends 0 upgrade-release rel v1.4.0
check "visitors: wrote before the stop" grep -q 'visitor wrote' "$T/log"
check "visitors: none from the backup to the opening" closed_from_backup end
check "visitors: nothing lost" nothing_lost
ln -sfn "$KARB_LIB/versions/karb-v1.1.0-f.leads" "$KARB_LIB/sites/rel"
for broken in v1.2.0 v1.3.0; do
	: >"$T/log"
	check "visitors: $broken fails" ends 20 upgrade-release rel "$broken"
	check "visitors: ... none until the previous version is back" closed_from_backup start
	check "visitors: ... write again afterwards" awk '/start karb@rel/ { s = NR } /visitor wrote/ { w = NR } END { exit !(w > s) }' "$T/log"
	check "visitors: ... nothing lost" nothing_lost
done
rm "$T/visitors"
: >"$T/log"
check "release: a release without maintenance mode refused" ends 22 upgrade-release rel v1.6.0
check "release: ... says so" grep -q 'no maintenance mode' "$T/out"
check "release: ... untouched" untouched v1.1.0
cp "$SYSTEMD_DIR/karb@.service" "$T/unit.installed"
sed -i '/karb-recover@/d' "$SYSTEMD_DIR/karb@.service" "$KARB_LIB/units/karb@.service"
check "release: a site unit that does not pull in the recovery refuses" ends 22 upgrade-release rel v1.4.0
check "release: ... untouched" untouched v1.1.0
cp "$T/unit.installed" "$SYSTEMD_DIR/karb@.service"
cp "$T/unit.installed" "$KARB_LIB/units/karb@.service"
mv "$SYSTEMD_DIR/karb-recover@.service" "$T/recover.installed"
mv "$KARB_LIB/units/karb-recover@.service" "$T/recover.staged"
check "release: no recovery unit refuses" ends 22 upgrade-release rel v1.4.0
check "release: ... untouched" untouched v1.1.0
mv "$T/recover.installed" "$SYSTEMD_DIR/karb-recover@.service"
mv "$T/recover.staged" "$KARB_LIB/units/karb-recover@.service"
: >"$T/log"
check "release: already on it, exit 0" ends 0 upgrade-release rel v1.1.0
check "release: ... untouched" untouched v1.1.0
check "release: older refused" ends 22 upgrade-release rel v1.0.0
check "release: not installed refused" ends 22 upgrade-release rel v9.0.0
check "release: not with that feature set refused" ends 22 upgrade-release rel v1.5.0
check "release: ... says so" grep -q 'feature set' "$T/out"
check "release: a path is not a version" ends 22 upgrade-release rel "$T/r140.bin"
check "release: unknown site refused" ends 22 upgrade-release nope v1.4.0
check "release: refusals touched nothing" untouched v1.1.0

before=$(db rel)
check "release: not ready, rolled back, exit 20" ends 20 upgrade-release rel v1.2.0
check "release: ... previous version up" rel_is v1.1.0
check "release: ... database back" [ "$(db rel)" = "$(printf '%s\nmigrated by r110' "$before")" ]
check "release: ... job closed" [ ! -e "$job" ]
check "release: smoke failure, exit 20" ends 20 upgrade-release rel v1.3.0
check "release: ... previous version up" rel_is v1.1.0

# Both the new and the previous version fail to come up.
cp "$KARB_LIB/versions/karb-v1.1.0-f.leads" "$T/r110.keep"
sed -i 's/ mode=$/ mode=/; s/\[\[ $mode == broken\* \]\] || touch/[[ $mode == broken* || -f $STUB\/allbroken ]] || touch/' "$KARB_LIB/versions/karb-v1.1.0-f.leads"
touch "$T/allbroken"
check "release: rollback failed, exit 21" ends 21 upgrade-release rel v1.2.0
check "release: ... job kept" grep -qx restored "$job"
check "release: a pending job blocks a manual upgrade" not run upgrade rel "$T/r140.bin" v1.4.0-f.leads
check "release: ... and pack-apply" not run pack-apply rel dental
rm "$T/allbroken"
cp "$T/r110.keep" "$KARB_LIB/versions/karb-v1.1.0-f.leads"
echo "written meanwhile" >>"$R/karb.db"
check "recover: the previous version starts, exit 20" ends 20 upgrade-recover rel
check "recover: ... the database is not replaced again" grep -q 'written meanwhile' "$R/karb.db"
check "recover: nothing left" ends 0 upgrade-recover rel

# Database-only backup, and no database copy at all.
: >"$T/log"
rc=0
env "DF=$T/bin/df-full" bash "$ctl" upgrade-release rel v1.4.0 >"$T/out" 2>&1 || rc=$?
check "release: database-only backup refuses the upgrade" [ "$rc" = 20 ]
check "release: ... still up on the old version" rel_is v1.1.0

# A running backup is waited for, then a fresh one taken.
cp "$T/bin/systemctl" "$T/bin/systemctl.real"
cat >"$T/bin/systemctl" <<'EOF'
#!/usr/bin/env bash
if [[ $1 == is-active && ${2:-} == karb-backup@* && -s $STUB/busy ]]; then
	n=$(<"$STUB/busy")
	echo "busy $n" >>"$STUB/log"
	if ((n > 1)); then echo $((n - 1)) >"$STUB/busy"; else : >"$STUB/busy"; fi
	echo activating
	exit 3
fi
if [[ $1 == is-enabled && -f $STUB/disabled ]]; then echo disabled; exit 1; fi
exec "$STUB/bin/systemctl.real" "$@"
EOF
echo 99 >"$T/busy"
: >"$T/log"
check "release: a backup that never ends refuses" ends 22 upgrade-release rel v1.4.0
check "release: ... untouched" untouched v1.1.0
echo 3 >"$T/busy"
: >"$T/log"
check "release: waits for a running backup" ends 0 upgrade-release rel v1.4.0
check "release: ... then takes its own" awk '/^busy 1$/ { a = NR } /start karb-backup@rel/ { b = NR } END { exit !(a && a < b) }' "$T/log"

# Suspended, stopped, new unit files, the lock.
ln -sfn "$KARB_LIB/versions/karb-v1.1.0-f.leads" "$KARB_LIB/sites/rel"
: >"$T/log"
touch "$T/disabled"
check "release: a disabled unit refuses" ends 22 upgrade-release rel v1.4.0
rm "$T/disabled"
check "release: suspend rel" run suspend rel
: >"$T/log"
check "release: a suspended site is refused" ends 22 upgrade-release rel v1.4.0
check "release: ... and never started" not grep -q 'start karb@rel' "$T/log"
check "release: resume rel" run resume rel
rm "$T/running-rel"
check "release: a stopped site is refused" ends 22 upgrade-release rel v1.4.0
touch "$T/running-rel"
echo '# newer' >>"$KARB_LIB/units/karb@.service"
cp "$SYSTEMD_DIR/karb@.service" "$T/unit.installed"
: >"$T/log"
check "release: new unit files refuse" ends 22 upgrade-release rel v1.4.0
check "release: ... says a person must" grep -q 'a person must' "$T/out"
check "release: ... none installed" cmp -s "$T/unit.installed" "$SYSTEMD_DIR/karb@.service"
check "release: ... untouched" untouched v1.1.0
cp "$T/unit.installed" "$KARB_LIB/units/karb@.service"
if command -v flock >/dev/null; then
	exec 7>"$KARB_LIB/.lock"
	flock 7
	check "release: another karb-ctl holds the lock" ends 22 upgrade-release rel v1.4.0
	check "release: pack-apply waits for the lock" not env LOCK_WAIT=0 bash "$ctl" pack-apply rel dental
	exec 7>&-
fi

# A killed run: the job file, the link, the switch and the database as it left
# them.
pre=$(find "$KARB_STATE/karb-backups/rel" -name 'karb-*.db' | sort | tail -1)
killed() { # killed <phase> <next version>
	printf '%s\n' "$1" "$KARB_LIB/versions/karb-v1.1.0-f.leads" "$KARB_LIB/versions/karb-$2-f.leads" "$pre" >"$job"
}
switched() { # switched <phase> <next version>
	killed "$1" "$2"
	echo pass >"$mm"
	ln -sfn "$KARB_LIB/versions/karb-$2-f.leads" "$KARB_LIB/sites/rel"
}
killed backup v1.4.0
rm -f "$T/running-rel" "$T/ready/rel"
check "killed before the switch: taken back" ends 20 upgrade-recover rel
check "killed before the switch: ... up" rel_is v1.1.0
switched switched v1.4.0
check "killed while closed: taken back" ends 20 upgrade-recover rel
check "killed while closed: ... previous version, open" rel_is v1.1.0
check "killed while closed: ... database from before" cmp -s "$pre" <(head -n "$(wc -l <"$pre")" "$R/karb.db")
check "killed while closed: ... switch and job gone" [ ! -e "$mm" -a ! -e "$job" ]
switched opened v1.4.0
echo 'written by a visitor' >>"$R/karb.db"
check "killed after it passed: stays" ends 0 upgrade-recover rel
check "killed after it passed: ... on the new version, open" [ "$(link rel)" = "$KARB_LIB/versions/karb-v1.4.0-f.leads" -a ! -e "$mm" ]
check "killed after it passed: ... keeps the writes" grep -q 'written by a visitor' "$R/karb.db"
read -r was <"$KARB_LIB/sites/rel.previous"
prove "$was" "$KARB_LIB/versions/karb-v1.4.0-f.leads"
check "killed after it passed: ... rollback still works" run rollback rel
check "killed after it passed: ... and the writes are still there" grep -q 'written by a visitor' "$R/karb.db"
switched switched v1.2.0
check "killed, broken: the next run takes it back, then upgrades" ends 0 upgrade-release rel v1.4.0
check "killed, broken: ... says taking back" grep -q 'taking back' "$T/out"
check "killed, broken: ... on the wanted version" rel_is v1.4.0

# A power cut: the run dies as the new program starts, and the machine comes
# back with the unit starting by itself.
ln -sfn "$KARB_LIB/versions/karb-v1.1.0-f.leads" "$KARB_LIB/sites/rel"
cp "$KARB_LIB/versions/karb-v1.4.0-f.leads" "$T/r140.keep"
sed -i 's/^serve)$/serve)\n\tif [[ -f $STUB\/kill ]]; then rm "$STUB\/kill"; kill -9 "$(<"$STUB\/ctlpid")"; exit 1; fi/' "$KARB_LIB/versions/karb-v1.4.0-f.leads"
power_cut() {
	touch "$T/kill"
	# shellcheck disable=SC2016 # expanded by the inner bash
	bash -c 'echo $$ >"$STUB/ctlpid"; exec bash "$CTL" upgrade-release rel v1.4.0' >"$T/out" 2>&1 || true
	rm -f "$T/running-rel" "$T/ready/rel"
}
before=$(db rel)
power_cut
check "power cut: job says switched" grep -qx switched "$job"
check "power cut: ... site closed" [ -f "$mm" ]
check "power cut: the unit starts" "$T/bin/systemctl" start karb@rel.service
check "power cut: ... previous version, open" rel_is v1.1.0
check "power cut: ... database from before" [ "$(db rel)" = "$(printf '%s\nmigrated by r110' "$before")" ]
check "power cut: ... nothing left" [ ! -e "$mm" -a ! -e "$job" ]
power_cut
check "killed for real: recovered by hand" ends 20 upgrade-recover rel
check "killed for real: ... previous version" rel_is v1.1.0
cp "$T/r140.keep" "$KARB_LIB/versions/karb-v1.4.0-f.leads"
mv "$T/bin/systemctl.real" "$T/bin/systemctl"
cp "$T/ctl.env.rel" "$KARB_ETC/ctl.env"

# --- restore puts the files back ---------------------------------------------
rm "$D/apps/cad/outside"
set4=$(backup_of)
rm "$D/storage/objects/o/picture one"
rm -r "$D/themes" "$D/brand"
echo newer >"$D/storage/objects/o/newer"
if [[ $(id -u) == 0 ]]; then chown -R 65534:65534 "$D"; fi
owner() { stat -c %u:%g "$1" 2>/dev/null || stat -f %u:%g "$1"; }
check "restore with files" run restore phi "$set4"
check "restore: the uploaded picture is back" [ "$(cat "$D/storage/objects/o/picture one" 2>/dev/null)" = PICTURE ]
check "restore: engine, themes and apps are back" [ -f "$D/engine/agents/drafter.toml" -a -f "$D/themes/active/home.html" -a -f "$D/apps/cad/index.html" ]
check "restore: the brand is back" grep -q Partner "$D/brand/brand.toml"
check "restore: a file uploaded since is kept aside, not overwritten" [ -n "$(ls "$D"/storage.before-*/objects/o/newer 2>/dev/null)" ]
check "restore: it is not in the restored storage" [ ! -e "$D/storage/objects/o/newer" ]
check "restore: files are owned like the data directory" [ "$(owner "$D/storage/objects/o/picture one")" = "$(owner "$D")" ]
check "restore: the signing key stays 0600" [ "$(mode_of "$D/storage/signing.key")" = 600 ]
check "restore: no staging left" [ -z "$(find "$D" -maxdepth 1 -name '.restore-*')$(find "$KARB_STATE" -maxdepth 1 -name '.karb-restore.*')" ]

# The chosen backup is rotated away by the restore's own safety backup.
echo "$set4" >"$T/rotate"
rm "$D/storage/objects/o/picture one"
check "restore of a backup the safety backup rotates" run restore phi "$set4"
check "rotated: it was rotated away" [ ! -e "$set4" ]
check "rotated: and still restored, with its files" [ -f "$D/storage/objects/o/picture one" -a -f "$D/karb.db" ]
check "rotated: the site is ready" [ -f "$T/ready/phi" ]

# A backup from before brand folders: the site keeps the brand it has.
mv "$D/brand" "$T/brand.hold"
set5=$(backup_of)
mv "$T/brand.hold" "$D/brand"
check "restore of a backup with no brand folder" run restore phi "$set5"
check "no brand in it: the one in place stays" grep -q Partner "$D/brand/brand.toml"

# A backup from before files were carried.
cp "$set3" "$T/old.db"
echo keep >"$D/storage/objects/o/keep"
check "half set: restore is refused" not run restore phi "$T/old.db"
check "half set: says what is missing, nothing changed" grep -q 'nothing was changed: .*old.db has no files archive' "$T/out"
check "half set: named but unknown flag" ends 2 restore phi "$T/old.db" --database
check "restore of a backup with no files archive" run restore phi "$T/old.db" --database-only
check "restore: says the files were not restored" grep -q 'NOT restored' "$T/out"
check "restore: and leaves them" [ -f "$D/storage/objects/o/keep" ]

# Archives a backup never writes are refused before anything changes.
if command -v python3 >/dev/null; then
	cp "$set3" "$T/bad.db"
	before=$(db phi)
	for kind in dotdot absolute other symlink hardlink; do
		python3 -I -c '
import io, sys, tarfile
out, kind = sys.argv[1], sys.argv[2]
with tarfile.open(out, "w") as t:
    names = {"dotdot": "storage/../../escape", "absolute": "/tmp/karb-escape", "other": "karb.db"}
    i = tarfile.TarInfo(names.get(kind, "storage/link"))
    if kind in ("symlink", "hardlink"):
        i.type = tarfile.SYMTYPE if kind == "symlink" else tarfile.LNKTYPE
        i.linkname = "/etc/passwd"
        t.addfile(i)
    else:
        i.size = 1
        t.addfile(i, io.BytesIO(b"x"))
' "$T/bad.files.tar" "$kind"
		: >"$T/log"
		check "restore refuses an archive with: $kind" not run restore phi "$T/bad.db"
		check "$kind: says why" grep -q 'a karb backup never does' "$T/out"
		check "$kind: nothing changed, site not stopped" [ "$(db phi)" = "$before" -a -f "$D/storage/objects/o/keep" -a ! -s "$T/log" ]
	done
	check "no file escaped the data directory" [ ! -e "$KARB_STATE/karb/escape" -a ! -e /tmp/karb-escape ]
	echo garbage >"$T/bad.files.tar"
	check "restore refuses an unreadable archive" not run restore phi "$T/bad.db"
fi

# --- the files archives have their own count ----------------------------------
check "keep: backup unit reads ctl.env, which may be absent" grep -qx 'EnvironmentFile=-/etc/karb/ctl.env' "$SYSTEMD_DIR/karb-backup@.service"
cp "$KARB_ETC/ctl.env" "$T/ctl.env.keep"
keep() { cp "$T/ctl.env.keep" "$KARB_ETC/ctl.env"; echo "FILES_KEEP=$1" >>"$KARB_ETC/ctl.env"; }
for _ in 1 2 3 4 5 6 7 8 9; do backup_of >"$T/newest"; done
last=$(cat "$T/newest")
dbs=$(count 'karb-*.db')
check "keep: seven archives by default" [ "$(count 'karb-*.files.tar')" = 7 ]
check "keep: the one just taken is among them" [ -f "$(arch "$last")" ]
check "keep: database copies are not counted" [ "$dbs" -gt 9 ]
keep 3
set6=$(backup_of)
check "keep: the setting in ctl.env counts" [ "$(count 'karb-*.files.tar')" = 3 ]
check "keep: and removes no database copy" [ "$(count 'karb-*.db')" = $((dbs + 1)) ]
for bad in 0 -1 '' many 08 '"3 4"'; do
	keep "$bad"
	n=$(count 'karb-*.files.tar')
	check "keep '$bad': backup still succeeds" run backup phi
	check "keep '$bad': nothing removed" [ "$(count 'karb-*.files.tar')" = $((n + 1)) ]
	check "keep '$bad': says why" grep -q 'FILES_KEEP must be a positive number' "$T/out"
done
keep 1
late=$B/karb-20991231T000000Z
cp "$set6" "$late.db"
echo later >"$late.files.tar"
set7=$(run backup-files "$D" "$B" && echo "$late.db")
check "keep: the archive just written stays even when a later name exists" [ -f "$(arch "$set7")" ]
rm "$late.db" "$late.files.tar"
keep 2
backup_of >/dev/null
old=$(backup_of)
backup_of >/dev/null
# Restoring the older of the two: the safety backup makes it the third.
rm "$D/storage/objects/o/picture one"
check "keep: restore of the oldest archive" run restore phi "$old"
check "keep: the archive being restored stays" [ -f "$(arch "$old")" ]
check "keep: and its files are back" [ -f "$D/storage/objects/o/picture one" ]
# A database copy whose archive has rotated away restores the database only.
keep 1
backup_of >/dev/null
echo keep >"$D/storage/objects/o/keep"
check "keep: the older set lost its archive" [ ! -e "$(arch "$old")" -a -f "$old" ]
check "keep: restore of a rotated set is refused" not run restore phi "$old"
check "keep: restore of a rotated set" run restore phi "$old" --database-only
check "keep: says the files were not restored" grep -q 'NOT restored' "$T/out"
check "keep: and leaves them" [ -f "$D/storage/objects/o/keep" ]
cp "$T/ctl.env.keep" "$KARB_ETC/ctl.env"

# A move that fails half way leaves the site stopped, says so, and the command
# it prints goes on. $MV_FAILS: the move from a path matching it fails.
mkdir -p "$T/mvbin"
printf '#!/usr/bin/env bash\nfrom=$1; [[ $from != -f ]] || from=$2\n[[ -n ${MV_FAILS:-} && $from == $MV_FAILS ]] && { echo "mv: cannot move $from" >&2; exit 1; }\nexec %s "$@"\n' "$(command -v mv)" >"$T/mvbin/mv"
chmod +x "$T/mvbin/mv"
mv_fails() { # pattern, restore arguments
	local pat=$1
	shift
	: >"$T/log"
	rc=0
	MV_FAILS=$pat PATH=$T/mvbin:$PATH bash "$ctl" restore phi "$@" >"$T/out" 2>&1 || rc=$?
}
stopped() { [[ $(grep -E '(stop|start|restart) karb@phi' "$T/log" | tail -1) == *'stop karb@phi.service' ]]; }
# The command the message ends with, run as it stands.
go_on() { local cmd; cmd=$(sed -n 's/.*then run: karb-ctl //p' "$T/out"); [[ -n $cmd ]] && run $cmd; }
set8=$(backup_of)
for part in "*/themes" "*/.restore-files.*/engine"; do
	echo since >"$D/storage/objects/o/since"
	mv_fails "$part" "$set8"
	check "failed move $part: exits non-zero" [ "$rc" = 1 ]
	check "failed move $part: says the site is stopped, and what was replaced" grep -q 'phi is STOPPED: the database is restored from .*files are only partly replaced' "$T/out"
	check "failed move $part: names the command" grep -qF "then run: karb-ctl upgrade-recover phi" "$T/out"
	check "failed move $part: the site was left stopped" stopped
	check "failed move $part: another restore waits for this one" eval '! bash "$ctl" restore phi "$set8" >"$T/out2" 2>&1 && grep -q "has an unfinished restore or rollback" "$T/out2"'
	check "failed move $part: the command goes on" go_on
	check "failed move $part: no staging left" [ -z "$(find "$D" -maxdepth 1 -name '.restore-*')" ]
	check "failed move $part: and the files are whole" [ -f "$D/themes/active/home.html" -a -f "$D/engine/agents/drafter.toml" -a -f "$D/storage/objects/o/picture one" -a ! -e "$D/storage/objects/o/since" ]
	rm -f "$T/ready/phi"; touch "$T/ready/phi"
done
# The chosen set is rotated away by the safety backup and the move then fails:
# it is put back, so the printed command finds it.
echo "$set8" >"$T/rotate"
mv_fails "*/themes" "$set8"
check "failed move after rotation: the chosen backup is there again" [ -f "$set8" -a -f "$(arch "$set8")" ]
check "failed move after rotation: the command goes on" go_on
# The database itself: the old one stays under its name until the new one takes it.
mv_fails "*/karb.db.tmp" "$set8"
check "failed database move: says stopped" grep -q 'phi is STOPPED: .*not yet in place of the database' "$T/out"
check "failed database move: the site was left stopped" stopped
check "failed database move: there is still a database" [ -f "$D/karb.db" ]
check "failed database move: the command goes on" go_on
check "failed database move: and nothing is pending" [ ! -e "$KARB_LIB/sites/phi.swap" -a ! -e "$D/karb.db.tmp" ]
# Nothing committed yet: the site is started again, as before.
mv_fails "*/phi.swap.tmp" "$set8"
check "failed commit: nothing replaced, site started" grep -q 'nothing was replaced and phi was started again' "$T/out"
check "failed commit: started" grep -q 'start karb@phi' "$T/log"
check "failed commit: nothing is pending" [ ! -e "$KARB_LIB/sites/phi.swap" -a ! -e "$D/karb.db.tmp" ]

# --- a set is good only when it is whole; leftovers of a killed backup --------
B=$KARB_STATE/karb-backups/phi
check "whole: a backup" run backup phi
whole=$(find "$B" -name 'karb-*.db' | sort | tail -1)
half=$B/karb-29990101T000000Z.db
cp "$whole" "$half"
printf '%s  %s\n' "$(sha256sum "$half" | cut -c1-64)" "${half##*/}" >"${half%.db}.sha256"
check "whole: status" run status --json
check "whole: status names the last whole one" [ "$(jq -r '.[] | select(.site == "phi").newest_whole_backup' "$T/out")" = "${whole##*/}" ]
check "whole: and the newest" [ "$(jq -r '.[] | select(.site == "phi").newest_backup' "$T/out")" = "${half##*/}" ]
check "whole: a half set is not checked" [ "$(jq -r '.[] | select(.site == "phi").checked_since' "$T/out")" = null ]
check "whole: status says it in words" run status
check "whole: ... database only" grep -q 'phi: the newest backup is the database only' "$T/out"
rm -f "$half" "${half%.db}.sha256"
for f in .karb-20200101T000000Z.db.partial .karb-20200101T000000Z.db.partial-journal .karb-29990101T000000Z.db.partial \
	.karb-mine.db.partial karb-20200101T000000Z.db.partial.kept; do : >"$B/$f"; done
check "leftovers: a backup" run backup phi
check "leftovers: the older unfinished copies are gone" [ ! -e "$B/.karb-20200101T000000Z.db.partial" -a ! -e "$B/.karb-20200101T000000Z.db.partial-journal" ]
check "leftovers: a newer one and other names stay" [ -e "$B/.karb-29990101T000000Z.db.partial" -a -e "$B/.karb-mine.db.partial" -a -e "$B/karb-20200101T000000Z.db.partial.kept" ]
rm -f "$B"/.karb-29990101T000000Z.db.partial "$B"/.karb-mine.db.partial "$B"/karb-20200101T000000Z.db.partial.kept

# --- restore over a damaged database -----------------------------------------
set5=$(backup_of)
printf 'CORRUPT' >"$D/karb.db"
echo wal >"$D/karb.db-wal"
echo shm >"$D/karb.db-shm"
: >"$T/log"
check "damaged: restore without the flag is refused" not run restore phi "$set5"
check "damaged: the refusal names the flag" grep -q -- "karb-ctl restore phi $set5 --damaged" "$T/out"
check "damaged: nothing changed" [ "$(cat "$D/karb.db")" = CORRUPT -a -f "$D/karb.db-wal" ]
check "damaged: the site was not stopped" not grep -q 'stop karb@phi' "$T/log"
check "damaged: an unknown flag is refused" not run restore phi "$set5" --force
check "damaged: restore with the flag" run restore phi "$set5" --damaged
check "damaged: the database is the backup's" grep -q 'SQLite format 3' "$D/karb.db"
check "damaged: the damaged database is kept" grep -qx CORRUPT <(for f in "$D"/karb.db.before-*; do cat "$f"; echo; done)
check "damaged: its wal and shm are kept beside it" [ "$(cat "$D"/karb.db.before-*-wal)" = wal -a "$(cat "$D"/karb.db.before-*-shm)" = shm ]
check "damaged: says what was not saved and where it is" grep -q "NOT saved: .*$D/karb.db.before-" "$T/out"
check "damaged: the site is ready" [ -f "$T/ready/phi" ]

# --- maintenance mode: status, and recovery of an interrupted upgrade -------------
mm=$KARB_STATE/karb/alpha/maintenance
# Read from the unit files themselves, since systemd is a stub here. No command
# of karb@ can recover: even with `+` it sees the site's private mounts, where
# the backup does not exist.
site_unit=$root/deploy/karb.service recover_unit=$root/deploy/karb-recover@.service
check "the site unit runs no recovery itself" not grep -Eq '^Exec[A-Za-z]*=.*(upgrade-recover|karb-ctl)' "$site_unit"
check "... it pulls in the recovery unit" grep -qx 'Wants=karb-recover@%i.service' "$site_unit"
check "... and starts after it" grep -qx 'After=karb-recover@%i.service' "$site_unit"
check "the recovery is ordered before the site" grep -qx 'Before=karb@%i.service' "$recover_unit"
check "... is a oneshot" grep -qx 'Type=oneshot' "$recover_unit"
check "... that runs again at each start" not grep -q '^RemainAfterExit=' "$recover_unit"
check "... and recovers" grep -qx 'ExecStart=/usr/local/sbin/karb-ctl upgrade-recover %i --pre-start' "$recover_unit"
check "... as root, with no sandbox of its own" not grep -Eq '^(User|Group|DynamicUser|Private[A-Za-z]*|Protect[A-Za-z]*|[A-Za-z]*Paths|TemporaryFileSystem|Root[A-Za-z]*|[A-Za-z]*Directory|MountAPIVFS|NoNewPrivileges|CapabilityBoundingSet)=' "$recover_unit"
check "no switch: status says nothing of it" run status alpha
check "no switch: no maintenance line" not grep -q MAINTENANCE "$T/out"
echo pass >"$mm"
check "status shows a closed site" run status alpha
check "status names it" grep -q 'MAINTENANCE: alpha is CLOSED' "$T/out"
check "status --json marks it" run status --json alpha
check "json maintenance true" jq -e '.[0].maintenance == true' "$T/out"
check "a forgotten file goes at the next start" run upgrade-recover alpha --pre-start
check "switch removed" [ ! -e "$mm" ]
check "no switch: recover does nothing" run upgrade-recover alpha --pre-start
check "no switch: recover is silent" [ ! -s "$T/out" ]

# An upgrade as it stands when the power goes: backup, job, new binary.
old=$(link alpha)
job=$KARB_LIB/sites/alpha.job
printf 'SQLite format 3 before\n' >"$T/pre.db"
cp "$T/v2.bin" "$KARB_LIB/versions/karb-unpassed"
half_upgrade() { # half_upgrade <phase>
	echo pass >"$mm"
	printf '%s\n' "$1" "$old" "$KARB_LIB/versions/karb-unpassed" "$T/pre.db" >"$job"
	ln -sfn "$KARB_LIB/versions/karb-unpassed" "$KARB_LIB/sites/alpha"
	echo 'migrated by unpassed' >>"$KARB_STATE/karb/alpha/karb.db"
}
half_upgrade switched
if command -v flock >/dev/null; then
	exec 7>"$KARB_LIB/sites/alpha.upgrade.lock"
	flock -n 7
	check "a running upgrade is left alone" run upgrade-recover alpha --pre-start
	check "still closed, still on the new binary" [ -e "$mm" -a "$(link alpha)" = "$KARB_LIB/versions/karb-unpassed" ]
	exec 7>&-
fi
exec 6>"$KARB_LIB/.lock"
if command -v flock >/dev/null; then flock -n 6; fi
check "an interrupted upgrade is undone, whatever other karb-ctl runs" run upgrade-recover alpha --pre-start
exec 6>&-
check "back on the program that passed" [ "$(link alpha)" = "$old" ]
check "database from before the upgrade" [ "$(db alpha)" = 'SQLite format 3 before' ]
check "new database kept aside" grep -lq 'migrated by unpassed' "$KARB_STATE/karb/alpha/"karb.db.before-*
check "site opened" [ ! -e "$mm" -a ! -e "$job" ]

# Power lost during the way back, before the symlink moved.
half_upgrade rollback
check "a cut rollback goes on" run upgrade-recover alpha --pre-start
check "back again" [ "$(link alpha)" = "$old" -a "$(db alpha)" = 'SQLite format 3 before' ]

# Passed, power lost before the switch was removed.
half_upgrade opened
check "passed but not yet opened" run upgrade-recover alpha --pre-start
check "keeps the new binary and database" [ "$(link alpha)" = "$KARB_LIB/versions/karb-unpassed" ]
check "keeps the writes" grep -q 'migrated by unpassed' "$KARB_STATE/karb/alpha/karb.db"
check "and opens" [ ! -e "$mm" -a ! -e "$job" ]
ln -sfn "$old" "$KARB_LIB/sites/alpha"

# --- remove --------------------------------------------------------------------
check "remove alpha" run remove alpha
check "alpha unit disabled" grep -q 'disable --now karb@alpha.service' "$T/log"
check "alpha timer disabled" grep -q 'disable --now karb-backup@alpha.timer' "$T/log"
check "alpha route gone" [ ! -e "$T/traefik/karb-alpha.yml" ]
check "alpha data kept" [ -f "$KARB_STATE/karb/alpha/karb.db" ]
check "alpha backups kept" [ -f "$first" ]
check "alpha config kept" [ -f "$KARB_ETC/alpha.toml" ]
check "alpha keys kept" [ -f "$KARB_ETC/alpha.d/kavenegar.key" ]
check "beta route kept" [ -f "$T/traefik/karb-beta.yml" ]

# --- a damaged backup set is refused before anything changes ------------------
# Real databases, so the real check runs (the stand-ins elsewhere are text).
set6=$(backup_of)
B=$(dirname "$set6")
check "damaged set: backup writes checksums" grep -q "  ${set6##*/}\$" "${set6%.db}.sha256"
python3 -I -c 'import sqlite3, sys
db = sqlite3.connect(sys.argv[1]); db.execute("create table t(a text)"); db.execute("create index i on t(a)")
db.executemany("insert into t values (?)", [("row %d " % n * 20,) for n in range(2000)]); db.commit()' "$T/good.db"
size=$(wc -c <"$T/good.db")
head -c $((size / 2)) "$T/good.db" >"$T/cut.db"
cp "$T/good.db" "$T/page.db"
head -c 4096 /dev/zero | tr '\0' x | dd of="$T/page.db" bs=4096 seek=$((size / 8192)) conv=notrunc status=none
before=$(cat "$D/karb.db"; ls "$D" "$B")
for bad in cut page; do
	: >"$T/log"
	check "damaged set: a $bad database is refused" not run restore phi "$T/$bad.db" --database-only
	check "damaged set: $bad: says why" grep -q 'integrity check failed); nothing was changed' "$T/out"
	check "damaged set: $bad: with --damaged too" not run restore phi "$T/$bad.db" --damaged --database-only
	check "damaged set: $bad: the site was not stopped or backed up" not grep -qE '(stop|start) karb' "$T/log"
done
check "damaged set: a whole database passes" run restore phi "$T/good.db" --damaged --database-only
echo "file contents" >"$D/storage/objects/o/big"
set7=$(backup_of)
tar7=${set7%.db}.files.tar
keep7=$(mktemp "$T/tar.XXXXXX"); cp "$tar7" "$keep7"
refused() { # name, message
	: >"$T/log"
	D_before=$(ls "$D" "$B")
	check "damaged set: $1 is refused" not run restore phi "$set7"
	check "damaged set: $1: says why" grep -q "$2.*nothing was changed" "$T/out"
	check "damaged set: $1: nothing changed" [ "$(ls "$D" "$B")" = "$D_before" ]
	check "damaged set: $1: the site was not stopped" not grep -qE '(stop|start) karb' "$T/log"
	cp "$keep7" "$tar7"
}
# Writing into the archive also changes an identical earlier one it shares
# bytes with; only this set is read below, and it is put back each time.
head -c 1536 "$keep7" >"$tar7"; refused "an archive cut short" 'checksum differs'
printf 'X' | dd of="$tar7" bs=1 seek=1600 conv=notrunc status=none; refused "an archive with a changed byte" 'checksum differs'
mv "${set7%.db}.sha256" "$T/sums7"
head -c 1024 "$keep7" >"$tar7"; refused "no checksums, an archive cut between files" 'cut short'
printf 'junk' | dd of="$tar7" bs=1 seek=148 conv=notrunc status=none; refused "no checksums, a broken archive header" 'cannot be read'
mv "$T/sums7" "${set7%.db}.sha256"
check "damaged set: the whole set restores" run restore phi "$set7"

# A sums file must name what it is asked about.
sums7=${set7%.db}.sha256
cp "$sums7" "$T/sums.keep"
nosum() { # name, sums content command
	: >"$T/log"
	D_before=$(ls "$D" "$B")
	check "sums: $1 is refused" not run restore phi "$set7"
	check "sums: $1: says why" grep -q 'has no checksum for .*nothing was changed' "$T/out"
	check "sums: $1: the site was not stopped" not grep -qE '(stop|start) karb' "$T/log"
	cp "$T/sums.keep" "$sums7"
}
: >"$sums7"; nosum "an empty sums file"
echo 'garbage' >"$sums7"; nosum "a garbled sums file"
head -n 1 "$T/sums.keep" >"$sums7"; nosum "a sums file cut after its first line"
sed 's/karb-/renamed-/' "$T/sums.keep" >"$sums7"; nosum "a set renamed with its sums file"

# The database's checksum is written even when the files step fails.
ln -s /etc "$D/engine.link"; mv "$D/engine" "$D/engine.real"; mv "$D/engine.link" "$D/engine"
check "sums: a failed files step fails the backup" not run backup-files "$D" "$B"
dbn=$(find -H "$B" -name 'karb-*.db' | sort | tail -1)
check "sums: and leaves the database's checksum" grep -q "  ${dbn##*/}\$" "${dbn%.db}.sha256"
rm "$D/engine"; mv "$D/engine.real" "$D/engine"

# Since when the sets have checksums, as status says it.
since() { bash "$ctl" status --json phi | jq -r '.[0].checked_since'; }
mkdir -p "$T/held"; mv "$B"/karb-* "$T/held/"
day() { printf 'SQLite format 3\n' >"$B/karb-$1T000000Z.db"; tar -cf "$B/karb-$1T000000Z.files.tar" -T /dev/null; }
sum() { (cd "$B" && sha256sum "$@" >"${1%.db}.sha256"); }
day 20250101
check "since: none yet" [ "$(since)" = null ]
check "since: and in the table" eval 'run status phi && grep -q "none yet" "$T/out"'
day 20250102; sum karb-20250102T000000Z.db karb-20250102T000000Z.files.tar
day 20250103; sum karb-20250103T000000Z.db karb-20250103T000000Z.files.tar
check "since: the first of the unbroken run" [ "$(since)" = 2025-01-02 ]
check "since: in the table" eval 'run status phi && grep -q "CHECKED SINCE" "$T/out" && grep -q " 2025-01-02\$" "$T/out"'
rm "$B/karb-20250102T000000Z.files.tar"
check "since: an older set whose archive rotated away still counts" [ "$(since)" = 2025-01-02 ]
tar -cf "$B/karb-20250102T000000Z.files.tar" -T /dev/null
sum karb-20250102T000000Z.db
check "since: a set whose sums miss its archive does not count" [ "$(since)" = 2025-01-03 ]
day 20250104
check "since: the newest set without sums means none" [ "$(since)" = null ]
rm "$B"/karb-*; mv "$T/held"/* "$B/"

# The check itself cannot run: stop, unless the operator says --damaged.
printf '#!/bin/sh\necho "ModuleNotFoundError: no _sqlite3" >&2; exit 1\n' >"$T/nocheck"; chmod +x "$T/nocheck"
for py in "$T/nocheck" "$T/not-installed"; do
	: >"$T/log"
	check "no check (${py##*/}): refused" not env KARB_PYTHON="$py" bash -c 'bash "$0" restore phi "$1" >"$2" 2>&1' "$ctl" "$set7" "$T/out"
	check "no check (${py##*/}): not called damaged" grep -q 'could not run.*--damaged' "$T/out"
	check "no check (${py##*/}): the site was not stopped" not grep -qE '(stop|start) karb' "$T/log"
done
check "no check: the error is shown" env KARB_PYTHON="$T/nocheck" bash -c '! bash "$0" restore phi "$1" 2>&1 | grep -q "no _sqlite3" && exit 1; exit 0' "$ctl" "$set7"
check "no check: --damaged restores" env KARB_PYTHON="$T/nocheck" bash -c 'bash "$0" restore phi "$1" --damaged >"$2" 2>&1' "$ctl" "$set7" "$T/out"
check "no check: and says it was unchecked" grep -q 'this backup was NOT checked (the check could not run on this host); it is restored as it is' "$T/out"

# --- the Bale hub ----------------------------------------------------------------
# A stub `karb-hub` per build: mkhub <name> <reported version> [badcheck|crashloop].
mkhub() {
	printf '#!/usr/bin/env bash\nversion=%s mode=%s\n' "$2" "${3:-ok}" >"$T/$1.bin"
	cat >>"$T/$1.bin" <<'EOF'
case $1 in
--version) echo "karb-hub ${version#v}" ;;
check) [[ $mode != badcheck ]] ;;
mode) echo "$mode" ;;
esac
EOF
	chmod +x "$T/$1.bin"
}
mkhub h0 v0.8.0
mkhub h1 v0.9.0
mkhub h2 v0.9.1 badcheck
mkhub h3 v0.9.2 crashloop
hub() { readlink "$KARB_LIB/hub/current" 2>/dev/null || true; }
sum12() { { sha256sum "$1" 2>/dev/null || shasum -a 256 "$1"; } | cut -c1-12; }
restarts() { grep -c 'restart karb-hub.service' "$T/log" || true; }
hubunit=$SYSTEMD_DIR/karb-hub.service

check "hub-upgrade without the hub installed is a no-op" run hub-upgrade "$T/h1.bin" v0.9.0
check "it says there is nothing to do" grep -q 'not installed here; nothing to do' "$T/out"
check "nothing installed for an absent hub" [ ! -e "$KARB_LIB/hub" ]
check "hub-status without the hub" run hub-status
check "hub-status says not installed" grep -q 'hub: not installed' "$T/out"

# A host from before hub-upgrade: the unit runs /usr/local/bin/karb-hub.
mkdir -p "$T/legacy"
cp "$T/h0.bin" "$HUB_LEGACY_BIN"
sed '/^Exec/s#=/usr/local/lib/karb/hub/current #=/usr/local/bin/karb-hub #' "$root/deploy/karb-hub.service" >"$hubunit"
check "legacy unit runs /usr/local/bin/karb-hub" grep -q '^ExecStart=/usr/local/bin/karb-hub ' "$hubunit"
touch "$T/running-karb-hub"
check "hub-status on a legacy unit" run hub-status
check "hub-status names the legacy binary" grep -q '/usr/local/bin/karb-hub (before hub-upgrade)' "$T/out"
check "hub-upgrade refuses a binary reporting another version" not run hub-upgrade "$T/h1.bin" v0.9.9
check "version mismatch: unit not touched" grep -q '^ExecStart=/usr/local/bin/karb-hub ' "$hubunit"
check "version mismatch: no restart" [ "$(restarts)" = 0 ]
check "hub-upgrade a legacy host to v0.9.0" run hub-upgrade "$T/h1.bin" v0.9.0
check "hub on v0.9.0" [ "$(hub)" = "$KARB_LIB/hub/versions/karb-hub-v0.9.0" ]
check "unit migrated to the repo's unit" cmp -s "$hubunit" "$root/deploy/karb-hub.service"
check "migrated unit runs the symlink, check included" [ "$(grep -c '^Exec[A-Za-z]*=/usr/local/lib/karb/hub/current ' "$hubunit")" = 2 ]
check "daemon-reload after the unit change" grep -q 'daemon-reload' "$T/log"
check "legacy binary left alone" cmp -s "$HUB_LEGACY_BIN" "$T/h0.bin"
check "legacy binary adopted as a version" cmp -s "$KARB_LIB/hub/versions/karb-hub-adopted-$(sum12 "$T/h0.bin")" "$T/h0.bin"
check "the version was checked without privileges" grep -q 'systemd-run .*DynamicUser=yes .*karb-hub-v0.9.0 --version' "$T/log"
check "hub restarted once" [ "$(restarts)" = 1 ]
check "hub running" [ -f "$T/running-karb-hub" ]
check "hub-upgrade again is a no-op" run hub-upgrade "$T/h1.bin" v0.9.0
check "no-op: no restart" [ "$(restarts)" = 1 ]
check "no-op: says so" grep -q 'hub already runs karb-hub-v0.9.0' "$T/out"
check "no-op: unit unchanged" cmp -s "$hubunit" "$root/deploy/karb-hub.service"
check "hub-status" run hub-status
check "hub-status shows v0.9.0, active, no restarts" grep -Eq '^active +karb-hub-v0.9.0 +0$' "$T/out"
check "hub versions are immutable" not run hub-upgrade "$T/h2.bin" v0.9.0

check "hub whose check fails is refused" not run hub-upgrade "$T/h2.bin" v0.9.1
check "it says it rolled back (check)" grep -q 'rolled back; the hub runs karb-hub-v0.9.0 again' "$T/out"
check "failed check: back on v0.9.0" [ "$(hub)" = "$KARB_LIB/hub/versions/karb-hub-v0.9.0" ]
check "failed check: hub running again" [ -f "$T/running-karb-hub" ]
check "crash-looping hub is refused" not run hub-upgrade "$T/h3.bin" v0.9.2
check "it says it rolled back (crash loop)" grep -q 'rolled back; the hub runs karb-hub-v0.9.0 again' "$T/out"
check "crash loop: back on v0.9.0" [ "$(hub)" = "$KARB_LIB/hub/versions/karb-hub-v0.9.0" ]
check "crash loop: hub running again" [ -f "$T/running-karb-hub" ]

rm "$T/running-karb-hub"
n=$(restarts)
check "hub-upgrade of a stopped hub" run hub-upgrade "$T/h0.bin" v0.8.0
check "stopped hub: switched" [ "$(hub)" = "$KARB_LIB/hub/versions/karb-hub-v0.8.0" ]
check "stopped hub: left stopped" [ "$(restarts)" = "$n" ]
check "hub-upgrade needs two arguments" not run hub-upgrade "$T/h1.bin"

check "usage on no command" not run

# The job runner calls karb-ctl with a closed umask: on a fresh host the site's
# own user must still reach its program through the folders made here.
printf 'omega omega.example 18099\n' >>"$KARB_ETC/instances"
fresh=$T/fresh/lib/karb
(umask 077 && KARB_LIB=$fresh bash "$ctl" provision omega "$T/v1.bin" v1 >"$T/out" 2>&1) || bad "closed umask: provision failed"
for d in "$fresh" "$fresh/sites" "$fresh/versions"; do
	check "closed umask: ${d#"$T"/fresh/} is open to the site's user" [ -n "$(find "$d" -maxdepth 0 -perm 755)" ]
done
chmod 0700 "$fresh/sites"
printf 'psi2 psi2.example 18100\n' >>"$KARB_ETC/instances"
(umask 077 && KARB_LIB=$fresh bash "$ctl" provision psi2 "$T/v1.bin" v1 >"$T/out" 2>&1) || bad "closed umask: second provision failed"
check "closed umask: a folder left closed is opened by the next provision" [ -n "$(find "$fresh/sites" -maxdepth 0 -perm 755)" ]

# A build that failed keeps its site but not its daily backup; resume starts it again.
printf 'bk bk.example 18108\n' >>"$KARB_ETC/instances"
run provision bk "$T/v1.bin" v1
: >"$STUB/log"
check "backup-off: done" run backup-off bk
check "backup-off: the timer is stopped" grep -q 'systemctl disable --now karb-backup@bk.timer' "$STUB/log"
check "backup-off: the site itself is not stopped" not grep -q 'disable --now karb@bk.service' "$STUB/log"
run suspend bk
: >"$STUB/log"
check "resume after it" run resume bk
check "resume: the daily backup is on again" grep -q 'systemctl enable --now karb-backup@bk.timer' "$STUB/log"

# --- deploy.sh: production deploys a clean, tagged tree (H0-14) ---------------
# A scratch repository holding deploy.sh, with stub build and transport tools.
R=$T/repo
mkdir -p "$R/deploy" "$R/web/dashboard" "$T/dbin"
cp "$root/deploy/deploy.sh" "$R/deploy/"
printf 'deploy/*.env\ntarget/\nweb/\n' >"$R/.gitignore"
printf 'DEPLOY_HOST=nobody@example-host\nPORT=18090\nFEATURES=\n' >"$R/deploy/dt.env"
# shellcheck disable=SC2016 # the stub expands $*, not this script
for tool in pnpm scp; do printf '#!/usr/bin/env bash\necho "%s $*" >>"$STUB/dlog"\n' "$tool" >"$T/dbin/$tool"; done
cat >"$T/dbin/cargo" <<'EOF'
#!/usr/bin/env bash
echo "cargo KARB_VERSION=${KARB_VERSION-unset} $*" >>"$STUB/dlog"
EOF
cat >"$T/dbin/ssh" <<'EOF'
#!/usr/bin/env bash
shift
if [[ $1 == mktemp ]]; then echo /tmp/karb-deploy.stub; exit 0; fi
echo "ssh $*" >>"$STUB/dlog"
cat >/dev/null
EOF
chmod +x "$T/dbin/"*
g() { git -C "$R" -c user.name=test -c user.email=test@example.invalid "$@" >/dev/null 2>&1; }
dep() { : >"$T/dlog"; PATH=$T/dbin:$PATH bash "$R/deploy/deploy.sh" onprem dt >"$T/out" 2>&1; echo $?; }
g init -q
g add -A
g commit -qm one
check "untagged tree refused (exit 4)" [ "$(dep)" = 4 ]
check "nothing built for an untagged tree" [ ! -s "$T/dlog" ]
g tag v0.9.0
echo change >"$R/README"
check "dirty tree refused (exit 4)" [ "$(dep)" = 4 ]
rm "$R/README"
check "tagged clean tree deploys" [ "$(dep)" = 0 ]
check "binary built with the tag as its version" grep -q 'cargo KARB_VERSION=v0.9.0 build' "$T/dlog"
check "host runs karb-ctl deploy with label and version" grep -q 'ssh bash -s -- dt /tmp/karb-deploy.stub v0.9.0-f.min v0.9.0' "$T/dlog"
echo 'PRODUCTION=0' >>"$R/deploy/dt.env"
echo change >"$R/README"
check "lab site (PRODUCTION=0) deploys a dirty tree" [ "$(dep)" = 0 ]
check "dirty lab build: no label, no version" grep -q 'ssh bash -s -- dt /tmp/karb-deploy.stub  $' "$T/dlog"
# --- migrate-ground-to-karb (FD-33, #130) ---------------------------------------
# A fresh host on the ground layout in its own root; the same stubs serve both.
mig=$root/deploy/migrate-ground-to-karb
M=$T/mig
mkbin k100 v1.0.0
mkbin k100-broken v1.0.0 broken
printf '#!/usr/bin/env bash\necho "ground 0.8.0"\n' >"$T/old.bin"
chmod +x "$T/old.bin"
# mkhost: the layout ground-ctl left behind, sites m1 and m2.
mkhost() {
	rm -rf "$M"
	local e=$M/etc/ground l=$M/lib/ground p=$M/var/lib/private s
	mkdir -p "$e" "$l/versions" "$l/sites" "$l/units" "$p/ground" "$p/ground-backups" "$M/systemd" "$M/sbin"
	printf '# site host port\nm1 m1.example 18091\nm2 m2.example 18092\n' >"$e/instances"
	cp "$T/old.bin" "$l/versions/ground-v0.8.0"
	for s in m1 m2; do
		printf 'data_dir = "/var/lib/ground/%s"\nbind = "127.0.0.1:1809x"\n' "$s" >"$e/$s.toml"
		chmod 0600 "$e/$s.toml"
		mkdir -p "$e/$s.d" "$p/ground/$s" "$p/ground-backups/$s"
		printf 'KEY\n' >"$e/$s.d/kavenegar.key"
		printf 'SQLite format 3\nold data of %s\n' "$s" >"$p/ground/$s/ground.db"
		printf 'old backup of %s\n' "$s" >"$p/ground-backups/$s/ground-20261201T000000Z.db"
		ln -s "$l/versions/ground-v0.8.0" "$l/sites/$s"
	done
	printf 'a\nb\nc\n' >"$l/sites/m1.previous"
	ln -s "$p/ground" "$M/var/lib/ground"
	rm -f "$T/running-karb-hub"
	# mkhost hub: a Bale hub as #138 left it.
	if [[ ${1:-} == hub ]]; then
		mkdir -p "$M/etc/bale-hub" "$p/ground-hub" "$l/hub/versions"
		printf 'db_path = "/var/lib/ground-hub/hub.db"\nbale_token_file = "/run/credentials/ground-hub.service/bale_token"\nallowed_users = ["1"]\n' >"$M/etc/bale-hub/hub.toml"
		chmod 0600 "$M/etc/bale-hub/hub.toml"
		printf 'TOKEN\n' >"$M/etc/bale-hub/bale.token"
		printf 'SQLite format 3\nthe founder link\n' >"$p/ground-hub/hub.db"
		printf '#!/usr/bin/env bash\necho "ground-hub 0.8.0"\n' >"$l/hub/versions/ground-hub-v0.8.0"
		ln -s "$l/hub/versions/ground-hub-v0.8.0" "$l/hub/current"
		echo '[Service]' >"$M/systemd/ground-hub.service"
		ln -s "$p/ground-hub" "$M/var/lib/ground-hub"
	fi
	: >"$T/log"
}
mrun() {
	GROUND_ETC=$M/etc/ground KARB_ETC=$M/etc/karb GROUND_LIB=$M/lib/ground KARB_LIB=$M/lib/karb \
		KARB_STATE=$M/var/lib/private VAR_LIB=$M/var/lib SYSTEMD_DIR=$M/systemd SBIN_DIR=$M/sbin HUB_ETC=$M/etc/bale-hub \
		bash "$mig" "$@" >"$T/out" 2>&1
}
mdb() { cat "$M/var/lib/private/karb/$1/karb.db"; }

mkhost
check "migrate: dry run" mrun "$T/k100.bin" v1.0.0
check "migrate: dry run prints the plan" grep -q 'move .*/etc/ground -> .*/etc/karb' "$T/out"
check "migrate: dry run changes nothing" [ -d "$M/etc/ground" -a ! -e "$M/etc/karb" ]
check "migrate: dry run touches no unit" [ ! -s "$T/log" ]
check "migrate: refuses a binary that is not karb" not mrun --apply "$T/old.bin" v0.8.0
check "migrate: refused before stopping anything" [ ! -s "$T/log" ]
check "migrate: apply" mrun --apply "$T/k100.bin" v1.0.0
check "migrate: config moved, data_dir rewritten" grep -q '^data_dir = "/var/lib/karb/m1"' "$M/etc/karb/m1.toml"
check "migrate: config stays 0600" [ "$(stat -c %a "$M/etc/karb/m1.toml" 2>/dev/null || stat -f %Lp "$M/etc/karb/m1.toml")" = 600 ]
check "migrate: keys moved" [ "$(cat "$M/etc/karb/m2.d/kavenegar.key")" = KEY ]
check "migrate: old layout gone" [ ! -e "$M/etc/ground" -a ! -e "$M/lib/ground" -a ! -e "$M/var/lib/private/ground" ]
check "migrate: database renamed, data kept" grep -q 'old data of m1' "$M/var/lib/private/karb/m1/karb.db"
check "migrate: no ground.db left" [ ! -e "$M/var/lib/private/karb/m1/ground.db" ]
check "migrate: karb served it" grep -q 'migrated by k100' "$M/var/lib/private/karb/m2/karb.db"
check "migrate: backups renamed" [ -f "$M/var/lib/private/karb-backups/m1/karb-20261201T000000Z.db" ]
check "migrate: pre-migration copy kept" grep -q 'old data of m2' "$M/var/lib/private/"ground-to-karb-*/m2/ground.db
check "migrate: pre-migration config kept" grep -q '/var/lib/ground/m1' "$M/var/lib/private/"ground-to-karb-*/etc/m1.toml
check "migrate: sites point at the karb binary" [ "$(readlink "$M/lib/karb/sites/m1")" = "$M/lib/karb/versions/karb-v1.0.0" ]
check "migrate: ground-era rollback file set aside" [ -f "$M/lib/karb/sites/m1.previous.ground" -a ! -e "$M/lib/karb/sites/m1.previous" ]
check "migrate: units installed" cmp -s "$root/deploy/karb.service" "$M/systemd/karb@.service"
check "migrate: units staged for karb-ctl" [ -f "$M/lib/karb/units/karb-backup@.timer" ]
check "migrate: recovery unit installed" cmp -s "$root/deploy/karb-recover@.service" "$M/systemd/karb-recover@.service"
check "migrate: recovery unit staged" [ -f "$M/lib/karb/units/karb-recover@.service" ]
check "migrate: karb-ctl installed" [ -x "$M/sbin/karb-ctl" ]
check "migrate: dangling ground link removed" [ ! -L "$M/var/lib/ground" ]
check "migrate: ground stopped before karb started" awk '/stop ground@m1.service/ { s = NR } /start karb@m1.service/ { k = NR } END { exit !(s && k && s < k) }' "$T/log"
check "migrate: ground timer disabled" grep -q 'disable --now ground-backup@m1.timer' "$T/log"
check "migrate: karb timer enabled" grep -q 'enable --now karb-backup@m2.timer' "$T/log"
check "migrate: checked /healthz" grep -q 'curl .*http://127.0.0.1:18092/healthz' "$T/log"
check "migrate: prints the rollback" grep -q 'mv .*/etc/karb .*/etc/ground' "$T/out"
check "migrate: rollback restores the pre-migration database" grep -q 'cp -p .*ground-to-karb-.*/m1/ground.db\*' "$T/out"
check "migrate: rollback repoints the old binary" grep -q "ln -sfn $M/lib/ground/versions/ground-v0.8.0 $M/lib/ground/sites/m1" "$T/out"
check "migrate: names the backup-send follow-up" grep -q 'karbaft-backup-send' "$T/out"
before=$(mdb m1)
check "migrate: second run is a no-op" mrun --apply "$T/k100.bin" v1.0.0
check "migrate: second run says so" grep -q 'already on the karb layout' "$T/out"
check "migrate: second run leaves the data" [ "$(mdb m1)" = "$before" ]
check "migrate: karb-ctl reads the new layout" env KARB_ETC="$M/etc/karb" KARB_LIB="$M/lib/karb" KARB_STATE="$M/var/lib/private" \
	bash "$root/deploy/karb-ctl" status m1
mkdir -p "$M/etc/ground"
check "migrate: both layouts refused" not mrun --apply "$T/k100.bin" v1.0.0
check "migrate: says both exist" grep -q 'both layouts exist' "$T/out"
mkhost
sed -i.bak 's#/var/lib/ground/m2#/srv/m2#' "$M/etc/ground/m2.toml"
check "migrate: unknown data_dir refused" not mrun --apply "$T/k100.bin" v1.0.0
check "migrate: unknown data_dir: nothing moved" [ -d "$M/etc/ground" -a ! -s "$T/log" ]
mkhost
check "migrate: a karb that never gets healthy fails" not mrun --apply "$T/k100-broken.bin" v1.0.0
check "migrate: failure prints the rollback" grep -q 'Rollback' "$T/out"
check "migrate: failure keeps the data" grep -q 'old data of m1' "$M/var/lib/private/karb/m1/karb.db"
check "migrate: no arguments is usage" not mrun

# The Bale hub moves too: its hub.db (the founder's link) must survive.
mkhost hub
check "migrate hub: needs the hub binary" not mrun --apply "$T/k100.bin" v1.0.0
check "migrate hub: refused before stopping anything" [ ! -s "$T/log" -a -d "$M/etc/ground" ]
check "migrate hub: refuses a hub reporting another version" not mrun --apply "$T/k100.bin" v1.0.0 "$T/h1.bin" v9.9.9
check "migrate hub: dry run" mrun "$T/k100.bin" v1.0.0 "$T/h1.bin" v0.9.0
check "migrate hub: dry run plans the hub" grep -q 'move .*/ground-hub -> .*/karb-hub' "$T/out"
check "migrate hub: dry run touches nothing" [ ! -s "$T/log" -a -d "$M/var/lib/private/ground-hub" ]
check "migrate hub: apply" mrun --apply "$T/k100.bin" v1.0.0 "$T/h1.bin" v0.9.0
check "migrate hub: hub.db survives" grep -q 'the founder link' "$M/var/lib/private/karb-hub/hub.db"
check "migrate hub: old state gone" [ ! -e "$M/var/lib/private/ground-hub" -a ! -L "$M/var/lib/ground-hub" ]
check "migrate hub: db_path rewritten" grep -q '^db_path = "/var/lib/karb-hub/hub.db"' "$M/etc/bale-hub/hub.toml"
check "migrate hub: token path rewritten" grep -q '^bale_token_file = "/run/credentials/karb-hub.service/bale_token"' "$M/etc/bale-hub/hub.toml"
check "migrate hub: rest of hub.toml kept" grep -q '^allowed_users = \["1"\]' "$M/etc/bale-hub/hub.toml"
check "migrate hub: hub.toml stays 0600" [ "$(stat -c %a "$M/etc/bale-hub/hub.toml" 2>/dev/null || stat -f %Lp "$M/etc/bale-hub/hub.toml")" = 600 ]
check "migrate hub: token untouched" [ "$(cat "$M/etc/bale-hub/bale.token")" = TOKEN ]
check "migrate hub: pre-migration hub.db kept" grep -q 'the founder link' "$M/var/lib/private/"ground-to-karb-*/hub/hub.db
check "migrate hub: pre-migration hub.toml kept" grep -q 'ground-hub' "$M/var/lib/private/"ground-to-karb-*/hub/hub.toml
check "migrate hub: current is the karb hub" [ "$(readlink "$M/lib/karb/hub/current")" = "$M/lib/karb/hub/versions/karb-hub-v0.9.0" ]
check "migrate hub: old hub binary kept" [ -f "$M/lib/karb/hub/versions/ground-hub-v0.8.0" ]
check "migrate hub: unit installed" cmp -s "$root/deploy/karb-hub.service" "$M/systemd/karb-hub.service"
check "migrate hub: ground-hub stopped first" awk '/stop ground-hub.service/ { h = NR } /stop ground@m1.service/ { s = NR } END { exit !(h && s && h < s) }' "$T/log"
check "migrate hub: ground-hub disabled" grep -q 'disable ground-hub.service' "$T/log"
check "migrate hub: karb-hub started after the sites" awk '/start karb@m2.service/ { s = NR } /start karb-hub.service/ { h = NR } END { exit !(h && s && s < h) }' "$T/log"
check "migrate hub: karb-hub running" [ -f "$T/running-karb-hub" ]
check "migrate hub: rollback moves the hub state back" grep -q 'mv .*/karb-hub .*/ground-hub$' "$T/out"
check "migrate hub: rollback restores hub.toml" grep -q 'cp -p .*/hub/hub.toml .*/etc/bale-hub/hub.toml' "$T/out"
check "migrate hub: rollback repoints the old hub" grep -q "ln -sfn $M/lib/ground/hub/versions/ground-hub-v0.8.0 $M/lib/ground/hub/current" "$T/out"
check "migrate hub: rollback starts ground-hub" grep -q 'enable --now ground-hub.service' "$T/out"
check "migrate hub: karb-ctl hub-status reads it" env KARB_ETC="$M/etc/karb" KARB_LIB="$M/lib/karb" KARB_STATE="$M/var/lib/private" SYSTEMD_DIR="$M/systemd" \
	bash "$root/deploy/karb-ctl" hub-status
check "migrate hub: second run is a no-op" mrun --apply "$T/k100.bin" v1.0.0 "$T/h1.bin" v0.9.0
check "migrate hub: still there after the no-op" grep -q 'the founder link' "$M/var/lib/private/karb-hub/hub.db"
mkhost hub
check "migrate hub: a hub that fails its check fails the run" not mrun --apply "$T/k100.bin" v1.0.0 "$T/h2.bin" v0.9.1
check "migrate hub: that failure prints the hub rollback" grep -q 'enable --now ground-hub.service' "$T/out"
check "migrate hub: that failure keeps hub.db" grep -q 'the founder link' "$M/var/lib/private/karb-hub/hub.db"
mkhost hub
sed -i.bak 's#/var/lib/ground-hub/hub.db#/srv/hub.db#' "$M/etc/bale-hub/hub.toml"
check "migrate hub: unknown db_path refused" not mrun --apply "$T/k100.bin" v1.0.0 "$T/h1.bin" v0.9.0
check "migrate hub: unknown db_path: nothing moved" [ ! -s "$T/log" -a -d "$M/var/lib/private/ground-hub" ]

if ((fails)); then
	echo "$fails karb-ctl test(s) failed" >&2
	exit 1
fi
echo "karb-ctl ok"
