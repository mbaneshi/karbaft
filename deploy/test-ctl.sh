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
export HUB_LEGACY_BIN=$T/legacy/ground-hub HUB_SETTLE=0
mkdir -p "$T/bin" "$T/ready" "$GROUND_ETC" "$T/traefik" "$GROUND_LIB/units"
cp "$root/deploy/ground.service" "$GROUND_LIB/units/ground@.service"
cp "$root/deploy/ground-backup@.service" "$root/deploy/ground-backup@.timer" "$GROUND_LIB/units/"

printf '# site host port\nalpha alpha.example 18081\nbeta beta.example 18082\n' >"$GROUND_ETC/instances"
echo "TRAEFIK_DYNAMIC=$T/traefik" >"$GROUND_ETC/ctl.env"

# A stub `ground` per build: mkbin <name> [reported version] [broken|badaudit].
# `serve` "migrates" by appending a line to the database, then reports ready
# unless the build is broken; `audit verify` fails for a badaudit build.
mkbin() {
	printf '#!/usr/bin/env bash\nset -eu\nname=%s version=%s mode=%s\n' "$1" "${2:-$1}" "${3:-}" >"$T/$1.bin"
	cat >>"$T/$1.bin" <<'EOF'
# A credential path is <dir named for the site>/config.
site_of() { local b; b=$(basename "$1" .toml); [[ $b != config ]] || b=$(basename "$(dirname "$1")"); echo "$b"; }
case $1 in
serve)
	db=$GROUND_STATE/ground/$2/ground.db
	mkdir -p "$(dirname "$db")"
	[[ -f $db ]] || echo "SQLite format 3" >"$db"
	echo "migrated by $name" >>"$db"
	[[ $mode == broken ]] || touch "$STUB/ready/$2" ;;
--version) echo "ground ${version#v}" ;;
health) [[ -f $STUB/ready/$(site_of "$3") ]] ;;
audit) [[ $mode != badaudit ]] && echo "ok: 1 events" ;;
keycheck) [[ $(cat "$CREDENTIALS_DIRECTORY/keys_kavenegar.key") == KEY ]] ;;
*) echo "ground $name $*" ;;
esac
EOF
	chmod +x "$T/$1.bin"
}
mkbin v1
mkbin v2
mkbin v3-broken v3 broken
mkbin t020 v0.2.0
mkbin t030 v0.3.0 broken
mkbin t040 v0.4.0 badaudit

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
	ground-hub.service)
		# Like the unit: ExecStartPre `check`, then the hub through the
		# symlink. A manual restart resets NRestarts, as systemd does.
		rm -f "$STUB/running-ground-hub"; echo 0 >"$STUB/hub-nrestarts"
		"$GROUND_LIB/hub/current" check || exit 1
		"$GROUND_LIB/hub/current" mode >"$STUB/hub-mode"
		touch "$STUB/running-ground-hub" ;;
	esac ;;
