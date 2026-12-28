#!/usr/bin/env bash
# Exercises deploy/karbaft-ops unprivileged, in a temporary root with stub
# karb-ctl, systemctl, journalctl and logger. The wrapper has no switch for
# this: the test builds its own copy with the install constants (the root
# prefix, the uid that must run it, the shell) changed, and checks that the
# shipped file still carries the production values. Run: bash deploy/test-ops.sh
set -euo pipefail
umask 022
root=$(CDPATH='' cd -- "$(dirname "$0")/.." && pwd)
src=$root/deploy/karbaft-ops
T=$(mktemp -d)
T=$(cd "$T" && pwd -P)
trap '[ -n "${KEEP:-}" ] || { chmod -R u+w "$T" 2>/dev/null; rm -rf "$T"; }' EXIT
R=$T/root
ops=$R/usr/local/sbin/karbaft-ops
me=$(id -u)
me_name=$(id -un)

fails=0 passes=0
ok() { echo "ok   $*"; passes=$((passes + 1)); }
bad() { echo "FAIL $*" >&2; fails=$((fails + 1)); }
check() { local what=$1; shift; if "$@"; then ok "$what"; else bad "$what"; fi; }
not() { ! "$@"; }

# --- the shipped file ---------------------------------------------------------
check "shipped: shebang is /usr/bin/bash -p" [ "$(head -1 "$src")" = '#!/usr/bin/bash -p' ]
check "shipped: no root prefix" grep -qx "readonly R=''" "$src"
check "shipped: runs as uid 0" grep -qx 'readonly OPS_UID=0' "$src"
check "shipped: re-execs /usr/bin/bash" grep -qx 'readonly BASH_BIN=/usr/bin/bash' "$src"
check "shipped: checks the system tools, bash included" grep -qx "readonly SYS_BINS='/usr/bin/bash /usr/bin/du /usr/bin/env /usr/bin/head /usr/bin/find /usr/bin/sed /usr/bin/readlink /usr/bin/wc'" "$src"
check "shipped: stages are bm's" grep -qx 'readonly OPERATOR=bm' "$src"
check "shipped: no eval" not grep -Eq '(^|[^a-z_])eval([^a-z_]|$)' "$src"
check "shipped: no sh -c / bash -c" not grep -Eq '(sh|bash) -c' "$src"
# shellcheck disable=SC2016 # literal text in the script
check "shipped: journalctl only with --no-pager" grep -q '"$JOURNALCTL" --no-pager' "$src"

# --- a test root ---------------------------------------------------------------
mkdir -p "$R/usr/local/sbin" "$R/usr/bin" "$R/etc/karb/karbaft.d" "$R/proc/4242" "$T/evil" "$R/run" \
	"$R/etc/systemd/system" "$R/usr/local/lib/karb/versions" "$R/usr/local/lib/karb/sites" "$R/usr/local/lib/karb/hub/versions" \
	"$R/var/lib/private/karb/karbaft" "$R/var/lib/private/karb-backups/karbaft"
build() { # build [uid] [operator]: the test copy of the wrapper
	sed -e "1s|.*|#!$BASH -p|" \
		-e "s|^readonly R=''\$|readonly R='$R'|" \
		-e "s|^readonly OPS_UID=0\$|readonly OPS_UID=${1:-$me}|" \
		-e "s|^readonly OPERATOR=bm\$|readonly OPERATOR=${2:-$me_name}|" \
		-e "s|^readonly BASH_BIN=/usr/bin/bash\$|readonly BASH_BIN=$BASH|" \
		-e "s|^readonly SYS_BINS='/usr/bin/bash |readonly SYS_BINS='|" "$src" >"$ops"
	chmod 0755 "$ops"
}
build
# Only the shebang, R, OPS_UID, BASH_BIN, SYS_BINS and OPERATOR may differ
# (the test's bash need not be root's, so only the shipped file checks
# /usr/bin/bash).
strip() { sed -E -e 1d -e '/^readonly (R|OPS_UID|BASH_BIN|SYS_BINS|OPERATOR)=/d' "$1"; }
check "test copy differs only in the six install lines" diff <(strip "$src") <(strip "$ops")
check "test copy: the five install constants are there" [ "$(grep -Ec '^readonly (R|OPS_UID|BASH_BIN|SYS_BINS|OPERATOR)=' "$ops")" = 5 ]

# Stubs. The wrapper clears the environment, so their paths are baked in.
cat >"$R/usr/local/sbin/karb-ctl" <<EOF
#!$BASH
echo "karb-ctl \$*" >>"$T/log"
env >"$T/env.karb-ctl"
case \$1 in
status) echo "SITE karbaft ok" ;;
hub-status) echo "hub active" ;;
exec) echo "karb \${*:4}" ;;
upgrade)
	# What the wrapper hands over must be a root-made copy, not the stage.
	/bin/cp "\$3" "$T/handed-over"
	if [ ! -f "$T/rc.upgrade" ] && [ ! -f "$T/upgrade-noop" ]; then
		/bin/cp "\$3" "$R/usr/local/lib/karb/versions/karb-\$4"
		/bin/ln -sfn "$R/usr/local/lib/karb/versions/karb-\$4" "$R/usr/local/lib/karb/sites/\$2"
	fi ;;
