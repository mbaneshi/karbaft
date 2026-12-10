#!/usr/bin/env bash
# Exercises deploy/karbaft-ops unprivileged, in a temporary root with stub
# karb-ctl, systemctl, journalctl and logger. The wrapper has no switch for
# this: the test builds its own copy with the install constants (the root
# prefix, the uid that must run it, the shell) changed, and checks that the
# shipped file still carries the production values. Run: bash deploy/test-ops.sh
set -euo pipefail
root=$(CDPATH='' cd -- "$(dirname "$0")/.." && pwd)
src=$root/deploy/karbaft-ops
T=$(mktemp -d)
T=$(cd "$T" && pwd -P)
trap 'chmod -R u+w "$T" 2>/dev/null; rm -rf "$T"' EXIT
R=$T/root
ops=$R/usr/local/sbin/karbaft-ops
me=$(id -u)

fails=0 passes=0
ok() { echo "ok   $*"; passes=$((passes + 1)); }
bad() { echo "FAIL $*" >&2; fails=$((fails + 1)); }
check() { local what=$1; shift; if "$@"; then ok "$what"; else bad "$what"; fi; }
not() { ! "$@"; }

# --- the shipped file ---------------------------------------------------------
check "shipped: shebang is /bin/bash -p" [ "$(head -1 "$src")" = '#!/bin/bash -p' ]
check "shipped: no root prefix" grep -qx "readonly R=''" "$src"
check "shipped: runs as uid 0" grep -qx 'readonly OPS_UID=0' "$src"
check "shipped: re-execs /bin/bash" grep -qx 'readonly BASH_BIN=/bin/bash' "$src"
check "shipped: no eval" not grep -Eq '(^|[^a-z_])eval([^a-z_]|$)' "$src"
check "shipped: no sh -c / bash -c" not grep -Eq '(sh|bash) -c' "$src"
# shellcheck disable=SC2016 # literal text in the script
check "shipped: journalctl only with --no-pager" grep -q '"$JOURNALCTL" --no-pager' "$src"

# --- a test root ---------------------------------------------------------------
mkdir -p "$R/usr/local/sbin" "$R/usr/bin" "$R/etc/karb" "$R/proc/4242" "$T/evil"
build() { # build [uid]: the test copy of the wrapper
	sed -e "1s|.*|#!$BASH -p|" \
		-e "s|^readonly R=''\$|readonly R='$R'|" \
		-e "s|^readonly OPS_UID=0\$|readonly OPS_UID=${1:-$me}|" \
		-e "s|^readonly BASH_BIN=/bin/bash\$|readonly BASH_BIN=$BASH|" "$src" >"$ops"
	chmod 0755 "$ops"
}
build
check "test copy differs only in the four install lines" [ "$(diff "$src" "$ops" | grep -c '^>')" = 4 ]

# Stubs. The wrapper clears the environment, so their paths are baked in.
cat >"$R/usr/local/sbin/karb-ctl" <<EOF
#!$BASH
echo "karb-ctl \$*" >>"$T/log"
env >"$T/env.karb-ctl"
case \$1 in
status) echo "SITE karbaft ok" ;;
hub-status) echo "hub active" ;;
exec) echo "karb \${*:4}" ;;
esac
exit "\$(cat "$T/rc.karb-ctl" 2>/dev/null || echo 0)"
EOF
cat >"$R/usr/bin/journalctl" <<EOF
#!$BASH
echo "journalctl \$*" >>"$T/log"
env >"$T/env.journalctl"
case " \$* " in *" --no-pager "*) ;; *) touch "$T/pager-possible" ;; esac
[ "\${PAGER-}" = cat ] && [ "\${SYSTEMD_PAGER-}" = cat ] || touch "$T/pager-possible"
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
cat >"$R/usr/bin/logger" <<EOF
#!$BASH
[ -f "$T/logger-broken" ] && exit 1
echo "\$*" >>"$T/syslog"
EOF
chmod 0755 "$R/usr/local/sbin/karb-ctl" "$R/usr/bin/"*
printf '# site host port\nkarbaft karbaft.ir 8081\nother other.example 8082\n' >"$R/etc/karb/instances"
chmod 0644 "$R/etc/karb/instances"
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
for o in exec upgrade provision deploy restore remove rollback hub-upgrade sh bash journalctl STATUS; do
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
check "env: karb-ctl sees the fixed PATH" grep -qx 'PATH=/usr/sbin:/usr/bin:/sbin:/bin' "$T/env.karb-ctl"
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

if ((fails)); then
	echo "$fails karbaft-ops test(s) failed" >&2
	exit 1
fi
echo "karbaft-ops ok: $passes checks"
