#!/usr/bin/env bash
# Exercises deploy/karb-job-runner unprivileged, in a temporary root with a
# stub karb-ctl. Like test-agent-ops.sh, the runner has no switch for this:
# the test builds its own copy with the install constants (root prefix,
# required uid) changed, and checks that the shipped file still carries the
# production values. The runner itself is Linux-only (GNU stat and find,
# flock); elsewhere only the shipped-file checks run.
# Run: bash deploy/test-job-runner.sh
set -euo pipefail
umask 022
root=$(CDPATH='' cd -- "$(dirname "$0")/.." && pwd)
src=$root/deploy/karb-job-runner
T=$(mktemp -d)
T=$(cd "$T" && pwd -P)
trap 'rm -rf "$T"' EXIT
R=$T/root
runner=$R/usr/local/sbin/karb-job-runner
me=$(id -u)
mygid=$(id -g)

fails=0 passes=0
ok() { echo "ok   $*"; passes=$((passes + 1)); }
bad() { echo "FAIL $*" >&2; fails=$((fails + 1)); }
check() { local what=$1; shift; if "$@"; then ok "$what"; else bad "$what"; fi; }
not() { ! "$@"; }

# --- the shipped files ----------------------------------------------------------
check "shipped: file exists" [ -f "$src" ]
check "shipped: shebang is /usr/bin/bash -p" [ "$(head -1 "$src")" = '#!/usr/bin/bash -p' ]
check "shipped: no root prefix" grep -qx "readonly R=''" "$src"
check "shipped: runs as uid 0" grep -qx 'readonly OPS_UID=0' "$src"
check "shipped: agent user is karb-agent" grep -qx 'readonly AGENT_USER=karb-agent' "$src"
# shellcheck disable=SC2016 # literal text in the script
check "shipped: karb-ctl path is fixed" grep -qx 'readonly KARB_CTL=$R/usr/local/sbin/karb-ctl' "$src"
check "shipped: clean PATH line" grep -qx 'PATH=/usr/sbin:/usr/bin' "$src"
check "shipped: umask 077" grep -qx 'umask 077' "$src"
check "shipped: set -euo pipefail" grep -qx 'set -euo pipefail' "$src"
check "shipped: no eval" not grep -Eq '(^|[^a-z_])eval([^a-z_]|$)' "$src"
check "shipped: never sources a file" not grep -Eq '(^[[:space:]]*|[;&|][[:space:]]*)(source|\.)[[:space:]]+[^[:space:]|]' "$src"
check "shipped: sudoers unchanged (one rule, status only)" [ "$(grep -v '^#' "$root/deploy/karb-agent.sudoers")" = 'karb-agent ALL=(root) NOPASSWD: /usr/local/sbin/karb-agent-ops status' ]
check "shipped: sudoers never names the runner" not grep -q 'karb-job-runner' "$root/deploy/karb-agent.sudoers"
pu=$root/deploy/karb-job-runner.path
su=$root/deploy/karb-job-runner.service
check "path unit: watches the spool" grep -qx 'PathChanged=/var/lib/karb-agent/jobs' "$pu"
check "path unit: retriggers while a job is waiting" grep -qx 'PathExistsGlob=/var/lib/karb-agent/jobs/\*.job' "$pu"
check "path unit: starts it again while a job is unfinished" grep -qx 'PathExists=/var/lib/karb-agent/running' "$pu"
check "path unit: never creates the spool" grep -qx 'MakeDirectory=no' "$pu"
check "service: oneshot" grep -qx 'Type=oneshot' "$su"
check "service: runs the installed runner" grep -qx 'ExecStart=/usr/local/sbin/karb-job-runner' "$su"
check "service: no devices" grep -qx 'PrivateDevices=yes' "$su"

# The runner never reads the vars file (free text: business name, city). Its
# bytes are copied by `head -c` and the copy is handed to karb-ctl pack-apply;
# no line naming it may parse, expand or print it.
vlines=$(grep -n 'vars' "$src" | grep -v '^[0-9]*:[[:space:]]*#' || true)
check "runner never reads the vars file" not grep -Eq '(read |mapfile|readarray|source|grep|awk|sed |cut |tr |cat |\$\(<|<<<|printf.*\$\(|echo .*\$\(< )' <<<"$vlines"
check "the vars copy is made only by head -c" [ "$(grep -c 'head -c .*vars' <<<"$vlines")" = 1 ]
# shellcheck disable=SC2016 # literal text in the script
check "the vars copy reaches karb only through pack-apply" grep -q 'pack-apply "$site" .*vars' <<<"$vlines"

if [ "$(uname -s)" != Linux ] || ! command -v flock >/dev/null; then
	echo "skip: the behaviour checks need Linux (GNU stat/find, flock)"
echo "$passes passed, $fails failed"
	[ "$fails" = 0 ]
	exit
fi

# --- a test root ------------------------------------------------------------------
A=$R/var/lib/karb-agent
mkdir -p "$R/usr/local/sbin" "$R/etc/karb" "$A/jobs" "$A/results" "$R/var/lib/private/karb" \
	"$R/srv/packs/professional" "$R/srv/versions" "$R/srv/releases" "$R/traefik"
chmod 0755 "$A"
chmod 0770 "$A/jobs" "$A/results"
echo '{}' >"$R/srv/packs/professional/pack.json"
echo '{}' >"$R/srv/packs/professional/demo.json"
for v in v1.0.0 v1.1.0-beta; do printf '#!/bin/sh\n' >"$R/srv/versions/karb-$v"; chmod 0755 "$R/srv/versions/karb-$v"; done
ln -s ../versions/karb-v1.0.0 "$R/srv/releases/new-sites"
ln -s ../versions/karb-v1.1.0-beta "$R/srv/releases/beta"
printf '# site host port\ntaban taban.ir 18310\nyousefi yousefi.ir 18320\n' >"$R/etc/karb/instances"
printf 'www\nshop-reserved\n' >"$R/etc/karb/reserved-sites"
agent_uid() { printf 'root:x:0:0::/root:/bin/sh\nkarb-agent:x:%s:%s::/:/usr/sbin/nologin\n' "$1" "$mygid" >"$R/etc/passwd"; }
agent_uid "$me"
env_default() {
	cat >"$R/etc/karb/ctl.env" <<EOF
# ctl.env for the test
TRAEFIK_DYNAMIC=/traefik
PAUSED_URL=http://127.0.0.1:18999
PROVISION_ZONE=demo.test
PROVISION_PORT_MIN=18700
PROVISION_PORT_MAX=18799
PROVISION_MAX_SITES=20
PROVISION_MIN_FREE_MB=1
PROVISION_MAX_JOBS_PER_HOUR=50
PROVISION_MAX_JOBS_PER_DAY=100
SPOOL_MAX_FILES=8
PACKS_DIR=/srv/packs
RELEASES_DIR="/srv/releases"
EOF
}
env_default
setenv() { sed -i "s|^$1=.*|$1=$2|" "$R/etc/karb/ctl.env"; }