esac
rc=0
[ -f "$T/rc.karb-ctl" ] && rc=\$(<"$T/rc.karb-ctl")
[ -f "$T/rc.\$1" ] && rc=\$(<"$T/rc.\$1")
exit "\$rc"
EOF
cat >"$R/usr/bin/journalctl" <<EOF
#!$BASH
echo "journalctl \$*" >>"$T/log"
env >"$T/env.journalctl"
case " \$* " in *" --no-pager "*) ;; *) touch "$T/pager-possible" ;; esac
[ "\${PAGER-}" = cat ] && [ "\${SYSTEMD_PAGER-}" = cat ] || touch "$T/pager-possible"
if [ -f "$T/journal-pii" ]; then printf "%s\\n" "\$(<"$T/pii.txt")"; exit 0; fi
if [ -f "$T/journal-big" ]; then yes 'Dec 10 karb[1]: a log line' 2>/dev/null | head -c 1000000; exit 0; fi
echo "2026-12-10T10:00:00+0330 karb[1]: ready"
EOF
cat >"$R/usr/bin/systemctl" <<EOF
#!$BASH
echo "systemctl \$*" >>"$T/log"
case \${*: -1} in
karb@*.service) printf 'ActiveState=active\nMainPID=4242\nNRestarts=1\nCPUUsageNSec=12500000000\nActiveEnterTimestampMonotonic=1000000000\n' ;;
karb-hub.service) printf 'ActiveState=active\nMainPID=0\nNRestarts=0\nCPUUsageNSec=[not set]\nActiveEnterTimestampMonotonic=4000000000\n' ;;
*) printf 'ActiveState=inactive\nMainPID=0\n' ;;
esac
EOF
cat >"$R/usr/bin/flock" <<EOF
#!$BASH
echo "flock \$*" >>"$T/log"
[ ! -f "$T/lock-held" ]
EOF
# df -Pk: the free kB come from a file.
cat >"$R/usr/bin/df" <<EOF
#!$BASH
[ -f "$T/df-broken" ] && exit 1
printf 'Filesystem 1024-blocks Used Available Capacity Mounted on\n/dev/x 99999999 1 %s 1%% /\n' "\$(<"$T/df-avail")"
EOF
echo 20000000 >"$T/df-avail"
# systemd-run: logged; a --version run runs the binary (as the test user).
cat >"$R/usr/bin/systemd-run" <<EOF
#!$BASH
echo "systemd-run \$*" >>"$T/log"
if [ "\${*: -1}" = --version ]; then exec "\${@: -2:1}" --version; fi
EOF
# The file tools upgrade uses: the real ones.
for t in cp chmod mkdir rm; do printf '#!%s\nexec /bin/%s "$@"\n' "$BASH" "$t" >"$R/usr/bin/$t"; done
cat >"$R/usr/bin/sha256sum" <<EOF
#!$BASH
[ "\$1" = -- ] && shift
if command -v sha256sum >/dev/null; then exec sha256sum -- "\$@"; fi
exec shasum -a 256 "\$@"
EOF
cat >"$R/usr/bin/logger" <<EOF
#!$BASH
[ -f "$T/logger-broken" ] && exit 1
echo "\$*" >>"$T/syslog"
EOF
chmod 0755 "$R/usr/local/sbin/karb-ctl" "$R/usr/bin/"*
printf '# site host port\nkarbaft karbaft.ir 8081\nother other.example 8082\n' >"$R/etc/karb/instances"
chmod 0644 "$R/etc/karb/instances"
# What karb-ctl and the units rely on: units, configs, key files, binaries.
for u in karb@.service karb-backup@.service karb-backup@.timer karb-hub.service; do echo "# $u" >"$R/etc/systemd/system/$u"; done
for c in karbaft other; do echo 'data_dir = "/var/lib/karb/x"' >"$R/etc/karb/$c.toml"; chmod 0600 "$R/etc/karb/$c.toml"; done
echo KEY >"$R/etc/karb/karbaft.d/kavenegar.key"
chmod 0600 "$R/etc/karb/karbaft.d/kavenegar.key"
printf 'bin' >"$R/usr/local/lib/karb/versions/karb-v1"
printf 'hub' >"$R/usr/local/lib/karb/hub/versions/karb-hub-v1"
chmod 0755 "$R/usr/local/lib/karb/versions/karb-v1" "$R/usr/local/lib/karb/hub/versions/karb-hub-v1"
ln -s "$R/usr/local/lib/karb/versions/karb-v1" "$R/usr/local/lib/karb/sites/karbaft"
ln -s "$R/usr/local/lib/karb/versions/karb-v1" "$R/usr/local/lib/karb/sites/other"
ln -s "$R/usr/local/lib/karb/hub/versions/karb-hub-v1" "$R/usr/local/lib/karb/hub/current"
printf 'SQLite format 3' >"$R/var/lib/private/karb/karbaft/karb.db"
echo '5000.42 100.00' >"$R/proc/uptime"
printf 'Name:\tkarb\nVmRSS:\t   17500 kB\n' >"$R/proc/4242/status"
find "$R" -type d -exec chmod 0755 {} +
chmod 0755 "$T"

# Evil things a caller might arrange; each leaves a mark when it runs.
for b in systemctl journalctl head find logger env karb-ctl pager; do
	printf '#!/bin/sh\ntouch %s/pwned-%s\n' "$T" "$b" >"$T/evil/$b"
	chmod +x "$T/evil/$b"
done
printf 'touch %s/pwned-bash-env\n' "$T" >"$T/evil/bashenv"

run() { "$ops" "$@" >"$T/out" 2>&1; }
run_path() { "$1" status >"$T/out" 2>&1 && called '^karb-ctl status karbaft$'; }
# The stubs were called (or not) since the last reset.
reset() { rm -f "$T/log" "$T/env."* "$T/rc.karb-ctl" "$T/journal-big"; : >"$T/log"; }
called() { grep -q -e "$1" "$T/log"; }
quiet() { [ ! -s "$T/log" ]; }
# A refused invocation: exit code $1, no stub ran, the refusal is logged.
refused() {
	local want=$1 rc=0
	shift
	reset
	: >"$T/syslog"
	"$ops" "$@" >"$T/out" 2>&1 || rc=$?
	[ "$rc" = "$want" ] && quiet || return 1
	# Argument refusals happen after logging starts; they are logged too.
	[ "$want" != 2 ] || grep -q 'result=refused' "$T/syslog"
}

