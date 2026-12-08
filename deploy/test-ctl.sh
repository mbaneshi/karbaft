#!/usr/bin/env bash
# Exercises every ground-ctl command in a temporary root, with stub
# systemctl, systemd-run and curl and stub `ground` binaries. Touches no
# real unit, port or host. Run: bash deploy/test-ctl.sh
set -euo pipefail
root=$(CDPATH='' cd -- "$(dirname "$0")/.." && pwd)
ctl=$root/deploy/ground-ctl
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT

export GROUND_ETC=$T/etc/ground GROUND_LIB=$T/lib/ground GROUND_STATE=$T/var/lib/private
export SYSTEMD_DIR=$T/etc/systemd/system SYSTEMCTL=$T/bin/systemctl SYSTEMD_RUN=$T/bin/systemd-run
export CURL=$T/bin/curl READY_TIMEOUT=3 READY_INTERVAL=0 REQUIRE_ROOT=0 STUB=$T
mkdir -p "$T/bin" "$T/ready" "$GROUND_ETC" "$T/traefik" "$GROUND_LIB/units"
cp "$root/deploy/ground.service" "$GROUND_LIB/units/ground@.service"
cp "$root/deploy/ground-backup@.service" "$root/deploy/ground-backup@.timer" "$GROUND_LIB/units/"

printf '# site host port\nalpha alpha.example 18081\nbeta beta.example 18082\n' >"$GROUND_ETC/instances"
echo "TRAEFIK_DYNAMIC=$T/traefik" >"$GROUND_ETC/ctl.env"

# A stub `ground` per version. `serve` "migrates" by appending a line to the
# database, then reports ready unless its version is broken.
mkbin() {
	cat >"$T/$1.bin" <<EOF
#!/usr/bin/env bash
set -eu
version=$1
case \$1 in
serve)
	db=\$GROUND_STATE/ground/\$2/ground.db
	mkdir -p "\$(dirname "\$db")"
	[[ -f \$db ]] || echo "SQLite format 3" >"\$db"
	echo "migrated by \$version" >>"\$db"
	[[ \$version == *broken* ]] || touch "\$STUB/ready/\$2" ;;
*) echo "ground \$version \$*" ;;
esac
EOF
	chmod +x "$T/$1.bin"
}
mkbin v1
mkbin v2
mkbin v3-broken