build() { # build <uid>: the test copy of the runner
	sed -e "1s|.*|#!$BASH -p|" \
		-e "s|^readonly R=''\$|readonly R='$R'|" \
		-e "s|^readonly OPS_UID=0\$|readonly OPS_UID=$1|" "$src" >"$runner"
	chmod 0755 "$runner"
}
build "$me"
strip() { sed -E -e 1d -e '/^readonly (R|OPS_UID)=/d' "$1"; }
check "test copy differs only in the shebang and two install lines" diff <(strip "$src") <(strip "$runner")

# The stub karb-ctl: logs every call; `$T/fail-<command>` makes that command
# fail. pack-apply records what the vars file it was given looked like.
cat >"$R/usr/local/sbin/karb-ctl" <<EOF
#!$BASH
set -u
echo "\$*" >>"$T/log"
env >"$T/ctl-env"
[ \$1 != smoke ] || ls "$A/results" >"$T/at-smoke"
[ \$1 != provision ] || echo "site \$2" >"$R/etc/karb/\$2.toml"
[ ! -e "$T/say-\$1" ] || cat "$T/say-\$1" >&2
[ ! -e "$T/fail-\$1" ] || exit 1
[ ! -e "$T/rc-\$1" ] || exit "\$(cat "$T/rc-\$1")"
# A kill or a power cut in the middle of this step: the runner dies here.
[ ! -e "$T/kill-\$1" ] || { rm -f "$T/kill-\$1"; kill -9 \$PPID; exit 1; }
case \$1 in
provision)
	# What the agent would see right now.
	{ [ -e "$A/jobs/\$(cat "$T/cur")".job ] && echo spool || echo nospool; cat "$A/state/\$(cat "$T/cur")"; } >"$T/seen-at-provision" 2>&1 ;;
pack-apply)
	if [ -n "\${4:-}" ]; then
		stat -c '%u %a %h' -- "\$4" >"$T/vars-meta"
		cp -- "\$4" "$T/vars-seen"
		echo "\$4" >"$T/vars-path"
	fi ;;
pack-looks) printf 'default\ncalm\n' ;;
pack-flags) [ -e "$T/old-release" ] || printf 'demo\ncolours\n' ;;
exec)
	case "\$*" in
	*'user create-owner'*'--setup-link'*) echo 'tokABCDEFGHIJKLMNOP_0123456789-xyz' ;;
	*'user setup-link'*)
		[ ! -e "$T/owner-active" ] || exit 3
		[ ! -e "$T/relink-broken" ] || exit 1
		if [ -e "$T/relink-bad-token" ]; then echo 'not a token!'; else echo 'newABCDEFGHIJKLMNOP_0123456789-xyz'; fi ;;
	esac ;;
esac
exit 0
EOF
chmod 0755 "$R/usr/local/sbin/karb-ctl"

run() { # run: sets rc and err
	rc=0
	: >"$T/log"
	"$runner" >"$T/out" 2>"$T/err" || rc=$?
	err=$(<"$T/err")
}
n=0
newid() { n=$((n + 1)); id=$(printf '%032x' "$n"); } # sets id
put() { # put <id> <ext> <content>: as the agent writes it, 0600
	printf '%s' "$3" >"$A/jobs/$1.$2"
	chmod 0600 "$A/jobs/$1.$2"
}
VARS=$'business_name=کلینیک "دندان\' $(id) `x` {{city}}\ncity=شیراز\n'
provision() { # provision <id> <site> [release]: a job and its vars
	local rel=''
	[ -z "${3:-}" ] || rel="release=$3"$'\n'
	put "$1" vars "$VARS"
	put "$1" job "id=$1"$'\n'"verb=provision"$'\n'"site=$2"$'\n'"pack=professional"$'\n'"$rel"
	echo "$1" >"$T/cur"
}
# The state without its reason line, which has checks of its own.
state() { grep -v '^reason=' "$A/state/$1" 2>/dev/null || true; }
inv() { cksum <"$R/etc/karb/instances"; }
spool_empty() { [ -z "$(ls -A "$A/jobs")" ]; }
no_ctl() { [ ! -s "$T/log" ]; }
refused() { # refused <what> <id>: no change, no karb-ctl, the job consumed, failed=preflight
	local what=$1 id=$2
	if [ "$rc" = 0 ] && no_ctl && [ "$(inv)" = "$inv0" ] && spool_empty &&
		grep -qx 'failed=preflight' "$A/state/$id" 2>/dev/null && grep -qx 'steps=queued' "$A/state/$id"; then
		ok "$what"
	else
		bad "$what (rc=$rc err=$err state=$(state "$id") log=$(cat "$T/log"))"
	fi
}

# --- environment -----------------------------------------------------------------
build $((me + 1))
run
check "wrong uid refused (exit 3)" [ "$rc" = 3 ]
build "$me"
settings_refused() { # settings_refused <what>: exit 4, the waiting job says why, nothing built
	check "$1: exit 4, the job says host_config" [ "$rc" = 4 -a "$(state "$id" | head -3)" = $'verb=unknown\nsteps=queued\nfailed=host_config' ]
	check "$1: the job and its vars are taken away, karb-ctl not asked" [ -z "$(ls -A "$A/jobs")" -a ! -s "$T/log" ]
}
newid
provision "$id" alpha1
setenv PROVISION_ZONE 'bad zone'
run
settings_refused "bad ctl.env"
env_default
sed -i '/^SPOOL_MAX_FILES=/d' "$R/etc/karb/ctl.env"
newid
provision "$id" alpha1
run
settings_refused "missing ctl.env key"
env_default
echo 'PROVISION_MAX_SITES=99' >>"$R/etc/karb/ctl.env"
newid
provision "$id" alpha1
run
settings_refused "repeated ctl.env key"
env_default
newid
provision "$id" alpha1
chmod 0666 "$R/etc/karb/instances" 2>/dev/null || { : >"$R/etc/karb/instances"; chmod 0666 "$R/etc/karb/instances"; }
run
settings_refused "an inventory others can write"
chmod 0644 "$R/etc/karb/instances"
newid
provision "$id" alpha1
chmod 0777 "$A/jobs"
run
check "world-writable spool: exit 4" [ "$rc" = 4 -a -e "$A/jobs/$id.job" ]
chmod 0770 "$A/jobs"
rm -f "$A/jobs/"*