# --- every permitted operation ---------------------------------------------------
reset
check "status" run status
check "status: karb-ctl status karbaft" called '^karb-ctl status karbaft$'
check "status: output passes through" grep -q 'SITE karbaft ok' "$T/out"
reset
check "hub-status" run hub-status
check "hub-status: karb-ctl hub-status" called '^karb-ctl hub-status$'
reset
check "smoke" run smoke
check "smoke: karb-ctl smoke karbaft" called '^karb-ctl smoke karbaft$'
reset
check "smoke v0.12.0" run smoke v0.12.0
check "smoke: version passed" called '^karb-ctl smoke karbaft v0.12.0$'
reset
check "backup" run backup
check "backup: karb-ctl backup karbaft" called '^karb-ctl backup karbaft$'
reset
check "site-status" run site-status
check "site-status: fixed exec" called '^karb-ctl exec karbaft -- status --config /etc/karb/karbaft.toml$'
reset
check "audit-verify" run audit-verify
check "audit-verify: fixed exec" called '^karb-ctl exec karbaft -- audit verify --config /etc/karb/karbaft.toml$'
reset
check "wallet-show" run wallet-show
check "wallet-show: fixed exec" called '^karb-ctl exec karbaft -- wallet show --config /etc/karb/karbaft.toml$'
reset
check "logs karb 30" run logs karb 30
check "logs: unit, window, priority, caps" called '^journalctl --no-pager --quiet --output=short-iso --lines=2000 --since=-30min --priority=info --unit=karb@karbaft.service$'
check "logs: output passes through" grep -q 'karb\[1\]: ready' "$T/out"
reset
check "logs hub 1440 warning" run logs hub 1440 warning
check "logs hub: unit and priority" called '--since=-1440min --priority=warning --unit=karb-hub.service$'
reset
check "logs backup 1" run logs backup 1
check "logs backup: unit" called '--since=-1min --priority=info --unit=karb-backup@karbaft.service$'
check "logs: journalctl gets PAGER=cat" grep -qx 'PAGER=cat' "$T/env.journalctl"
check "logs: journalctl gets SYSTEMD_PAGER=cat" grep -qx 'SYSTEMD_PAGER=cat' "$T/env.journalctl"
check "logs: journalctl gets SYSTEMD_PAGERSECURE=1" grep -qx 'SYSTEMD_PAGERSECURE=1' "$T/env.journalctl"
reset
touch "$T/journal-big"
big_logs() { "$ops" logs karb 60 >"$T/out" 2>"$T/err"; }
check "logs: a huge journal still succeeds" big_logs
check "logs: stdout capped at exactly 256 KiB" [ "$(wc -c <"$T/out" | tr -d ' ')" = 262144 ]
reset
check "metrics" run metrics
check "metrics: site unit pid, rss, cpu, uptime, restarts" grep -Eq '^karb@karbaft\.service +active +4242 +17500 +12 +4000 +1$' "$T/out"
check "metrics: hub without a pid" grep -Eq '^karb-hub\.service +active +- +- +- +1000 +0$' "$T/out"
check "metrics: timer row" grep -Eq '^karb-backup@karbaft\.timer +inactive' "$T/out"
check "metrics: only systemctl show" not grep -v '^systemctl show --property=' "$T/log"
reset
check "--site other status" run --site other status
check "--site: karb-ctl status other" called '^karb-ctl status other$'
reset
check "--site other logs karb 5" run --site other logs karb 5
check "--site: other's unit" called '--unit=karb@other.service$'
check "help" run help

# --- logging ---------------------------------------------------------------------
: >"$T/syslog"
reset
run status
check "log: start with the caller" grep -Eq '^-t karbaft-ops -- caller=uid[0-9]+ op=start args=status argc=1$' "$T/syslog"
check "log: result" grep -q 'op=status site=karbaft result=ok code=0' "$T/syslog"
: >"$T/syslog"
SUDO_USER=bm run metrics
check "log: SUDO_USER is the caller" grep -q 'caller=bm op=start' "$T/syslog"
: >"$T/syslog"
SUDO_USER='x;rm -rf' run metrics
check "log: a bad SUDO_USER is logged as unknown" grep -q 'caller=unknown op=start' "$T/syslog"
: >"$T/syslog"
refused 2 smoke "v1;\$(id)" || true
# shellcheck disable=SC2016
check "log: a refused argument is logged without its metacharacters" not grep -q '[;$()]' "$T/syslog"
touch "$T/logger-broken"
reset
check "log: a broken logger stops the run" not run status
check "log: ... before karb-ctl" quiet
rm -f "$T/logger-broken"

# --- failures are clear and keep their code ------------------------------------------
reset
echo 2 >"$T/rc.karb-ctl"
rc=0
"$ops" site-status >"$T/out" 2>&1 || rc=$?
check "failure: karb-ctl's exit code is kept" [ "$rc" = 2 ]
check "failure: one clear message" grep -q 'karbaft-ops: site-status failed (exit 2)' "$T/out"

# --- refused: operations and arguments -------------------------------------------------
check "refused: no operation" refused 2
for o in exec provision deploy restore remove rollback hub-upgrade sh bash journalctl STATUS; do
	check "refused: unknown op $o" refused 2 "$o"
done
check "refused: status with a site argument" refused 2 status karbaft
check "refused: backup with an argument" refused 2 backup other
check "refused: metrics 1" refused 2 metrics 1
check "refused: hub-status extra" refused 2 hub-status x
check "refused: smoke with two args" refused 2 smoke v1.0.0 extra
check "refused: logs with four args" refused 2 logs karb 30 info extra
check "refused: logs with one arg" refused 2 logs karb
check "refused: wallet-show topup" refused 2 wallet-show topup
check "refused: audit-verify --config" refused 2 audit-verify --config
# Injection.
check "refused: smoke 'v1.0.0;id'" refused 2 smoke 'v1.0.0;id'
# shellcheck disable=SC2016 # literal metacharacters are the point
check "refused: smoke \$(id)" refused 2 smoke '$(id)'
# shellcheck disable=SC2016
check "refused: smoke backticks" refused 2 smoke '`id`'
check "refused: logs newline" refused 2 logs karb $'30\nid'
check "refused: logs 'karb;id'" refused 2 logs 'karb;id' 30
check "refused: logs space" refused 2 logs 'karb 30'
check "refused: --site 'karbaft;id'" refused 2 --site 'karbaft;id' status
check "refused: --site with a tab" refused 2 --site $'karbaft\t' status
check "refused: an empty argument" refused 2 status ''
check "refused: a 33-character argument" refused 2 --site "$(printf 'a%.0s' {1..33})" status
check "refused: seven arguments" refused 2 a b c d e f g
# Options.
check "refused: smoke --version" refused 2 smoke --version
check "refused: logs -e" refused 2 logs karb 30 -e
check "refused: logs --pager-end" refused 2 logs karb 30 --pager-end
check "refused: logs -f" refused 2 logs -f 30
check "refused: status --help" refused 2 status --help
check "refused: -- status" refused 2 -- status
check "refused: --site twice" refused 2 --site other --site karbaft status
check "refused: --site without a value" refused 2 --site
# Paths.
check "refused: --site ../etc" refused 2 --site ../etc status
check "refused: --site /etc/passwd" refused 2 --site /etc/passwd status
check "refused: smoke ../../x" refused 2 smoke ../../x
check "refused: smoke /tmp/karb" refused 2 smoke /tmp/karb
check "refused: --site .." refused 2 --site .. status
# Sites.
check "refused: a site not in the inventory" refused 2 --site ghost status
check "refused: an upper-case site" refused 2 --site Karbaft status
check "refused: a commented-out site" refused 2 --site '#' status
# Units.
for u in sshd ssh.service karb-hub.service karb@other karb@karbaft.service backup@x '*' all; do
	check "refused: logs unit $u" refused 2 logs "$u" 30