# systemctl: logs every call; start/restart runs the site's pinned binary;
# the backup unit copies the database like `ground backup --dir` would.
cat >"$T/bin/systemctl" <<'EOF'
#!/usr/bin/env bash
set -eu
echo "systemctl $*" >>"$STUB/log"
unit=${2:-}
case $1 in
start | restart)
	case $unit in
	ground-backup@*.service)
		s=${unit#ground-backup@}; s=${s%.service}
		n=$(($(cat "$STUB/backups" 2>/dev/null || echo 0) + 1)); echo "$n" >"$STUB/backups"
		d=$GROUND_STATE/ground-backups/$s; mkdir -p "$d"
		cp "$GROUND_STATE/ground/$s/ground.db" "$d/ground-20261208T$(printf %06d "$n")Z.db" ;;
	ground@*.service)
		s=${unit#ground@}; s=${s%.service}
		rm -f "$STUB/ready/$s"; touch "$STUB/running-$s"
		"$GROUND_LIB/sites/$s" serve "$s" ;;
	esac ;;
stop)
	s=${unit#ground@}; s=${s%.service}; rm -f "$STUB/ready/$s" "$STUB/running-$s" ;;
disable)
	unit=${3:-}; s=${unit#ground@}; s=${s%.service}; rm -f "$STUB/ready/$s" "$STUB/running-$s" ;;
is-active)
	s=${unit#ground@}; s=${s%.service}
	if [[ -f $STUB/running-$s ]]; then echo active; else echo inactive; exit 3; fi ;;
list-units) cat "$STUB/units-listed" 2>/dev/null || true ;;
esac
EOF
cat >"$T/bin/systemd-run" <<'EOF'
#!/usr/bin/env bash
echo "systemd-run $*" >>"$STUB/log"
EOF
# curl: 200 when the site behind the port reports ready, 503 otherwise.
cat >"$T/bin/curl" <<'EOF'
#!/usr/bin/env bash
url=${*: -1}; port=${url#http://127.0.0.1:}; port=${port%%/*}
s=$(awk -v p="$port" '$3 == p { print $1 }' "$GROUND_ETC/instances")
if [[ -f $STUB/ready/$s ]]; then printf 200; else printf 503; fi
EOF
chmod +x "$T/bin/"*

fails=0
ok() { echo "ok   $*"; }
bad() { echo "FAIL $*" >&2; fails=$((fails + 1)); }
check() { local what=$1; shift; if "$@"; then ok "$what"; else bad "$what"; fi; }
not() { ! "$@"; }
run() { bash "$ctl" "$@" >"$T/out" 2>&1; }
link() { readlink "$GROUND_LIB/sites/$1" 2>/dev/null || true; }
db() { cat "$GROUND_STATE/ground/$1/ground.db"; }

# --- provision ---------------------------------------------------------------
check "provision alpha" run provision alpha "$T/v1.bin" v1
check "alpha pinned to v1" [ "$(link alpha)" = "$GROUND_LIB/versions/ground-v1" ]
check "alpha ready" [ -f "$T/ready/alpha" ]
check "config written" grep -q 'bind = "127.0.0.1:18081"' "$GROUND_ETC/alpha.toml"
check "units installed" cmp -s "$GROUND_LIB/units/ground@.service" "$SYSTEMD_DIR/ground@.service"
check "unit runs the site's symlink" grep -q '^ExecStart=/usr/local/lib/ground/sites/%i serve' "$SYSTEMD_DIR/ground@.service"
check "backup timer enabled" grep -q 'enable --now ground-backup@alpha.timer' "$T/log"
# The generated route equals the documented template with the values filled in.
sed -e '/^#/d' -e '/regex:/s/HOST/alpha\\\\.example/' -e 's/SITE/alpha/g' -e 's/HOST/alpha.example/g' -e 's/PORT/18081/g' \
	"$root/deploy/traefik/ground-instance.yml.example" >"$T/want.yml"
check "traefik route matches the template" diff <(sed 1d "$T/traefik/ground-alpha.yml") "$T/want.yml"
check "provision twice refused" not run provision alpha "$T/v1.bin" v1
echo 'custom = 1' >>"$GROUND_ETC/alpha.toml"

check "provision beta" run provision beta "$T/v1.bin" v1
check "beta shares the v1 file" [ "$(link beta)" = "$GROUND_LIB/versions/ground-v1" ]

echo "# hand-written" >"$T/traefik/ground-gamma.yml"
printf 'gamma gamma.example 18083\n' >>"$GROUND_ETC/instances"
check "foreign route blocks provision" not run provision gamma "$T/v1.bin" v1
check "foreign route kept" grep -q 'hand-written' "$T/traefik/ground-gamma.yml"

# --- inventory -----------------------------------------------------------------
check "unknown site refused" not run backup nope
check "bad site name refused" not run backup 'Bad_Name'
printf 'delta delta.example 18081\n' >>"$GROUND_ETC/instances"
check "duplicate port refused" not run backup alpha
sed -i.bak '/^delta /d' "$GROUND_ETC/instances"

# --- status --------------------------------------------------------------------
check "status" run status
check "status shows alpha on v1, ready" grep -Eq '^alpha +alpha.example +active +ground-v1 +200' "$T/out"

# --- backup --------------------------------------------------------------------
check "backup" run backup alpha
first=$(tail -1 "$T/out")
check "backup prints the new file" [ -f "$first" ]

# --- upgrade -------------------------------------------------------------------
check "upgrade alpha to v2" run upgrade alpha "$T/v2.bin" v2
check "alpha on v2" [ "$(link alpha)" = "$GROUND_LIB/versions/ground-v2" ]
check "beta still on v1" [ "$(link beta)" = "$GROUND_LIB/versions/ground-v1" ]
check "alpha database migrated by v2" grep -q 'migrated by v2' "$GROUND_STATE/ground/alpha/ground.db"
check "config never overwritten" grep -q 'custom = 1' "$GROUND_ETC/alpha.toml"
check "versions are immutable" not run upgrade alpha "$T/v1.bin" v2
check "same version is a no-op" run upgrade alpha "$T/v2.bin" v2

# --- failed upgrade rolls back the binary and the database ----------------------
before=$(db alpha)
check "upgrade to a broken build fails" not run upgrade alpha "$T/v3-broken.bin" v3-broken
check "it says it rolled back" grep -q 'rolled back' "$T/out"
check "alpha back on v2" [ "$(link alpha)" = "$GROUND_LIB/versions/ground-v2" ]
check "alpha ready again" [ -f "$T/ready/alpha" ]
# The pre-upgrade database came back; v2 restarting on it adds one line.
check "pre-upgrade database restored" [ "$(db alpha)" = "$(printf '%s\nmigrated by v2' "$before")" ]
check "broken database kept aside" grep -lq 'migrated by v3-broken' "$GROUND_STATE/ground/alpha/"ground.db.before-*
check "beta untouched" [ "$(link beta)" = "$GROUND_LIB/versions/ground-v1" ]

# --- restore -------------------------------------------------------------------
check "restore refuses a non-database" not run restore alpha "$GROUND_ETC/instances"
check "restore alpha" run restore alpha "$first"
check "restored database is the backup" [ "$(db alpha)" = "$(printf '%s\nmigrated by v2' "$(cat "$first")")" ]
check "restore took a safety backup first" grep -q 'safety backup' "$T/out"

# --- exec ----------------------------------------------------------------------
check "exec" run exec alpha -- audit verify --config /etc/ground/alpha.toml
check "exec runs as the site's user" grep -q 'systemd-run .*User=ground-alpha .*/sites/alpha audit verify' "$T/log"

# --- units guard ---------------------------------------------------------------
echo "# changed" >>"$GROUND_LIB/units/ground@.service"
printf 'ground@legacy.service loaded active running ground site legacy\n' >"$T/units-listed"
check "new units refused while a site has no pinned binary" not run upgrade beta "$T/v2.bin" v2
check "beta still on v1 after the refusal" [ "$(link beta)" = "$GROUND_LIB/versions/ground-v1" ]
rm "$T/units-listed"
check "new units installed once every site is pinned" run upgrade beta "$T/v2.bin" v2
check "changed unit installed" grep -q '# changed' "$SYSTEMD_DIR/ground@.service"

# --- remove --------------------------------------------------------------------
check "remove alpha" run remove alpha
check "alpha unit disabled" grep -q 'disable --now ground@alpha.service' "$T/log"
check "alpha timer disabled" grep -q 'disable --now ground-backup@alpha.timer' "$T/log"
check "alpha route gone" [ ! -e "$T/traefik/ground-alpha.yml" ]
check "alpha data kept" [ -f "$GROUND_STATE/ground/alpha/ground.db" ]
check "alpha backups kept" [ -f "$first" ]
check "alpha config kept" [ -f "$GROUND_ETC/alpha.toml" ]
check "beta route kept" [ -f "$T/traefik/ground-beta.yml" ]

check "usage on no command" not run
if ((fails)); then
	echo "$fails ground-ctl test(s) failed" >&2
	exit 1
fi
echo "ground-ctl ok"