# --- the happy path ----------------------------------------------------------------
newid
provision "$id" alpha1
run
check "provision runs (exit 0)" [ "$rc" = 0 ]
check "state: every step, no failure" [ "$(state "$id")" = $'verb=provision\nsteps=queued,allocated,provisioned,pack_applied,owner_created,ready' ]
check "state file is 0644" [ "$(stat -c %a "$A/state/$id")" = 644 ]
check "inventory line: lowest free port, the zone" grep -qx 'alpha1 alpha1.demo.test 18700' "$R/etc/karb/instances"
check "karb-ctl: host-free, provision, pack-apply, create-owner, smoke, pages, in order" [ "$(cut -d' ' -f1 "$T/log" | tr '\n' ' ')" = 'host-free provision pack-apply exec smoke pages ' ]
check "provision uses the new-sites pointer, labelled" grep -qx "provision alpha1 $R/srv/versions/karb-v1.0.0 v1.0.0" "$T/log"
check "pack-apply gets the pack directory" grep -q "^pack-apply alpha1 $R/srv/packs/professional " "$T/log"
check "create-owner as the site's user, setup link" grep -qx "exec alpha1 -- user create-owner --config /etc/karb/alpha1.toml owner --setup-link" "$T/log"
check "karb-ctl gets a clean environment" [ "$(grep -Ev '^(PWD|SHLVL|_|OLDPWD)=' "$T/ctl-env" | sort | tr '\n' ' ')" = 'LANG=C.UTF-8 PATH=/usr/sbin:/usr/bin ' ]
check "state is written before the spool name goes (the agent always sees the job)" grep -qx 'steps=queued,allocated' "$T/seen-at-provision"
check "the job has left the spool once work starts" [ "$(head -1 "$T/seen-at-provision")" = nospool ]
check "vars copy reached pack-apply byte for byte" cmp -s "$T/vars-seen" <(printf '%s' "$VARS")
vp=$(cat "$T/vars-path")
check "vars copy sits in the runner's root-only directory" [ "${vp#"$A/runner/"}" != "$vp" ]
check "vars copy is root's, 0600, one link" [ "$(cat "$T/vars-meta")" = "$me 600 1" ]
check "vars copy removed after the job" [ ! -e "$vp" ]
check "no vars left anywhere" [ -z "$(find "$A" -name '*vars*')" ]
check "token file: the token only" [ "$(cat "$A/results/$id.token")" = 'tokABCDEFGHIJKLMNOP_0123456789-xyz' ]
check "token file: agent's, 0600" [ "$(stat -c '%u %a' "$A/results/$id.token")" = "$me 600" ]
check "token never in the state file" not grep -q tokABC "$A/state/$id"
check "token never logged" not grep -q tokABC "$T/err" "$T/out"
check "no link is handed over before the site passed its check" not grep -q token "$T/at-smoke"
check "business name never logged" not grep -q 'کلینیک' "$T/err" "$T/out"
check "site listed as provisioned" grep -qx alpha1 "$A/provisioned"
check "spool empty" spool_empty
check "work dir cleaned" [ ! -e "$A/runner/$id" ]
check "runner.lock in place" [ -f "$A/runner.lock" ]

newid
provision "$id" beta1 beta
run
check "a named release" grep -qx "provision beta1 $R/srv/versions/karb-v1.1.0-beta v1.1.0-beta" "$T/log"
check "next port" grep -qx 'beta1 beta1.demo.test 18701' "$R/etc/karb/instances"

# --- same id twice: one job, one site --------------------------------------------------
inv0=$(inv)
st0=$(state "$id")
provision "$id" gamma1
run
check "same id twice: no karb-ctl call" no_ctl
check "same id twice: inventory unchanged" [ "$(inv)" = "$inv0" ]
check "same id twice: state unchanged" [ "$(state "$id")" = "$st0" ]
check "same id twice: duplicate consumed" spool_empty

# --- refusals ---------------------------------------------------------------------------
inv0=$(inv)
newid; provision "$id" c1
setenv PROVISION_MAX_SITES 4
run; refused "host full (PROVISION_MAX_SITES)" "$id"
env_default
newid; provision "$id" c1
setenv PROVISION_MIN_FREE_MB 999999999
run; refused "low disk (PROVISION_MIN_FREE_MB)" "$id"
env_default
newid; provision "$id" c1
setenv PROVISION_MAX_JOBS_PER_HOUR 2
run; refused "rate limit per hour" "$id"
env_default
newid; provision "$id" c1
setenv PROVISION_MAX_JOBS_PER_DAY 2
run; refused "rate limit per day" "$id"
env_default
newid; provision "$id" c1
setenv PROVISION_PORT_MAX 18701
run; refused "no free port in the range" "$id"
env_default
newid; provision "$id" c1
for i in 1 2 3 4 5 6 7; do put "$(printf '%032x' $((900 + i)))" vars x; done
run
refused_cap=$(state "$id")
rm -f "$A/jobs/"*
check "spool over SPOOL_MAX_FILES refused" [ "$refused_cap" = $'verb=provision\nsteps=queued\nfailed=preflight' ]