done
# Numbers.
for m in 0 1441 9999 99999999999999999999999 030 -1 +5 1e3 0x10 1.5 ''; do
	check "refused: logs minutes '$m'" refused 2 logs karb "$m"
done
for p in debug emerg err notice 0 7 'warning;id' WARNING; do
	check "refused: logs priority '$p'" refused 2 logs karb 30 "$p"
done
for v in 1.0.0 v1.0 v01.0.0 v1.0.0-rc1 v12345.0.0 V1.0.0 vx.y.z; do
	check "refused: smoke version '$v'" refused 2 smoke "$v"
done

# --- the caller's environment has no effect ------------------------------------------
reset
rm -f "$T/pwned-"*
# shellcheck disable=SC2016 # PS4 must stay unexpanded
check "env: hostile environment, status still runs" env PATH="$T/evil:$PATH" SYSTEMCTL="$T/evil/systemctl" \
	SYSTEMD_RUN="$T/evil/systemctl" KARB_ETC="$T/evil" KARB_LIB="$T/evil" CURL="$T/evil/env" \
	LD_PRELOAD="$T/evil/nothing.so" BASH_ENV="$T/evil/bashenv" ENV="$T/evil/bashenv" \
	SHELLOPTS=xtrace PS4='$(touch '"$T"'/pwned-ps4)' IFS=/ PAGER="$T/evil/pager" SYSTEMD_PAGER="$T/evil/pager" \
	'BASH_FUNC_die%%=() { touch '"$T"'/pwned-func; }' \
	"$ops" status >"$T/out" 2>&1
check "env: karb-ctl was called normally" called '^karb-ctl status karbaft$'
check "env: nothing evil ran" [ -z "$(find "$T" -maxdepth 1 -name 'pwned-*')" ]
check "env: karb-ctl sees the fixed PATH" grep -qx 'PATH=/usr/sbin:/usr/bin' "$T/env.karb-ctl"
check "env: karb-ctl sees the fixed LANG" grep -qx 'LANG=C.UTF-8' "$T/env.karb-ctl"
for v in SYSTEMCTL SYSTEMD_RUN KARB_ETC KARB_LIB CURL LD_PRELOAD BASH_ENV ENV SHELLOPTS PS4 PAGER SYSTEMD_PAGER BASH_FUNC_die; do
	check "env: $v does not reach karb-ctl" not grep -q "^$v" "$T/env.karb-ctl"
done
reset
rm -f "$T/pager-possible"
check "pager: hostile pager variables, logs still runs" env PAGER="$T/evil/pager" SYSTEMD_PAGER="$T/evil/pager" \
	SYSTEMD_PAGERSECURE=0 SYSTEMD_LESS='-+R' LESSSECURE=0 "$ops" logs karb 5 >"$T/out" 2>&1
check "pager: journalctl could not page" [ ! -e "$T/pager-possible" ]
check "pager: no evil pager ran" [ ! -e "$T/pwned-pager" ]
check "pager: SYSTEMD_LESS does not reach journalctl" not grep -q '^SYSTEMD_LESS' "$T/env.journalctl"
reset
rc=0
env KARBAFT_OPS_REEXEC=1 FOO=1 "$ops" status >"$T/out" 2>&1 || rc=$?
check "env: a forged re-exec marker with a dirty environment is refused" [ "$rc" = 3 ]
check "env: ... and runs nothing" quiet
reset
check "env: a forged caller does not survive the re-exec" env KARBAFT_OPS_CALLER=root SUDO_USER=bm "$ops" status >"$T/out" 2>&1
check "env: ... the caller is SUDO_USER" grep -q 'caller=bm op=status' "$T/syslog"

# --- the install must be root's ------------------------------------------------------
as_root_copy() { # the shipped uid 0 in the test root, run unprivileged
	local rc=0
	cp "$ops" "$T/ops.bak"
	build 0
	"$ops" status >"$T/out" 2>&1 || rc=$?
	cp "$T/ops.bak" "$ops"
	chmod 0755 "$ops"
	[ "$rc" = 3 ] && grep -q 'run it as root' "$T/out"
}
if [ "$me" != 0 ]; then check "install: refused when not run as root" as_root_copy; fi
# refused_install <what> <break> <repair>: break the install, run, repair.
refused_install() {
	local what=$1 brk=$2 fix=$3 rc=0
	reset
	"$brk"
	"$ops" status >"$T/out" 2>&1 || rc=$?
	"$fix"
	check "install: $what refused" [ "$rc" = 3 ]
	check "install: $what ran nothing" quiet
	check "install: $what says why" grep -q 'karbaft-ops: refused' "$T/out"
}
sbin=$R/usr/local/sbin
mode_case() { # mode_case <what> <path> <chmod> <restore mode>
	m_path=$2 m_mode=$3 m_back=$4
	refused_install "$1" break_mode fix_mode
}
break_mode() { chmod "$m_mode" "$m_path"; }
fix_mode() { chmod "$m_back" "$m_path"; }
mode_case "a group-writable wrapper" "$ops" g+w 0755
mode_case "an other-writable wrapper" "$ops" o+w 0755
mode_case "a group-writable sbin" "$sbin" g+w 0755
mode_case "an other-writable /usr" "$R/usr" o+w 0755
mode_case "a group-writable root" "$R" g+w 0755
mode_case "a group-writable karb-ctl" "$sbin/karb-ctl" g+w 0755
mode_case "a group-writable journalctl" "$R/usr/bin/journalctl" g+w 0755
mode_case "a group-writable logger" "$R/usr/bin/logger" g+w 0755
mode_case "a group-writable inventory" "$R/etc/karb/instances" g+w 0644
mode_case "a group-writable /etc/karb" "$R/etc/karb" g+w 0755
ctlenv_bad() { echo x >"$R/etc/karb/ctl.env"; chmod 0664 "$R/etc/karb/ctl.env"; }
ctlenv_fix() { rm -f "$R/etc/karb/ctl.env"; }
refused_install "a group-writable ctl.env" ctlenv_bad ctlenv_fix
kc_gone() { mv "$sbin/karb-ctl" "$T/kc"; }
kc_back() { mv "$T/kc" "$sbin/karb-ctl"; }
refused_install "a missing karb-ctl" kc_gone kc_back
kc_link() { mv "$sbin/karb-ctl" "$T/kc"; ln -s "$T/kc" "$sbin/karb-ctl"; }
kc_unlink() { rm "$sbin/karb-ctl"; mv "$T/kc" "$sbin/karb-ctl"; }
refused_install "a symlinked karb-ctl" kc_link kc_unlink
dir_link() { mv "$sbin" "$sbin.real"; ln -s sbin.real "$sbin"; }
dir_unlink() { rm "$sbin"; mv "$sbin.real" "$sbin"; }
refused_install "a symlinked install directory" dir_link dir_unlink
local_link() { mv "$R/usr/local" "$R/usr/local.real"; ln -s local.real "$R/usr/local"; }
local_unlink() { rm "$R/usr/local"; mv "$R/usr/local.real" "$R/usr/local"; }
refused_install "a symlinked /usr/local" local_link local_unlink
self_link() { mv "$ops" "$T/real-ops"; ln -s "$T/real-ops" "$ops"; }
self_unlink() { rm "$ops"; mv "$T/real-ops" "$ops"; }
refused_install "a symlinked wrapper" self_link self_unlink
reset
cp "$ops" "$T/copy"
check "install: a copy elsewhere re-execs the installed one" run_path "$T/copy"
reset
ln -s "$ops" "$T/link"
check "install: through a symlink it re-execs the installed path" run_path "$T/link"
check "install: repaired install runs again" run status