show)
	# A crash-looping hub is restarted by systemd between two reads.
	n=$(cat "$STUB/hub-nrestarts" 2>/dev/null || echo 0)
	if [[ $(cat "$STUB/hub-mode" 2>/dev/null) == crashloop ]]; then n=$((n + 1)); echo "$n" >"$STUB/hub-nrestarts"; fi
	echo "$n" ;;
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
# systemd-run: logs, then runs the command after the options.
cat >"$T/bin/systemd-run" <<'EOF'
#!/usr/bin/env bash
echo "systemd-run $*" >>"$STUB/log"
while (($#)); do
	case $1 in
	-p) case $2 in
		LoadCredential=config:*) cred=${2#LoadCredential=config:} ;;
		LoadCredential=keys:*) keys=${2#LoadCredential=keys:} ;;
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
fi
exec "$@"
EOF
# curl: the site behind the port answers when it reports ready. /readyz
# prints the code (-w); any other page fails like `curl -f` when not ready.
cat >"$T/bin/curl" <<'EOF'
#!/usr/bin/env bash
url=${*: -1}; port=${url#http://127.0.0.1:}; path=/${port#*/}; port=${port%%/*}
s=$(awk -v p="$port" '$3 == p { print $1 }' "$GROUND_ETC/instances")
if [[ $path == /readyz ]]; then
	if [[ -f $STUB/ready/$s ]]; then printf 200; else printf 503; fi
else
	echo "curl $*" >>"$STUB/log"
	[[ -f $STUB/ready/$s ]] || exit 22
fi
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
check "config is root-only 0600" [ "$(stat -c %a "$GROUND_ETC/alpha.toml" 2>/dev/null || stat -f %Lp "$GROUND_ETC/alpha.toml")" = 600 ]
check "service unit loads the config as a credential" grep -q '^LoadCredential=config:/etc/ground/%i.toml' "$SYSTEMD_DIR/ground@.service"
# shellcheck disable=SC2016 # the literal unit text, not an expansion
check "service reads the credential" grep -q -- '--config ${CREDENTIALS_DIRECTORY}/config' "$SYSTEMD_DIR/ground@.service"
check "backup unit loads the config as a credential" grep -q '^LoadCredential=config:/etc/ground/%i.toml' "$SYSTEMD_DIR/ground-backup@.service"
# shellcheck disable=SC2016
check "backup reads the credential" grep -q -- '--config ${CREDENTIALS_DIRECTORY}/config' "$SYSTEMD_DIR/ground-backup@.service"
check "service unit loads the key directory as a credential" grep -q '^LoadCredential=keys:/etc/ground/%i.d$' "$SYSTEMD_DIR/ground@.service"
check "provision creates the key directory" [ -d "$GROUND_ETC/alpha.d" ]
check "key directory is root-only 0700" [ "$(stat -c %a "$GROUND_ETC/alpha.d" 2>/dev/null || stat -f %Lp "$GROUND_ETC/alpha.d")" = 700 ]
check "provision creates every listed site's key directory" [ -d "$GROUND_ETC/beta.d" ]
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

# --- upgrade keeps keys, recreates a missing key directory -------------------------
printf 'KEY\n' >"$GROUND_ETC/alpha.d/kavenegar.key"
chmod 0600 "$GROUND_ETC/alpha.d/kavenegar.key"
rm -r "$GROUND_ETC/beta.d"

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
check "upgrade keeps the keys" [ "$(cat "$GROUND_ETC/alpha.d/kavenegar.key")" = KEY ]
check "upgrade recreates a missing key directory" [ -d "$GROUND_ETC/beta.d" ]
check "keys never printed" not grep -q KEY "$T/out"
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
check "exec runs as the site's user" grep -q 'systemd-run .*User=ground-alpha ' "$T/log"
check "exec runs the site's pinned binary" grep -q '/sites/alpha audit verify --config /etc/ground/alpha.toml$' "$T/log"
check "exec passes the config as a credential" grep -q 'systemd-run .*-p LoadCredential=config:.*/alpha.toml' "$T/log"
check "exec passes the command's output" grep -q '^ok: 1 events' "$T/out"
check "exec passes the key directory as a credential" grep -q 'systemd-run .*-p LoadCredential=keys:.*/alpha.d' "$T/log"
check "exec sees the key as keys_<file>" run exec alpha -- keycheck

# --- units guard ---------------------------------------------------------------
echo "# changed" >>"$GROUND_LIB/units/ground@.service"
printf 'ground@legacy.service loaded active running ground site legacy\n' >"$T/units-listed"
check "new units refused while a site has no pinned binary" not run upgrade beta "$T/v2.bin" v2
check "beta still on v1 after the refusal" [ "$(link beta)" = "$GROUND_LIB/versions/ground-v1" ]
rm "$T/units-listed"
check "new units installed once every site is pinned" run upgrade beta "$T/v2.bin" v2
check "changed unit installed" grep -q '# changed' "$SYSTEMD_DIR/ground@.service"

# --- H0-14: deploy by tag, smoke, rollback -------------------------------------
check "upgrade beta to tag v0.2.0" run upgrade beta "$T/t020.bin" v0.2.0
check "smoke with the right version" run smoke beta v0.2.0
check "smoke checked the home page" grep -q 'curl .*Host: beta.example.*http://127.0.0.1:18082/' "$T/log"
check "smoke fails on a wrong version" not run smoke beta v0.1.9
before=$(db beta)
check "upgrade to a broken tag fails" not run upgrade beta "$T/t030.bin" v0.3.0
check "broken tag rolled back to v0.2.0" [ "$(link beta)" = "$GROUND_LIB/versions/ground-v0.2.0" ]
check "broken tag: pre-upgrade database back" [ "$(db beta)" = "$(printf '%s\nmigrated by t020' "$before")" ]
check "deploy of a broken tag fails" not run deploy beta "$T/t030.bin" v0.3.0 v0.3.0
check "deploy of a broken tag leaves v0.2.0" [ "$(link beta)" = "$GROUND_LIB/versions/ground-v0.2.0" ]
before=$(db beta)
check "deploy that fails its smoke" not run deploy beta "$T/t040.bin" v0.4.0 v0.4.0
check "it redeployed the previous version" grep -q 'redeploying the previous version' "$T/out"
check "smoke failure: back on v0.2.0" [ "$(link beta)" = "$GROUND_LIB/versions/ground-v0.2.0" ]
check "smoke failure: pre-upgrade database back" [ "$(db beta)" = "$(printf '%s\nmigrated by t020' "$before")" ]
check "smoke failure: the newer database kept aside" grep -lq 'migrated by t040' "$GROUND_STATE/ground/beta/"ground.db.before-*
check "beta ready after the rollback" [ -f "$T/ready/beta" ]
check "rollback is used once" not run rollback beta
check "deploy of a good tag" run deploy beta "$T/t020.bin" v0.2.0 v0.2.0
check "alpha untouched by beta's deploys" [ "$(link alpha)" = "$GROUND_LIB/versions/ground-v2" ]

# --- remove --------------------------------------------------------------------
check "remove alpha" run remove alpha
check "alpha unit disabled" grep -q 'disable --now ground@alpha.service' "$T/log"
check "alpha timer disabled" grep -q 'disable --now ground-backup@alpha.timer' "$T/log"
check "alpha route gone" [ ! -e "$T/traefik/ground-alpha.yml" ]
check "alpha data kept" [ -f "$GROUND_STATE/ground/alpha/ground.db" ]
check "alpha backups kept" [ -f "$first" ]
check "alpha config kept" [ -f "$GROUND_ETC/alpha.toml" ]
check "alpha keys kept" [ -f "$GROUND_ETC/alpha.d/kavenegar.key" ]
check "beta route kept" [ -f "$T/traefik/ground-beta.yml" ]

# --- the Bale hub ----------------------------------------------------------------
# A stub `ground-hub` per build: mkhub <name> <reported version> [badcheck|crashloop].
mkhub() {
	printf '#!/usr/bin/env bash\nversion=%s mode=%s\n' "$2" "${3:-ok}" >"$T/$1.bin"
	cat >>"$T/$1.bin" <<'EOF'
case $1 in
--version) echo "ground-hub ${version#v}" ;;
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
hub() { readlink "$GROUND_LIB/hub/current" 2>/dev/null || true; }
sum12() { { sha256sum "$1" 2>/dev/null || shasum -a 256 "$1"; } | cut -c1-12; }
restarts() { grep -c 'restart ground-hub.service' "$T/log" || true; }
hubunit=$SYSTEMD_DIR/ground-hub.service

check "hub-upgrade without the hub installed is a no-op" run hub-upgrade "$T/h1.bin" v0.9.0
check "it says there is nothing to do" grep -q 'not installed here; nothing to do' "$T/out"
check "nothing installed for an absent hub" [ ! -e "$GROUND_LIB/hub" ]
check "hub-status without the hub" run hub-status
check "hub-status says not installed" grep -q 'hub: not installed' "$T/out"

# A host from before hub-upgrade: the unit runs /usr/local/bin/ground-hub.
mkdir -p "$T/legacy"
cp "$T/h0.bin" "$HUB_LEGACY_BIN"
sed '/^Exec/s#=/usr/local/lib/ground/hub/current #=/usr/local/bin/ground-hub #' "$root/deploy/ground-hub.service" >"$hubunit"
check "legacy unit runs /usr/local/bin/ground-hub" grep -q '^ExecStart=/usr/local/bin/ground-hub ' "$hubunit"
touch "$T/running-ground-hub"
check "hub-status on a legacy unit" run hub-status
check "hub-status names the legacy binary" grep -q '/usr/local/bin/ground-hub (before hub-upgrade)' "$T/out"
check "hub-upgrade refuses a binary reporting another version" not run hub-upgrade "$T/h1.bin" v0.9.9
check "version mismatch: unit not touched" grep -q '^ExecStart=/usr/local/bin/ground-hub ' "$hubunit"
check "version mismatch: no restart" [ "$(restarts)" = 0 ]
check "hub-upgrade a legacy host to v0.9.0" run hub-upgrade "$T/h1.bin" v0.9.0
check "hub on v0.9.0" [ "$(hub)" = "$GROUND_LIB/hub/versions/ground-hub-v0.9.0" ]
check "unit migrated to the repo's unit" cmp -s "$hubunit" "$root/deploy/ground-hub.service"
check "migrated unit runs the symlink, check included" [ "$(grep -c '^Exec[A-Za-z]*=/usr/local/lib/ground/hub/current ' "$hubunit")" = 2 ]
check "daemon-reload after the unit change" grep -q 'daemon-reload' "$T/log"
check "legacy binary left alone" cmp -s "$HUB_LEGACY_BIN" "$T/h0.bin"
check "legacy binary adopted as a version" cmp -s "$GROUND_LIB/hub/versions/ground-hub-adopted-$(sum12 "$T/h0.bin")" "$T/h0.bin"
check "the version was checked without privileges" grep -q 'systemd-run .*DynamicUser=yes .*ground-hub-v0.9.0 --version' "$T/log"
check "hub restarted once" [ "$(restarts)" = 1 ]
check "hub running" [ -f "$T/running-ground-hub" ]
check "hub-upgrade again is a no-op" run hub-upgrade "$T/h1.bin" v0.9.0
check "no-op: no restart" [ "$(restarts)" = 1 ]
check "no-op: says so" grep -q 'hub already runs ground-hub-v0.9.0' "$T/out"
check "no-op: unit unchanged" cmp -s "$hubunit" "$root/deploy/ground-hub.service"
check "hub-status" run hub-status
check "hub-status shows v0.9.0, active, no restarts" grep -Eq '^active +ground-hub-v0.9.0 +0$' "$T/out"
check "hub versions are immutable" not run hub-upgrade "$T/h2.bin" v0.9.0

check "hub whose check fails is refused" not run hub-upgrade "$T/h2.bin" v0.9.1
check "it says it rolled back (check)" grep -q 'rolled back; the hub runs ground-hub-v0.9.0 again' "$T/out"
check "failed check: back on v0.9.0" [ "$(hub)" = "$GROUND_LIB/hub/versions/ground-hub-v0.9.0" ]
check "failed check: hub running again" [ -f "$T/running-ground-hub" ]
check "crash-looping hub is refused" not run hub-upgrade "$T/h3.bin" v0.9.2
check "it says it rolled back (crash loop)" grep -q 'rolled back; the hub runs ground-hub-v0.9.0 again' "$T/out"
check "crash loop: back on v0.9.0" [ "$(hub)" = "$GROUND_LIB/hub/versions/ground-hub-v0.9.0" ]
check "crash loop: hub running again" [ -f "$T/running-ground-hub" ]

rm "$T/running-ground-hub"
n=$(restarts)
check "hub-upgrade of a stopped hub" run hub-upgrade "$T/h0.bin" v0.8.0
check "stopped hub: switched" [ "$(hub)" = "$GROUND_LIB/hub/versions/ground-hub-v0.8.0" ]
check "stopped hub: left stopped" [ "$(restarts)" = "$n" ]
check "hub-upgrade needs two arguments" not run hub-upgrade "$T/h1.bin"

check "usage on no command" not run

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
echo "cargo GROUND_VERSION=${GROUND_VERSION-unset} $*" >>"$STUB/dlog"
EOF
cat >"$T/dbin/ssh" <<'EOF'
#!/usr/bin/env bash
shift
if [[ $1 == mktemp ]]; then echo /tmp/ground-deploy.stub; exit 0; fi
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
check "binary built with the tag as its version" grep -q 'cargo GROUND_VERSION=v0.9.0 build' "$T/dlog"
check "host runs ground-ctl deploy with label and version" grep -q 'ssh bash -s -- dt /tmp/ground-deploy.stub v0.9.0-f.min v0.9.0' "$T/dlog"
echo 'PRODUCTION=0' >>"$R/deploy/dt.env"
echo change >"$R/README"
check "lab site (PRODUCTION=0) deploys a dirty tree" [ "$(dep)" = 0 ]
check "dirty lab build: no label, no version" grep -q 'ssh bash -s -- dt /tmp/ground-deploy.stub  $' "$T/dlog"
if ((fails)); then
	echo "$fails ground-ctl test(s) failed" >&2
	exit 1
fi
echo "ground-ctl ok"