me1=$((me + 1))
newid; provision "$id" c1
agent_uid "$me1"
run; refused "wrong owner" "$id"
agent_uid "$me"
newid; provision "$id" c1
mv "$A/jobs/$id.job" "$T/real.job"
ln -s "$T/real.job" "$A/jobs/$id.job"
run; refused "symlink" "$id"
check "symlink target untouched" [ -f "$T/real.job" ]
newid; provision "$id" c1
ln "$A/jobs/$id.job" "$T/extra-link"
run; refused "hard link" "$id"
rm -f "$T/extra-link"
newid; provision "$id" c1
rm "$A/jobs/$id.job"
mkfifo "$A/jobs/$id.job"
run; refused "a fifo is never opened" "$id"
newid; put "$id" vars "$VARS"
mkdir "$A/jobs/$id.job"
run; refused "a directory" "$id"
newid; put "$id" vars "$VARS"
put "$id" job "id=$id"$'\nverb=provision\nsite=cc1\npack=professional\n'"release=$(printf 'a%.0s' $(seq 1 30))"$'\n'
size=$(stat -c %s "$A/jobs/$id.job")
printf '%*s' $((1025 - size)) '' | tr ' ' '#' >>"$A/jobs/$id.job"
check "the oversized file is 1025 bytes" [ "$(stat -c %s "$A/jobs/$id.job")" = 1025 ]
run; refused "1025-byte job file" "$id"
newid; provision "$id" c1
head -c 2049 /dev/zero | tr '\0' a >"$A/jobs/$id.vars"
run; refused "2049-byte vars file" "$id"
job() { # job <what> <id> <content>: a provision job with these exact lines
	put "$2" vars "$VARS"
	put "$2" job "$3"
	run; refused "$1" "$2"
}
newid; job "unknown key" "$id" "id=$id"$'\nverb=provision\nsite=cc1\npack=professional\nport=18999\n'
newid; job "repeated key" "$id" "id=$id"$'\nverb=provision\nsite=cc1\nsite=c2\npack=professional\n'
newid; job "keys out of order" "$id" "id=$id"$'\nsite=cc1\nverb=provision\npack=professional\n'
newid; job "id differs from the file name" "$id" "id=$(printf '%032x' 999)"$'\nverb=provision\nsite=cc1\npack=professional\n'
newid; job "unknown verb" "$id" "id=$id"$'\nverb=remove\nsite=cc1\npack=professional\n'
newid; job "bad site" "$id" "id=$id"$'\nverb=provision\nsite=C1;id\npack=professional\n'
newid; job "site too short" "$id" "id=$id"$'\nverb=provision\nsite=ab\npack=professional\n'
newid; job "site path" "$id" "id=$id"$'\nverb=provision\nsite=../x\npack=professional\n'
newid; job "reserved site (built in)" "$id" "id=$id"$'\nverb=provision\nsite=www\npack=professional\n'
newid; job "reserved site (reserved-sites)" "$id" "id=$id"$'\nverb=provision\nsite=shop-reserved\npack=professional\n'
taken() { # taken <what> <id> <content>: refused, and the step says the name is taken
	put "$2" vars "$VARS"
	put "$2" job "$3"
	run
	check "$1" [ "$(state "$2")" = $'verb=provision\nsteps=queued\nfailed=name_taken' -a ! -s "$T/log" -a "$(inv)" = "$inv0" ]
}
newid; taken "taken site (inventory)" "$id" "id=$id"$'\nverb=provision\nsite=taban\npack=professional\n'
mkdir -p "$R/var/lib/private/karb/old1"
newid; taken "taken site (data left behind)" "$id" "id=$id"$'\nverb=provision\nsite=old1\npack=professional\n'
touch "$R/etc/karb/old2.toml"
newid; taken "taken site (config left behind)" "$id" "id=$id"$'\nverb=provision\nsite=old2\npack=professional\n'
echo x >"$R/traefik/karb-old3.yml"
newid; taken "taken site (route file)" "$id" "id=$id"$'\nverb=provision\nsite=old3\npack=professional\n'
# The route directory hidden from the runner, as ProtectHome= does to /home (#332).
mv "$R/traefik" "$R/traefik.hidden"
newid; job "route directory hidden from the runner" "$id" "id=$id"$'\nverb=provision\nsite=hidden1\npack=professional\n'
check "that refusal names TRAEFIK_DYNAMIC" grep -q 'refused: TRAEFIK_DYNAMIC is missing or not writable' "$T/err"
mv "$R/traefik.hidden" "$R/traefik"
newid; put "$id" vars "$VARS"; put "$id" job "id=$id"$'\nverb=provision\nsite=cc1\npack=nope\n'; run
check "unknown pack: refused, and the step names the packs" grep -qx 'failed=old_pack' "$A/state/$id"
newid; job "unknown release" "$id" "id=$id"$'\nverb=provision\nsite=cc1\npack=professional\nrelease=stable\n'
newid; job "release with a path" "$id" "id=$id"$'\nverb=provision\nsite=cc1\npack=professional\nrelease=../versions/karb-v1.0.0\n'
newid; job "no trailing newline" "$id" "id=$id"$'\nverb=provision\nsite=cc1\npack=professional'
newid; job "carriage return" "$id" "id=$id"$'\r\nverb=provision\nsite=cc1\npack=professional\n'
newid; job "space around =" "$id" "id=$id"$'\nverb = provision\nsite=cc1\npack=professional\n'
newid; job "blank line" "$id" "id=$id"$'\n\nverb=provision\nsite=cc1\npack=professional\n'
newid; job "NUL byte" "$id" "id=$id"$'\nverb=provision\nsite=c1\x00x\npack=professional\n'
newid; job "suspend with a pack" "$id" "id=$id"$'\nverb=suspend\nsite=alpha1\npack=professional\n'
newid; put "$id" job "id=$id"$'\nverb=provision\nsite=cc1\npack=professional\n'
run; refused "provision without its vars file" "$id"
mv "$R/srv/releases/new-sites" "$T/new-sites"
newid; provision "$id" c1
run; refused "no new-sites pointer" "$id"
mv "$T/new-sites" "$R/srv/releases/new-sites"
chmod 0777 "$R/srv/versions/karb-v1.0.0"
newid; provision "$id" c1
run; refused "a release binary others can write" "$id"
chmod 0755 "$R/srv/versions/karb-v1.0.0"
touch "$A/jobs/junk.job" "$A/jobs/$(printf '%032X' 255).job"
run
check "malformed job names are removed" spool_empty
check "malformed names: no karb-ctl call" no_ctl

# --- suspend and resume ---------------------------------------------------------------------
site_job() { put "$1" job "id=$1"$'\n'"verb=$2"$'\n'"site=$3"$'\n'; run; }
newid; site_job "$id" suspend taban
refused "suspend of a hand-provisioned site (taban) refused" "$id"
newid; site_job "$id" resume yousefi
refused "resume of a hand-provisioned site refused" "$id"
mv "$R/traefik" "$R/traefik.hidden"
newid; site_job "$id" suspend alpha1
refused "suspend refused while the route directory is hidden" "$id"
mv "$R/traefik.hidden" "$R/traefik"
newid; site_job "$id" suspend alpha1
check "suspend of a site the runner made" grep -qx 'suspend alpha1' "$T/log"
check "suspend: only that call" [ "$(wc -l <"$T/log")" = 1 ]
check "suspend: state" [ "$(state "$id")" = $'verb=suspend\nsteps=queued,suspended' ]
newid; site_job "$id" resume alpha1
check "resume of a site the runner made" grep -qx 'resume alpha1' "$T/log"
check "resume: state" [ "$(state "$id")" = $'verb=resume\nsteps=queued,resumed' ]
touch "$T/fail-suspend"
newid; site_job "$id" suspend alpha1
check "a failed suspend: failed=suspended" [ "$(state "$id")" = $'verb=suspend\nsteps=queued\nfailed=suspended' ]
rm "$T/fail-suspend"

# --- a site's own name ------------------------------------------------------------
host_job() { # host_job <id> <site> <host>
	put "$1" job "id=$1"$'\n'"verb=set-host"$'\n'"site=$2"$'\n'"host=$3"$'\n'
}
# The inventory line a provision by the stub would have left.
echo 'alpha1 alpha1.demo.test 18700' >>"$R/etc/karb/instances"
newid; host_job "$id" alpha1 shop.example.ir
run
check "set-host: karb-ctl is asked, and nothing is redirected yet" [ "$(cat "$T/log")" = 'set-host alpha1 shop.example.ir' ]
check "set-host: state" [ "$(state "$id")" = $'verb=set-host\nsteps=queued,connected' ]
sed -i 's|^alpha1 alpha1.demo.test |alpha1 shop.example.ir |' "$R/etc/karb/instances"
newid; host_job "$id" alpha1 other.example.ir
run
check "set-host: a second domain waits for the way back" grep -qx 'failed=preflight' "$A/state/$id"
check "set-host: and karb-ctl is not asked" no_ctl
newid; host_job "$id" alpha1 alpha1.demo.test
run
check "set-host: going back drops the redirect from the domain" [ "$(cat "$T/log")" = 'set-host alpha1 alpha1.demo.test --drop-old' ]
for bad in other.demo.test demo.test www.example.ir 1.2.3.4 'Shop.example.ir' 'a.ir;id'; do
	newid; host_job "$id" alpha1 "$bad"
	run
	check "set-host: $bad is refused" [ ! -s "$T/log" ]
done
newid; host_job "$id" taban shop2.example.ir
run
check "set-host: a site the runner did not make is refused" no_ctl
touch "$T/fail-set-host"
sed -i 's|^alpha1 shop.example.ir |alpha1 alpha1.demo.test |' "$R/etc/karb/instances"
newid; host_job "$id" alpha1 shop.example.ir
run
check "set-host: a failure is named" [ "$(state "$id")" = $'verb=set-host\nsteps=queued\nfailed=connected' ]
rm "$T/fail-set-host"
for pair in 75:busy 3:unrestored 1:connected; do
	echo "${pair%:*}" >"$T/rc-set-host"
	newid; host_job "$id" alpha1 shop.example.ir
	run
	check "set-host: karb-ctl's ${pair%:*} is failed=${pair#*:}" grep -qx "failed=${pair#*:}" "$A/state/$id"