# --- transitive trust: what karb-ctl and the units rely on -------------------------
L=$R/usr/local/lib/karb
mode_case "a group-writable systemd-run" "$R/usr/bin/systemd-run" g+w 0755
mode_case "a group-writable flock" "$R/usr/bin/flock" g+w 0755
mode_case "a group-writable df" "$R/usr/bin/df" g+w 0755
mode_case "a group-writable site unit" "$R/etc/systemd/system/karb@.service" g+w 0644
mode_case "a group-writable backup unit" "$R/etc/systemd/system/karb-backup@.service" g+w 0644
mode_case "a group-writable timer" "$R/etc/systemd/system/karb-backup@.timer" g+w 0644
mode_case "a group-writable hub unit" "$R/etc/systemd/system/karb-hub.service" g+w 0644
mode_case "an other-writable unit directory" "$R/etc/systemd/system" o+w 0755
mode_case "a group-writable site config" "$R/etc/karb/karbaft.toml" g+w 0600
mode_case "a group-writable key file" "$R/etc/karb/karbaft.d/kavenegar.key" g+w 0600
mode_case "a group-writable key directory" "$R/etc/karb/karbaft.d" g+w 0700
mode_case "a group-writable site binary" "$L/versions/karb-v1" g+w 0755
mode_case "a group-writable versions directory" "$L/versions" g+w 0755
mode_case "a group-writable sites directory" "$L/sites" g+w 0755
mode_case "a group-writable hub binary" "$L/hub/versions/karb-hub-v1" g+w 0755
# System tools may be symlink chains (Ubuntu 26.04: uutils, alternatives).
mkdir -p "$R/usr/lib/alt" "$R/usr/lib/coreutils"
mv "$R/usr/bin/df" "$R/usr/lib/coreutils/df"
ln -s ../lib/alt/df "$R/usr/bin/df"
ln -s "$R/usr/lib/coreutils/df" "$R/usr/lib/alt/df"
chmod 0755 "$R/usr/lib/alt" "$R/usr/lib/coreutils" "$R/usr/lib"
reset
check "trust: a tool reached through a chain of root's symlinks runs" run status
df_alt() { ln -sfn "$1" "$R/usr/lib/alt/df"; }
# shellcheck disable=SC2329 # used through refused_install
df_evil() { cp "$R/usr/lib/coreutils/df" "$T/evil/df"; df_alt "$T/evil/df"; }
# shellcheck disable=SC2329
df_back() { df_alt "$R/usr/lib/coreutils/df"; }
refused_install "a tool symlink leading outside the root" df_evil df_back
m_tool() { chmod g+w "$R/usr/lib/coreutils/df"; }
u_tool() { chmod 0755 "$R/usr/lib/coreutils/df"; }
refused_install "a group-writable file at the end of a tool chain" m_tool u_tool
m_hopdir() { chmod g+w "$R/usr/lib/alt"; }
u_hopdir() { chmod 0755 "$R/usr/lib/alt"; }
refused_install "a tool chain through a group-writable directory" m_hopdir u_hopdir
loop_on() { ln -sfn "$R/usr/bin/df" "$R/usr/lib/alt/df"; }
refused_install "a tool symlink loop" loop_on df_back
dangle() { df_alt "$R/usr/lib/coreutils/nope"; }
refused_install "a dangling tool symlink" dangle df_back
gone_unit() { mv "$R/etc/systemd/system/karb@.service" "$T/unit"; }
back_unit() { mv "$T/unit" "$R/etc/systemd/system/karb@.service"; }
refused_install "a missing site unit" gone_unit back_unit
gone_cfg() { mv "$R/etc/karb/karbaft.toml" "$T/cfg"; }
back_cfg() { mv "$T/cfg" "$R/etc/karb/karbaft.toml"; }
refused_install "a missing site config" gone_cfg back_cfg
dropin_bad() { mkdir -p "$R/etc/systemd/system/karb@karbaft.service.d"; echo '[Service]' >"$R/etc/systemd/system/karb@karbaft.service.d/x.conf"; chmod 0666 "$R/etc/systemd/system/karb@karbaft.service.d/x.conf"; }
dropin_gone() { rm -rf "$R/etc/systemd/system/karb@karbaft.service.d"; }
refused_install "a writable drop-in for the site's unit" dropin_bad dropin_gone
dropin_link() { mkdir -p "$R/etc/systemd/system/karb-hub.service.d"; ln -s "$T/evil/x.conf" "$R/etc/systemd/system/karb-hub.service.d/x.conf"; }
dropin_unlink() { rm -rf "$R/etc/systemd/system/karb-hub.service.d"; }
refused_install "a symlinked drop-in for the hub" dropin_link dropin_unlink
# shellcheck disable=SC2329 # used through relink
relink() { ln -sfn "$1" "$L/sites/karbaft"; }
link_tmp() { printf x >"$T/evil-bin"; relink "$T/evil-bin"; }
link_back() { relink "$L/versions/karb-v1"; rm -f "$T/evil-bin"; }
refused_install "a site link pointing outside versions" link_tmp link_back
link_dots() { relink "$L/versions/../../../../../usr/local/sbin/karb-ctl"; }
refused_install "a site link escaping with .." link_dots link_back
link_rel() { relink "../versions/karb-v1"; }
refused_install "a relative site link" link_rel link_back
link_chain() { ln -s "$T/evil-bin" "$L/versions/karb-chain"; printf x >"$T/evil-bin"; relink "$L/versions/karb-chain"; }
link_unchain() { link_back; rm -f "$L/versions/karb-chain"; }
refused_install "a site link to a symlink in versions" link_chain link_unchain
link_missing() { relink "$L/versions/karb-nope"; }
refused_install "a dangling site link" link_missing link_back
link_file() { rm "$L/sites/karbaft"; cp "$L/versions/karb-v1" "$L/sites/karbaft"; }
link_unfile() { rm "$L/sites/karbaft"; link_back; }
refused_install "a site binary that is no symlink" link_file link_unfile
hub_out() { ln -sfn "$L/versions/karb-v1" "$L/hub/current"; }
hub_back() { ln -sfn "$L/hub/versions/karb-hub-v1" "$L/hub/current"; }
refused_install "a hub link outside hub/versions" hub_out hub_back
reset
check "trust: --site other has its own checks (its config)" run --site other status
gone_other() { mv "$R/etc/karb/other.toml" "$T/other.toml"; }
back_other() { mv "$T/other.toml" "$R/etc/karb/other.toml"; }
reset
gone_other
rc=0
"$ops" --site other status >"$T/out" 2>&1 || rc=$?
back_other
check "trust: --site other without its config is refused" [ "$rc" = 3 ]
check "trust: everything repaired runs again" run status

