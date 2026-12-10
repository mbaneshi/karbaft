#!/usr/bin/env bash
# Exercises deploy/karb-agent-ops unprivileged, in a temporary root with a stub
# karb-ctl. The wrapper has no switch for this: the test builds its own copy
# with the install constants (root prefix, required uid) changed, and checks
# that the shipped file still carries the production values.
# Run: bash deploy/test-agent-ops.sh
set -euo pipefail
umask 022
root=$(CDPATH='' cd -- "$(dirname "$0")/.." && pwd)
src=$root/deploy/karb-agent-ops
T=$(mktemp -d)
T=$(cd "$T" && pwd -P)
trap 'rm -rf "$T"' EXIT
R=$T/root
ops=$R/usr/local/sbin/karb-agent-ops
me=$(id -u)

fails=0 passes=0
ok() { echo "ok   $*"; passes=$((passes + 1)); }
bad() { echo "FAIL $*" >&2; fails=$((fails + 1)); }
check() { local what=$1; shift; if "$@"; then ok "$what"; else bad "$what"; fi; }
not() { ! "$@"; }

# --- the shipped file ---------------------------------------------------------
check "shipped: file exists" [ -f "$src" ]
check "shipped: shebang is /usr/bin/bash -p" [ "$(head -1 "$src")" = '#!/usr/bin/bash -p' ]
check "shipped: no root prefix" grep -qx "readonly R=''" "$src"
check "shipped: runs as uid 0" grep -qx 'readonly OPS_UID=0' "$src"
# shellcheck disable=SC2016 # literal text in the script
check "shipped: karb-ctl path is fixed" grep -qx 'readonly KARB_CTL=$R/usr/local/sbin/karb-ctl' "$src"
check "shipped: env binary is fixed" grep -qx 'readonly ENV_BIN=/usr/bin/env' "$src"
check "shipped: clean PATH line" grep -qx 'PATH=/usr/sbin:/usr/bin' "$src"
check "shipped: umask 077" grep -qx 'umask 077' "$src"
check "shipped: no eval" not grep -Eq '(^|[^a-z_])eval([^a-z_]|$)' "$src"
check "shipped: sudoers line" grep -qx 'karb-agent ALL=(root) NOPASSWD: /usr/local/sbin/karb-agent-ops status' "$root/deploy/karb-agent.sudoers"

[ -f "$src" ] || { echo "FAIL: $src missing" >&2; exit 1; }

# --- a test root ---------------------------------------------------------------
mkdir -p "$R/usr/local/sbin"
build() { # build <uid>: the test copy of the wrapper
	sed -e "1s|.*|#!$BASH -p|" \
		-e "s|^readonly R=''\$|readonly R='$R'|" \
		-e "s|^readonly OPS_UID=0\$|readonly OPS_UID=$1|" "$src" >"$ops"
	chmod 0755 "$ops"
}
build "$me"
strip() { sed -E -e 1d -e '/^readonly (R|OPS_UID)=/d' "$1"; }
check "test copy differs only in the shebang and two install lines" diff <(strip "$src") <(strip "$ops")

# The stub answers only to exactly `status --json`.
cat >"$R/usr/local/sbin/karb-ctl" <<EOF2
#!$BASH
/usr/bin/env >"$T/env.dump"
[ "\$#" = 2 ] && [ "\$1" = status ] && [ "\$2" = --json ] || { echo "stub: unexpected args: \$*" >&2; exit 9; }
echo '[]'
EOF2
chmod 0755 "$R/usr/local/sbin/karb-ctl"

run() { # run <args...>: sets rc, out, err
	rc=0
	out=$("$ops" "$@" 2>"$T/err") || rc=$?
	err=$(<"$T/err")
}
refused() { # refused <what> <args...>: exit 2 with the refusal message
	local what=$1; shift
	run "$@"
	if [ "$rc" = 2 ] && [ "$err" = 'karb-agent-ops: refused' ] && [ -z "$out" ]; then ok "$what"; else bad "$what (rc=$rc err=$err out=$out)"; fi
}

run status
if [ "$rc" = 0 ] && [ "$out" = '[]' ]; then ok "status passes stdout through"; else bad "status (rc=$rc out=$out err=$err)"; fi
refused "no arguments refused"
refused "status extra refused" status extra
refused "provision x refused" provision x
refused "empty argument refused" ''
refused "status;id as one argument refused" 'status;id'
refused "status --json refused" status --json
refused "status+newline refused" $'status\n'
refused "status+space refused" 'status '
refused "-- refused" --
refused "glob s* refused" 's*'

# Environment steering must not matter: the path to karb-ctl is a constant.
mkdir -p "$T/evil"
printf '#!%s\necho EVIL\n' "$BASH" >"$T/evil/karb-ctl"
chmod 0755 "$T/evil/karb-ctl"
rc=0
out=$(PATH="$T/evil:$PATH" KARB_CTL="$T/evil/karb-ctl" REQUIRE_ROOT=0 "$ops" status 2>/dev/null) || rc=$?
rm -f "$T/env.dump"
rc=0
out=$(SYSTEMCTL=evil BASH_ENV=evil KARB_ETC=evil FOO=bar "$ops" status 2>/dev/null) || rc=$?
# bash itself adds PWD, SHLVL and _ to the stub; nothing else may appear.
got=$(grep -Ev '^(PWD|SHLVL|_|OLDPWD)=' "$T/env.dump" | sort | tr '\n' ' ')
if [ "$rc" = 0 ] && [ "$got" = 'LANG=C.UTF-8 PATH=/usr/sbin:/usr/bin ' ]; then ok "karb-ctl gets a clean environment"; else bad "child env (rc=$rc got=$got)"; fi
rc=0
out=$(PATH="$T/evil:$PATH" KARB_CTL="$T/evil/karb-ctl" REQUIRE_ROOT=0 "$ops" status 2>/dev/null) || rc=$?
if [ "$rc" = 0 ] && [ "$out" = '[]' ]; then ok "env PATH/KARB_CTL/REQUIRE_ROOT cannot steer it"; else bad "env steering (rc=$rc out=$out)"; fi

# Not the required uid: an environment refusal (3), whatever is asked.
build $((me + 1))
run status
if [ "$rc" = 3 ] && [ -z "$out" ]; then ok "wrong uid refused (exit 3)"; else bad "wrong uid (rc=$rc out=$out err=$err)"; fi
REQUIRE_ROOT=0 run status
if [ "$rc" = 3 ]; then ok "REQUIRE_ROOT=0 does not disable the uid check"; else bad "REQUIRE_ROOT=0 (rc=$rc)"; fi

echo "$passes passed, $fails failed"
[ "$fails" = 0 ]