done
rm "$T/rc-set-host"
# The redirect is a line of its own, asked once the certificate is there.
sed -i 's|^alpha1 alpha1.demo.test |alpha1 shop.example.ir |' "$R/etc/karb/instances"
newid; put "$id" job "id=$id"$'\nverb=set-host\nsite=alpha1\nhost=shop.example.ir\nredirect=old\n'
run
check "set-host: the redirect is asked of karb-ctl" [ "$(cat "$T/log")" = 'set-host alpha1 shop.example.ir --redirect-old' ]
newid; put "$id" job "id=$id"$'\nverb=set-host\nsite=alpha1\nhost=shop.example.ir\nredirect=all\n'
run
check "set-host: another fifth line is refused" [ ! -s "$T/log" ]
sed -i 's|^alpha1 shop.example.ir |alpha1 alpha1.demo.test |' "$R/etc/karb/instances"
# Killed in the middle: the next run does the move again, and says how it ended.
for end in connected failed; do
	newid; host_job "$id" alpha1 shop.example.ir
	cut=$id
	touch "$T/kill-set-host"
	run
	check "set-host $end: the runner was killed mid-change" [ "$rc" = 137 -a -e "$A/running" ]
	[ $end = connected ] || touch "$T/fail-set-host"
	: >"$T/log"
	run
	check "set-host $end: karb-ctl is asked again" [ "$(cat "$T/log")" = 'set-host alpha1 shop.example.ir' ]
	if [ $end = connected ]; then
		check "set-host: a killed job ends connected" [ "$(state "$cut")" = $'verb=set-host\nsteps=queued,connected' ]
	else
		check "set-host: or ends with a failure, never without a word" grep -qx 'failed=connected' "$A/state/$cut"
		rm "$T/fail-set-host"
	fi
	check "set-host $end: nothing is left marked running" [ ! -e "$A/running" ]
done
# A job waiting behind a killed one runs in the same round.
newid; host_job "$id" alpha1 shop.example.ir
cut=$id
touch "$T/kill-set-host"
run
newid; site_job "$id" suspend alpha1
next=$id
: >"$T/log"
run
check "set-host: recovery and the next job: exit 0" [ "$rc" = 0 ]
check "set-host: the killed job ended" grep -q 'connected' "$A/state/$cut"
check "set-host: the job behind it ran" [ "$(state "$next")" = $'verb=suspend\nsteps=queued,suspended' ]
: >"$T/log"
check "set-host: the dry run passes" "$runner" --dry-run-set-host alpha1 shop.example.ir
check "set-host: the dry run asks karb-ctl to change nothing" [ "$(cat "$T/log")" = 'set-host alpha1 shop.example.ir --dry-run' ]
check "set-host: the dry run refuses like a job" not "$runner" --dry-run-set-host taban shop.example.ir
sed -i '/^alpha1 /d' "$R/etc/karb/instances"

# --- two jobs queued, both done, oldest first ---------------------------------------------------
a=$(printf 'f%031x' 1) b=$(printf 'e%031x' 2)
provision "$a" ddd1
provision "$b" ddd2
touch -d '2026-01-01 00:00:01' "$A/jobs/$a.job"
touch -d '2026-01-01 00:00:02' "$A/jobs/$b.job"
run
check "two jobs: first ready" grep -q ',ready$' "$A/state/$a"
check "two jobs: second ready" grep -q ',ready$' "$A/state/$b"
check "two jobs: oldest first" [ "$(grep '^provision' "$T/log" | cut -d' ' -f2 | tr '\n' ' ')" = 'ddd1 ddd2 ' ]
check "two jobs: spool empty" spool_empty
# A job arriving while the runner holds the lock is done by the run that waits.
newid; provision "$id" ddd3
exec 8>"$A/runner.lock"
flock 8
( "$runner" >/dev/null 2>&1 ) &
waiter=$!
sleep 0.5
check "a second runner waits for the lock" [ -e "$A/jobs/$id.job" ]
flock -u 8
exec 8>&-
wait "$waiter"
check "the waiting runner did the job" grep -q ',ready$' "$A/state/$id"

# --- failure after preflight: keep everything, record the step, no retry ---------------------------
touch "$T/fail-pack-apply"
newid; provision "$id" eee1
run
check "failed pack: exit 0" [ "$rc" = 0 ]
check "failed pack: failed=pack_applied" [ "$(state "$id")" = $'verb=provision\nsteps=queued,allocated,provisioned\nfailed=pack_applied' ]
check "failed pack: inventory kept" grep -q '^eee1 eee1.demo.test ' "$R/etc/karb/instances"
check "failed pack: the site is stopped behind its paused page" grep -qx 'suspend eee1' "$T/log"
check "failed pack: nothing removed" not grep -Eq '^(remove|restore|rollback)' "$T/log"
check "failed pack: no owner created" not grep -q 'create-owner' "$T/log"
check "failed pack: not listed as provisioned" not grep -qx eee1 "$A/provisioned"
check "failed pack: vars copy removed" [ -z "$(find "$A" -name '*vars*')" ]
check "failed pack: job kept for a person" [ -f "$A/runner/$id/job" ]
check "failed pack: no token" [ ! -e "$A/results/$id.token" ]
rm "$T/fail-pack-apply"
run
check "failed pack: never retried" no_ctl
provision "$id" eee1
run
check "failed pack: the same id again is not retried" no_ctl
check "failed pack: state still says so" grep -qx 'failed=pack_applied' "$A/state/$id"
touch "$T/fail-provision"
newid; provision "$id" eee2
run
check "failed provision: failed=provisioned" [ "$(state "$id")" = $'verb=provision\nsteps=queued,allocated\nfailed=provisioned' ]
check "failed provision: inventory kept" grep -q '^eee2 ' "$R/etc/karb/instances"
check "failed provision: vars copy removed" [ -z "$(find "$A" -name '*vars*')" ]
rm "$T/fail-provision"
touch "$T/fail-smoke"
newid; provision "$id" eee3
run
check "failed readiness: failed=ready" [ "$(state "$id")" = $'verb=provision\nsteps=queued,allocated,provisioned,pack_applied,owner_created\nfailed=ready' ]
check "failed readiness: the owner's link is not handed over" [ -z "$(find "$A" -name "$id.token" -o -path "*$id/token")" ]
rm "$T/fail-smoke"