# --- backup: one at a time, not too often, with room ----------------------------------
B=$R/var/lib/private/karb-backups/karbaft
backup_refused() { # backup_refused <reason grep>
	local rc=0
	reset
	"$ops" backup >"$T/out" 2>&1 || rc=$?
	[ "$rc" = 4 ] && grep -q "$1" "$T/out" && not called '^karb-ctl'
}
reset
check "backup: with no backup yet" run backup
check "backup: took the lock" called '^flock -n 8$'
check "backup: lock file is root's 0600" [ "$(find "$R/run/karbaft-ops-backup.lock" -perm 0600 -user "$me" | wc -l | tr -d ' ')" = 1 ]
touch "$B/karb-20261210T100000Z.db"
check "backup: refused within 10 minutes of the newest" backup_refused 'under 10 minutes'
touch -t 202001010000 "$B/karb-20261210T100000Z.db"
reset
check "backup: allowed once the newest is older" run backup
touch "$T/lock-held"
check "backup: refused while another runs" backup_refused 'another backup is running'
rm -f "$T/lock-held"
# karb-ctl backup: 7 is the database saved and the files not, 1 a failed one.
backup_exits() { # karb-ctl's code, sentence, journal result
	local rc=0
	reset
	echo "$1" >"$T/rc.karb-ctl"
	: >"$T/syslog"
	"$ops" backup >"$T/out" 2>&1 || rc=$?
	[ "$rc" = "$1" ] && grep -q "$2" "$T/out" && grep -q "result=$3 code=$1" "$T/syslog"
}
check "backup: files only failed, said and logged as such" backup_exits 7 'the database is saved, the files are NOT' database-only
check "backup: a failed backup stays a failure" backup_exits 1 'backup failed (exit 1)' failed
reset
echo 1000000 >"$T/df-avail"
check "backup: refused below 2 GiB free" backup_refused 'need 2048 MiB'
dd if=/dev/null of="$R/var/lib/private/karb/karbaft/karb.db" bs=1 seek=1073741824 2>/dev/null
echo 2621440 >"$T/df-avail"
check "backup: refused below 3x the database (1 GiB db, 2.5 GiB free)" backup_refused 'need 3072 MiB'
echo 3670016 >"$T/df-avail"
reset
check "backup: allowed with 3.5 GiB free" run backup
# The files count: 3 GiB for the database and 1 MiB of them.
mkdir -p "$R/var/lib/private/karb/karbaft/storage"
head -c 1048576 /dev/urandom >"$R/var/lib/private/karb/karbaft/storage/f"
echo 3145728 >"$T/df-avail"
check "backup: refused when only the database fits" backup_refused 'need 307[3-9] MiB'
rm -rf "$R/var/lib/private/karb/karbaft/storage"
printf 'SQLite format 3' >"$R/var/lib/private/karb/karbaft/karb.db"
echo 20000000 >"$T/df-avail"
touch "$T/df-broken"
check "backup: refused when the free space is unreadable" backup_refused 'cannot read the free space'
rm -f "$T/df-broken"
lock_link() { rm -f "$R/run/karbaft-ops-backup.lock"; ln -s "$T/evil/victim" "$R/run/karbaft-ops-backup.lock"; }
lock_unlink() { rm -f "$R/run/karbaft-ops-backup.lock"; }
reset
lock_link
rc=0
"$ops" backup >"$T/out" 2>&1 || rc=$?
lock_unlink
check "backup: a planted symlink as the lock file is refused" [ "$rc" = 3 ]
check "backup: ... and nothing was written through it" [ ! -e "$T/evil/victim" ]
reset
check "backup: runs again after all that" run backup

# --- logs: secrets and personal data are masked ---------------------------------------
cat >"$T/pii.txt" <<'PII'
2026-12-10T10:00:00+0330 karb[1]: sms to 09121234567 and +989351112233 failed: password=hunter2 token: "abc def"
2026-12-10T10:00:01+0330 karb[1]: sign-in code throttled client=192.168.1.20 user ali.r@example.ir
2026-12-10T10:00:02+0330 karb[1]: card 6037991234567890 national 0012345678 phone ۰۹۱۲۱۲۳۴۵۶۷
2026-12-10T10:00:03+0330 karb[1]: Authorization: Bearer eyJhbGciOiJIUzI1NiJ9.payload.sig key=fake-test-token-ABCDEFGHIJKLMNOPQRSTUVWXYZ
2026-12-10T10:00:04+0330 systemd[1]: karb@karbaft.service: Main process exited, code=exited, status=1/FAILURE
PII
reset
touch "$T/journal-pii"
check "logs: a journal with personal data" run logs karb 5
rm -f "$T/journal-pii"
for leak in 09121234567 989351112233 hunter2 'abc def' 192.168.1.20 ali.r@example.ir 6037991234567890 0012345678 '۰۹۱۲۱۲۳۴۵۶۷' eyJhbGciOiJIUzI1NiJ9 fake-test-token-ABCDEFGHIJKLMNOPQRSTUVWXYZ; do
	check "logs: '$leak' is masked" not grep -qF -- "$leak" "$T/out"
done
check "logs: timestamps and unit names stay" grep -q '^2026-12-10T10:00:04+0330 systemd\[1\]: karb@karbaft.service: Main process exited, code=exited, status=1/FAILURE$' "$T/out"

# --- upgrade (FD-50): only the staged, checksummed release ----------------------------
S=$R/tmp/karb-release
W=$R/var/lib/karbaft-ops-upgrade
mkdir -p "$R/tmp" "$R/var/lib"
chmod 1777 "$R/tmp"
chmod 0755 "$R/var/lib"
sha() { if command -v sha256sum >/dev/null; then sha256sum "$1"; else shasum -a 256 "$1"; fi | cut -c1-64; }
# run_on <label>: the site runs karb-<label> (a fresh, root's version file).
run_on() {
	printf '#!/bin/sh\necho "karb x"\n' >"$L/versions/karb-$1"
	chmod 0755 "$L/versions/karb-$1"
	ln -sfn "$L/versions/karb-$1" "$L/sites/karbaft"
}
# stage <v> [karb's --version] [hub's --version]: what ship-karb.sh leaves.
stage() {
	local v=$1
	if [ -L "$S" ]; then rm -f "$S"; fi
	rm -rf "$S"
	mkdir -m 0755 "$S"
	printf '#!/bin/sh\necho "%s"\n' "${2:-karb ${v#v}}" >"$S/karb-$v"
	printf '#!/bin/sh\necho "%s"\n' "${3:-karb-hub ${v#v}}" >"$S/karb-hub-$v"
	printf '#!/bin/sh\necho "karb-agent %s"\n' "${v#v}" >"$S/karb-agent-$v"
	chmod 0755 "$S/karb-$v" "$S/karb-hub-$v" "$S/karb-agent-$v"
	(cd "$S" && for f in "karb-$v" "karb-hub-$v" "karb-agent-$v"; do printf '%s  %s\n' "$(sha "$f")" "$f"; done) >"$T/sums.new"
	cp "$T/sums.new" "$S/SHA256SUMS"
	chmod 0644 "$S/SHA256SUMS"
}
up() { # up <want rc> <args...>: run upgrade, expect the exit code
	local want=$1 rc=0
	shift
	reset
	: >"$T/syslog"
	"$ops" upgrade "$@" >"$T/out" 2>&1 || rc=$?
	[ "$rc" = "$want" ]
}
up_refused() { # up_refused <rc> <reason grep> <args...>: refused, nothing changed
	local want=$1 why=$2
	shift 2
	up "$want" "$@" && grep -q -- "$why" "$T/out" && not called '^karb-ctl' && [ ! -e "$W" ]
}
upf() { rm -f "$T/rc.upgrade" "$T/rc.hub-upgrade" "$T/rc.smoke" "$T/rc.rollback" "$T/upgrade-noop" "$T/handed-over"; }

run_on v0.18.4-f.leads
stage v0.19.0
upf
before_sums=$(sha "$S/SHA256SUMS")
check "upgrade v0.19.0" up 0 v0.19.0
check "upgrade: karb-ctl upgrade with root's copy and the kept suffix" called "^karb-ctl upgrade karbaft $W/karb-v0.19.0 v0.19.0-f.leads\$"
check "upgrade: then hub-upgrade with root's copy" called "^karb-ctl hub-upgrade $W/karb-hub-v0.19.0 v0.19.0\$"
check "upgrade: then smoke with the version" called '^karb-ctl smoke karbaft v0.19.0$'
check "upgrade: in that order" [ "$(grep '^karb-ctl' "$T/log" | cut -d' ' -f2 | tr '\n' ' ')" = 'upgrade hub-upgrade smoke ' ]
check "upgrade: no rollback after a good smoke" not called '^karb-ctl rollback'
check "upgrade: both binaries were run for --version, sandboxed" [ "$(grep -c 'systemd-run .*DynamicUser=yes.*PrivateNetwork=yes.*--version$' "$T/log")" = 2 ]
check "upgrade: the handed-over binary is the staged bytes" cmp -s "$T/handed-over" "$S/karb-v0.19.0"
check "upgrade: the work directory is gone afterwards" [ ! -e "$W" ]
check "upgrade: the stage is untouched (SHA256SUMS)" [ "$(sha "$S/SHA256SUMS")" = "$before_sums" ]
check "upgrade: nothing new in the stage" [ "$(cd "$S" && find . -mindepth 1 | LC_ALL=C sort | tr '\n' ' ')" = './SHA256SUMS ./karb-agent-v0.19.0 ./karb-hub-v0.19.0 ./karb-v0.19.0 ' ]
check "upgrade: one verdict" grep -q 'karbaft runs v0.19.0-f.leads, hub v0.19.0, smoke ok' "$T/out"
check "upgrade: logged from, to" grep -q 'op=upgrade site=karbaft from=v0.18.4-f.leads to=v0.19.0-f.leads' "$T/syslog"
check "upgrade: logged ok" grep -q 'op=upgrade site=karbaft result=ok code=0' "$T/syslog"

run_on v0.18.4
stage v0.19.0
upf
check "upgrade: a site without a suffix" up 0 v0.19.0
check "upgrade: ... gets the bare version as label" called "^karb-ctl upgrade karbaft $W/karb-v0.19.0 v0.19.0\$"
run_on v0.18.4-f.leads.shop
upf
check "upgrade: two features" up 0 v0.19.0
check "upgrade: ... are kept" called " v0.19.0-f.leads.shop\$"
# karbaft.ir's eight modules plus content: the label outgrew 64 characters.
nine=f.leads.appointments.shop.licenses.journeys.redirects.seo.aliases.content
run_on "v0.18.4-$nine"
upf
check "upgrade: nine modules" up 0 v0.19.0
check "upgrade: ... all nine are kept" called " v0.19.0-$nine\$"
run_on v0.19.0-f.leads
upf
check "upgrade: the same version again is allowed (karb-ctl says it already runs)" up 0 v0.19.0

# Arguments.
run_on v0.18.4-f.leads
upf
check "refused: upgrade with no version" up_refused 2 'exactly a version'
check "refused: upgrade with two versions" up_refused 2 'exactly a version' v0.19.0 v0.19.0
other_upgrade() {
	local rc=0
	reset
	"$ops" --site other upgrade v0.19.0 >"$T/out" 2>&1 || rc=$?
	[ "$rc" = 2 ] && grep -q 'karbaft only' "$T/out" && quiet
}
check "refused: --site other upgrade" other_upgrade
# shellcheck disable=SC2016 # literal metacharacters are the point
for v in 0.19.0 v0.19 v01.0.0 v0.19.0-rc1 V0.19.0 v12345.0.0 '../karb' '/tmp/karb' 'v0.19.0;id' '$(id)' --version; do
	check "refused: upgrade version '$v'" up_refused 2 'refused' "$v"