# --- a look (RFC §10.9) --------------------------------------------------------
# The look is a line of the job, after the release when there is one. It is
# asked of the pack before a name or a port is taken, and goes to pack-apply.
look_job() { # look_job <id> <site> <lines after pack>
	put "$1" vars "$VARS"
	put "$1" job "id=$1"$'\n'"verb=provision"$'\n'"site=$2"$'\n'"pack=professional"$'\n'"$3"
	echo "$1" >"$T/cur"
}
newid; look_job "$id" look1 $'look=calm\n'
run
check "a look: the site is built" [ "$(state "$id")" = $'verb=provision\nsteps=queued,allocated,provisioned,pack_applied,owner_created,ready' ]
check "a look: asked of the pack first, with the release that applies it" [ "$(head -1 "$T/log")" = "pack-looks $R/srv/versions/karb-v1.0.0 $R/srv/packs/professional" ]
check "a look: pack-apply gets it after the vars copy" grep -Eq "^pack-apply look1 $R/srv/packs/professional $A/runner/$id/vars calm$" "$T/log"
ln -s ../versions/karb-v1.0.0 "$R/srv/releases/stable"
newid; look_job "$id" look2 $'release=stable\nlook=calm\n'
run
check "a release and a look: both honoured" grep -Eq "^pack-apply look2 .* calm$" "$T/log"
rm "$R/srv/releases/stable"
newid; provision "$id" look3
run
check "no look: pack-apply gets none, and the pack is not asked" [ "$(grep -c '^pack-looks ' "$T/log")" = 0 -a "$(grep -c "^pack-apply look3 $R/srv/packs/professional $A/runner/$id/vars$" "$T/log")" = 1 ]
# Refused before anything is built: nothing but the question to the pack.
only_asked() { # only_asked <what> <id>
	if [ "$rc" = 0 ] && [ "$(cut -d' ' -f1 "$T/log" | sort -u)" = pack-looks ] && [ "$(inv)" = "$inv0" ] && spool_empty &&
		grep -qx 'failed=preflight' "$A/state/$2" && grep -qx 'steps=queued' "$A/state/$2"; then
		ok "$1"
	else
		bad "$1 (rc=$rc err=$err state=$(state "$2") log=$(cat "$T/log"))"
	fi
}
inv0=$(inv)
newid; look_job "$id" look4 $'look=warm\n'
run; only_asked "a look the pack does not have: refused, nothing built" "$id"
check "the log says why" grep -q 'a look this pack does not have' "$T/err"
touch "$T/fail-pack-looks"
newid; look_job "$id" look4 $'look=calm\n'
run; only_asked "the pack's looks cannot be read: refused, nothing built" "$id"
rm "$T/fail-pack-looks"
newid; look_job "$id" look4 $'look=default\n'
run; refused "the look default is not a look" "$id"
newid; look_job "$id" look4 $'look=c\n'
run; refused "a one-letter look" "$id"
newid; look_job "$id" look4 $'look=9calm\n'
run; refused "a look that starts with a digit" "$id"
newid; look_job "$id" smpl1 $'sample=1\n'
run
check "sample data: pack-apply gets no look and the word sample" grep -Eq "^pack-apply smpl1 $R/srv/packs/professional $A/runner/$id/vars - sample$" "$T/log"
newid; look_job "$id" smpl2 $'look=calm\nsample=1\n'
run
check "a look and sample data: both reach pack-apply" grep -Eq "^pack-apply smpl2 .* calm sample$" "$T/log"
newid; look_job "$id" smpl4 $'primary=112233\naccent=aabbcc\n'
run
check "colours reach pack-apply" grep -Eq "^pack-apply smpl4 .* - primary=#112233 accent=#aabbcc$" "$T/log"
inv0=$(inv)
newid; look_job "$id" smpl5 $'primary=red\n'
run; refused "a colour that is not one" "$id"
newid; look_job "$id" smpl3 $'sample=yes\n'
run; refused "a sample line that is not sample=1" "$id"
newid; look_job "$id" look4 $'look=calm\nrelease=stable\n'
run; refused "a look before the release" "$id"
newid; look_job "$id" look4 $'look=calm\nlook=calm\n'
run; refused "a look given twice" "$id"

# --- relink: a new setup link for the owner (#355) -------------------------------------------
inv0=$(inv) # `refused` compares against the inventory as it is now
newid; site_job "$id" relink taban
refused "relink of a hand-provisioned site refused" "$id"
newid; put "$id" job "id=$id"$'\nverb=relink\nsite=alpha1\npack=professional\n'; run
refused "relink with a pack line refused" "$id"
# A relink writes no route file: it still works with the route directory out
# of reach (#332), while a suspend there is refused.
mv "$R/traefik" "$R/traefik.hidden"
newid; site_job "$id" suspend alpha1
refused "suspend with the route directory hidden is refused" "$id"
newid; site_job "$id" relink alpha1
check "relink with the route directory hidden still issues a link" [ "$(state "$id")" = $'verb=relink\nsteps=queued,link_issued' ]
mv "$R/traefik.hidden" "$R/traefik"
rm -f "$A/runner/relinks"
newid; site_job "$id" relink alpha1
check "relink: exactly the site's setup-link command" grep -qx 'exec alpha1 -- user setup-link --config /etc/karb/alpha1.toml owner' "$T/log"
check "relink: only that call" [ "$(wc -l <"$T/log")" = 1 ]
check "relink: state" [ "$(state "$id")" = $'verb=relink\nsteps=queued,link_issued' ]
check "relink: the token is handed to the agent" [ "$(cat "$A/results/$id.token")" = 'newABCDEFGHIJKLMNOP_0123456789-xyz' ]
check "relink: the token file is the agent's, 0600" [ "$(stat -c '%u %a' "$A/results/$id.token")" = "$(id -u) 600" ]
check "relink: no token in the state, the log or the output" sh -c "! grep -rq newABCDEF '$A/state' '$T/err' '$T/out'"
check "relink: the work directory is gone" [ ! -e "$A/runner/$id" ]
touch "$T/owner-active"
newid; site_job "$id" relink alpha1
check "relink of an owner who signed in: failed=owner_active" [ "$(state "$id")" = $'verb=relink\nsteps=queued\nfailed=owner_active' ]
check "owner active: no token file" [ ! -e "$A/results/$id.token" ]
rm "$T/owner-active"
touch "$T/relink-bad-token"
newid; site_job "$id" relink alpha1
check "relink with output that is not a token: failed=link_issued" [ "$(state "$id")" = $'verb=relink\nsteps=queued\nfailed=link_issued' ]
check "bad token: nothing handed over, nothing left" [ ! -e "$A/results/$id.token" ] && [ ! -e "$A/runner/$id" ]
rm "$T/relink-bad-token"
newid; site_job "$id" relink alpha1
refused "a fourth relink for one site in a day refused" "$id"
newid; site_job "$id" suspend alpha1
check "the relink limit does not stop other verbs" grep -qx 'suspend alpha1' "$T/log"