done
check "refused: an older version than the running one" up_refused 5 'older than the running' v0.18.3
run_on v1
check "refused: a site on a label that is no release" up_refused 5 'not a vX.Y.Z' v0.19.0
run_on v0.18.4-f.leads

# The stage.
stage v0.19.0
rm -r "$S"
check "refused: nothing staged" up_refused 5 'is missing' v0.19.0
stage v0.19.0
rm "$S/SHA256SUMS"
check "refused: no SHA256SUMS" up_refused 5 'SHA256SUMS is missing' v0.19.0
stage v0.19.0
rm "$S/karb-hub-v0.19.0"
check "refused: no hub binary" up_refused 5 'karb-hub-v0.19.0 is missing' v0.19.0
stage v0.19.0
mv "$S/karb-v0.19.0" "$T/real-karb"
ln -s "$T/real-karb" "$S/karb-v0.19.0"
check "refused: a symlinked binary" up_refused 5 'is a symlink' v0.19.0
stage v0.19.0
mv "$S/SHA256SUMS" "$T/sums"
ln -s "$T/sums" "$S/SHA256SUMS"
check "refused: a symlinked SHA256SUMS" up_refused 5 'is a symlink' v0.19.0
stage v0.19.0
mv "$S" "$T/stage-real"
ln -s "$T/stage-real" "$S"
check "refused: a symlinked stage directory" up_refused 5 'is a symlink' v0.19.0
rm "$S"
stage v0.19.0
chmod g+w "$S/karb-v0.19.0"
check "refused: a group-writable binary" up_refused 5 'group- or other-writable' v0.19.0
stage v0.19.0
chmod o+w "$S/SHA256SUMS"
check "refused: an other-writable SHA256SUMS" up_refused 5 'group- or other-writable' v0.19.0
stage v0.19.0
chmod g+w "$S"
check "refused: a group-writable stage directory" up_refused 5 'group- or other-writable' v0.19.0
stage v0.19.0
ln "$S/karb-v0.19.0" "$T/second-name"
check "refused: a binary with a second hard link" up_refused 5 'more than one name' v0.19.0
rm -f "$T/second-name"
stage v0.19.0
build "$me" nobody
check "refused: files not owned by the operator" up_refused 5 'not a directory owned by nobody' v0.19.0
build
stage v0.19.0
chmod 0755 "$R/tmp"
check "refused: a /tmp that is not sticky" up_refused 3 'is not root.s and sticky' v0.19.0
chmod 1777 "$R/tmp"

# The manifest.
stage v0.19.0
printf 'x' >>"$S/karb-v0.19.0"
check "refused: a binary that does not match SHA256SUMS" up_refused 5 'karb-v0.19.0 does not match' v0.19.0
stage v0.19.0
printf 'x' >>"$S/karb-hub-v0.19.0"
check "refused: a hub that does not match SHA256SUMS" up_refused 5 'karb-hub-v0.19.0 does not match' v0.19.0
stage v0.19.0
grep -v ' karb-hub-' "$T/sums.new" >"$S/SHA256SUMS"
check "refused: SHA256SUMS without the hub" up_refused 5 'does not list karb-hub-v0.19.0' v0.19.0
stage v0.19.0
grep ' karb-v' "$T/sums.new" >>"$S/SHA256SUMS"
check "refused: SHA256SUMS listing karb twice" up_refused 5 'lists karb-v0.19.0 twice' v0.19.0
stage v0.19.0
echo 'this is not a checksum line' >>"$S/SHA256SUMS"
check "refused: a line that is not a sum" up_refused 5 'is not' v0.19.0
stage v0.19.0
sed 's#  karb-v0.19.0#  /tmp/karb-release/karb-v0.19.0#' "$T/sums.new" >"$S/SHA256SUMS"
check "refused: a path in SHA256SUMS" up_refused 5 'is not' v0.19.0
stage v0.19.0
head -c 5000 /dev/zero | tr '\0' 'a' >>"$S/SHA256SUMS"
check "refused: an oversized SHA256SUMS" up_refused 5 'larger than' v0.19.0

# The version the binaries report.
stage v0.19.0 'karb 0.18.9'
check "refused: karb reports another version" up_refused 5 "karb-v0.19.0 reports 'karb 0.18.9'" v0.19.0
stage v0.19.0 '' 'karb-hub 0.19.1'
check "refused: the hub reports another version" up_refused 5 'karb-hub-v0.19.0 reports' v0.19.0

# Guards.
stage v0.19.0
touch "$T/lock-held"
check "refused: another upgrade is running" up_refused 4 'another upgrade is running' v0.19.0
rm -f "$T/lock-held"
echo 1000000 >"$T/df-avail"
check "refused: too little disk for the pre-upgrade backup" up 4 v0.19.0
check "refused: ... before karb-ctl" not called '^karb-ctl'
echo 20000000 >"$T/df-avail"

# Failures keep their code, stop, and say why.
stage v0.19.0
upf
echo 1 >"$T/rc.upgrade"
check "failure: karb-ctl upgrade fails" up 1 v0.19.0
check "failure: ... no hub-upgrade, no smoke" not called '^karb-ctl (hub-upgrade|smoke)'
check "failure: ... says which step" grep -q 'upgrade: upgrade failed (exit 1)' "$T/out"
check "failure: ... is logged" grep -q 'step=upgrade result=failed code=1' "$T/syslog"
check "failure: ... work directory gone" [ ! -e "$W" ]
run_on v0.18.4-f.leads
upf
echo 1 >"$T/rc.hub-upgrade"
check "failure: hub-upgrade fails" up 1 v0.19.0
check "failure: ... no smoke" not called '^karb-ctl smoke'
check "failure: ... says the hub stayed" grep -q 'the hub stayed on its previous version' "$T/out"
run_on v0.18.4-f.leads
upf
echo 1 >"$T/rc.smoke"
check "failure: smoke fails" up 1 v0.19.0
check "failure: ... the site is rolled back" called '^karb-ctl rollback karbaft --auto$'
check "failure: ... says so" grep -q 'rolling karbaft back to karb-v0.18.4-f.leads' "$T/out"
run_on v0.19.0-f.leads
upf
touch "$T/upgrade-noop"
echo 1 >"$T/rc.smoke"
check "failure: smoke fails with no version change" up 1 v0.19.0
check "failure: ... no rollback of an older upgrade" not called '^karb-ctl rollback'
upf
link_back

if ((fails)); then
	echo "$fails karbaft-ops test(s) failed" >&2
	exit 1
fi
echo "karbaft-ops ok: $passes checks"