# A host too old for what was asked: refused before anything is built.
too_old() { # too_old <what> <id> <step>
	if [ "$rc" = 0 ] && [ "$(grep -c '^provision ' "$T/log")" = 0 ] && [ "$(inv)" = "$inv0" ] && spool_empty &&
		grep -qx "failed=$3" "$A/state/$2" && grep -qx 'steps=queued' "$A/state/$2"; then
		ok "$1"
	else
		bad "$1 (rc=$rc err=$err state=$(state "$2") log=$(cat "$T/log"))"
	fi
}
inv0=$(inv)
touch "$T/old-release"
newid; look_job "$id" aged-host1 $'sample=1\n'
run; too_old "sample data on a release without it: refused" "$id" old_release
newid; look_job "$id" aged-host2 $'primary=112233\n'
run; too_old "a colour on a release without it: refused" "$id" old_release
rm "$T/old-release"
touch "$T/fail-pack-flags"
newid; look_job "$id" aged-host3 $'sample=1\n'
run; too_old "a karb-ctl that cannot say what the release does: refused" "$id" old_release
rm "$T/fail-pack-flags"
mv "$R/srv/packs/professional/demo.json" "$T/demo.json"
newid; look_job "$id" aged-host4 $'sample=1\n'
run; too_old "sample data from an old pack folder: refused" "$id" old_pack
check "the log says why" grep -q 'this pack has no sample data' "$T/err"
mv "$T/demo.json" "$R/srv/packs/professional/demo.json"
# Every optional line at once: nine lines.
ln -s ../versions/karb-v1.0.0 "$R/srv/releases/stable"
newid; look_job "$id" smpl6 $'release=stable\nlook=calm\nsample=1\nprimary=112233\naccent=aabbcc\n'
[ "$(wc -l <"$A/jobs/$id.job")" -eq 9 ] || echo "not nine lines: $(wc -l <"$A/jobs/$id.job")"
run
check "a nine-line job: all of it reaches pack-apply" grep -Eq "^pack-apply smpl6 .* calm sample primary=#112233 accent=#aabbcc$" "$T/log"
rm "$R/srv/releases/stable"
# --- a job begun and not finished (a kill, a power cut) --------------------------
setenv PROVISION_MAX_SITES 99
setenv PROVISION_PORT_MAX 18799
setenv PROVISION_MAX_JOBS_PER_HOUR 500
setenv PROVISION_MAX_JOBS_PER_DAY 500
cut_at() { # cut_at <karb-ctl command> <site>: a job whose runner dies in that step
	newid
	provision "$id" "$2"
	touch "$T/kill-$1"
	run
}
n_site=0
for pair in provision:provisioned:allocated pack-apply:pack_applied:provisioned \
	exec:owner_created:pack_applied smoke:ready:owner_created; do
	IFS=: read -r cmd step_name last <<<"$pair"
	n_site=$((n_site + 1))
	s="cut$n_site"
	cut_at "$cmd" "$s"
	cut=$id
	check "$step_name: the runner was killed, the job is marked as running" [ "$rc" = 137 -a -e "$A/running" ]
	run
	check "$step_name: the next run marks it failed there" grep -qx "failed=$step_name" "$A/state/$cut"
	check "$step_name: and nothing past $last" grep -Eq "^steps=queued(,[a-z_]+)*,?$last\$|^steps=queued,$last\$" "$A/state/$cut"
	check "$step_name: the site is paused at once" grep -qx "suspend $s" "$T/log"
	check "$step_name: nothing removed, nothing retried" not grep -Eq '^(remove|provision|pack-apply|exec)' "$T/log"
	check "$step_name: no vars, no token, no mark left" [ -z "$(find "$A" -name '*vars*' -o -name "$cut.token" -o -name running)" ]
	check "$step_name: not listed as provisioned" not grep -qx "$s" "$A/provisioned"
	run
	check "$step_name: a further run does nothing" no_ctl
	newid
	provision "$id" "$s"
	run
	check "$step_name: tried again, the half-built site is cleared first" [ "$(head -1 "$T/log")" = "remove $s" ]
	check "$step_name: and built" grep -q ',ready$' "$A/state/$id"
	check "$step_name: the old config is kept, not deleted" grep -qx "site $s" "$A/runner/$cut/cleared/config.toml"
	check "$step_name: one inventory line" [ "$(grep -c "^$s " "$R/etc/karb/instances")" = 1 ]
done

# Stopped after the check had passed, before the link was handed over.
cut_at smoke late1
echo late1 >>"$A/provisioned"
run
check "stopped after the check: ready" grep -q ',ready$' "$A/state/$id"
check "stopped after the check: the token is there" [ -s "$A/results/$id.token" ]

# A step that failed by itself is cleared on the next try too.
touch "$T/fail-pack-apply"
newid; provision "$id" again1
run
rm "$T/fail-pack-apply"
newid; provision "$id" again1
run
check "after a failed pack: cleared and built" grep -q ',ready$' "$A/state/$id"

# Clearing that stops half way is finished by the next try.
cut_at pack-apply half1
half=$id
run
mkdir -p "$R/var/lib/private/karb/half1" "$A/runner/$half/cleared/data/in-the-way"
echo db >"$R/var/lib/private/karb/half1/karb.db"
newid; provision "$id" half1
run
check "a move that fails: said, and may be tried again" [ "$(state "$id")" = $'verb=provision\nsteps=queued\nfailed=preflight' ]
check "with the config already set aside" [ ! -e "$R/etc/karb/half1.toml" -a -e "$A/runner/$half/cleared/config.toml" ]
rm -r "$A/runner/$half/cleared/data"
newid; provision "$id" half1
run
check "the next try finishes the clearing and builds" grep -q ',ready$' "$A/state/$id"
check "the data is set aside, not lost" [ -s "$A/runner/$half/cleared/data/karb.db" ]
check "one inventory line after it" [ "$(grep -c '^half1 ' "$R/etc/karb/instances")" = 1 ]

# What was set aside has an end.
check "it has a date to go by" [ "$(cat "$A/runner/$half/cleared/keep-until")" -gt "$(($(date +%s) + 29 * 86400))" ]
run
check "and stays until then" [ -d "$A/runner/$half/cleared" ]
echo 1 >"$A/runner/$half/cleared/keep-until"
run
check "then goes" [ ! -e "$A/runner/$half/cleared" ]

# A clearing cut off and not tried again for longer than that is still finished.
cut_at pack-apply half2
half=$id
run
mkdir -p "$R/var/lib/private/karb/half2" "$A/runner/$half/cleared/data/in-the-way"
echo db >"$R/var/lib/private/karb/half2/karb.db"
newid; provision "$id" half2
run
echo 1 >"$A/runner/$half/cleared/keep-until"
run
check "an unfinished clearing is not swept" [ -e "$A/runner/$half/cleared/config.toml" ]
rm -r "$A/runner/$half/cleared/data"
newid; provision "$id" half2
run
check "it is finished and the site built" grep -q ',ready$' "$A/state/$id"
run
check "and then swept" [ ! -e "$A/runner/$half/cleared" ]

# Left alone: a config a person wrote again, and a site that reached ready.
cut_at pack-apply hand1
run
rm "$R/etc/karb/hand1.toml"
echo 'by hand' >"$R/etc/karb/hand1.toml"
newid; provision "$id" hand1
run
check "a config written again by hand: left alone" [ "$(state "$id")" = $'verb=provision\nsteps=queued\nfailed=name_taken' -a ! -s "$T/log" ]
check "and still there" grep -qx 'by hand' "$R/etc/karb/hand1.toml"
newid; provision "$id" cut1
run
check "a site that reached ready: left alone" [ "$(state "$id")" = $'verb=provision\nsteps=queued\nfailed=name_taken' -a ! -s "$T/log" ]

# Stopped before the name was in the inventory: nothing to pause.
newid
provision "$id" early1
mkdir -p "$A/runner/$id"
cp "$A/jobs/$id.job" "$A/runner/$id/job"
printf 'verb=provision\nsteps=queued\n' >"$A/state/$id"
echo "$id" >"$A/running"
run
check "stopped while queued: failed=allocated, no karb-ctl" [ "$(state "$id")" = $'verb=provision\nsteps=queued\nfailed=allocated' -a ! -s "$T/log" ]
check "and the waiting copy of the job is dropped" spool_empty

# A suspend cut off says so.
touch "$T/kill-suspend"
newid; put "$id" job "id=$id"$'\nverb=suspend\nsite=cut1\n'
run
run
check "a suspend cut off: failed=suspended" [ "$(state "$id")" = $'verb=suspend\nsteps=queued\nfailed=suspended' ]

# The mark is taken back even when our settings are unreadable, so the path
# unit is not started again and again.
cut_at pack-apply bad1
cut=$id
setenv PROVISION_ZONE 'bad zone'
run
check "bad ctl.env after a kill: the job is still marked and the site paused" [ "$rc" = 4 -a ! -e "$A/running" ]
check "and it says where it stopped" grep -qx 'failed=pack_applied' "$A/state/$cut"
env_default

rm -f "$A/jobs/"*
setenv PROVISION_MAX_SITES 99
setenv PROVISION_MAX_JOBS_PER_HOUR 99
setenv PROVISION_MAX_JOBS_PER_DAY 99
# Only the oldest waiting job is told; the others wait for the host to be put right.
newid; first=$id; provision "$first" beta1
touch -d '1 minute ago' "$A/jobs/$first.job"
newid; second=$id; provision "$second" beta2
setenv PROVISION_ZONE 'bad zone'
run
check "host settings: the oldest job is told, with the reason" grep -qx 'reason=ctl.env: bad PROVISION_ZONE' "$A/state/$first"
check "host settings: the next one waits" [ -e "$A/jobs/$second.job" -a -e "$A/jobs/$second.vars" -a ! -e "$A/state/$second" ]
run
check "host settings: a later run tells no other job" [ "$rc" = 4 -a -e "$A/jobs/$second.job" -a ! -e "$A/state/$second" ]
env_default
setenv PROVISION_MAX_SITES 99
setenv PROVISION_MAX_JOBS_PER_HOUR 99
setenv PROVISION_MAX_JOBS_PER_DAY 99
run
check "host settings put right: the waiting job runs" grep -qx 'steps=queued,allocated,provisioned,pack_applied,owner_created,ready' "$A/state/$second"

# Why a job failed stands in its state, without a value from the details file.
echo 'Error: vars line 2: phone takes 4 to 20 digits' >"$T/say-pack-apply"
printf '%s\n' 'Error: no page for شیراز' 'karb-ctl: city=شیراز refused' 'some other chatter' >>"$T/say-pack-apply"
touch "$T/fail-pack-apply"
newid; provision "$id" why1; run
check "a failed job: the reason is in its state" grep -q '^reason=Error: vars line 2: phone takes 4 to 20 digits' "$A/state/$id"
check "the reason holds no value of the details file, no other chatter" not grep -Eq 'شیراز|city=|chatter' "$A/state/$id"
check "a failed build: its daily backup is switched off" grep -qx 'backup-off why1' "$T/log"
rm -f "$T/fail-pack-apply" "$T/say-pack-apply"
newid; provision "$id" admin; run
check "a refused job says why" grep -qx 'reason=reserved name' "$A/state/$id"
printf 'karb-ctl: why2 is not ok\n' >"$T/say-smoke"
touch "$T/fail-smoke"
newid; provision "$id" why2; run
check "failed at the check: the reason" grep -qx 'reason=karb-ctl: why2 is not ok' "$A/state/$id"
check "failed at the check: its daily backup is switched off" grep -qx 'backup-off why2' "$T/log"
rm -f "$T/fail-smoke" "$T/say-smoke"

# --- an operator's order: its own root-only spool, the same parser ----------------
O=$A/orders
mkdir -m 0700 -p "$O"
order_job() { # order_job <id> <site> <extra lines>
	printf '%s' "$VARS" >"$O/$1.vars"
	printf 'id=%s\nverb=provision\nsite=%s\npack=professional\n%s' "$1" "$2" "$3" >"$O/$1.job"
	chmod 0600 "$O/$1.vars" "$O/$1.job"
	echo "$1" >"$T/cur"
}
printf '{\n "version": 2,\n "modules": ["leads"]\n}\n' >"$R/srv/packs/professional/pack.json"
newid; put "$id" vars "$VARS"
put "$id" job "id=$id"$'\n'"verb=provision"$'\n'"site=agent9"$'\n'"pack=professional"$'\n'"features=leads"$'\n'
run
check "the agent's spool cannot name features" grep -qx 'failed=preflight' "$A/state/$id"
printf '# a note\nkeep keep.test 18999 # kept' >>"$R/etc/karb/instances"
newid; order_job "$id" ordered1 $'features=leads.faq\n'; run
check "an order is built to ready" grep -qx 'steps=queued,allocated,provisioned,pack_applied,owner_created,ready' "$A/state/$id"
check "its link stays root's, not in the agent's results" [ -s "$O/$id.token" -a ! -e "$A/results/$id.token" ]
check "what it was built from is recorded" grep -qE '^pack=professional 2 [0-9a-f]{64}$' "$R/etc/karb/built/ordered1"
check "the record holds the features asked for" grep -qx 'recipe=look:default features:leads.faq sample:0 primary:- accent:-' "$R/etc/karb/built/ordered1"
check "the record holds nothing a person typed" not grep -q 'شیراز' "$R/etc/karb/built/ordered1"
check "the pack cut for the order is gone" [ -z "$(ls -A "$A/order-packs")" ]
check "a line without a newline or with a note stays whole" grep -qx 'keep keep.test 18999 # kept' "$R/etc/karb/instances"
check "and the new line stands alone" grep -qE '^ordered1 ordered1\.demo\.test [0-9]+$' "$R/etc/karb/instances"
# a half-built site someone has signed in to is not cleared
touch "$T/fail-pack-apply"
newid; order_job "$id" used1 ''; run
mkdir -p "$R/var/lib/private/karb/used1"
rm "$T/fail-pack-apply"
echo 3 >"$T/rc-unused"
newid; order_job "$id" used1 ''; run
check "a site someone is in is not cleared" [ -d "$R/var/lib/private/karb/used1" ]
check "and the job is told the name is taken" grep -qx 'failed=name_taken' "$A/state/$id"
check "karb-ctl remove was not asked" not grep -q '^remove' "$T/log"
rm "$T/rc-unused"

echo "$passes passed, $fails failed"
[ "$fails" = 0 ]
