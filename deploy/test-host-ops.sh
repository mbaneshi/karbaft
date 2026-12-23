#!/usr/bin/env bash
# Exercises deploy/karb-host-ops unprivileged, in a temporary root with stub
# karb-ctl, systemd-run, logger, flock and df (the file tools are the real
# ones). As deploy/test-ops.sh: the test builds its own copy with the install
# constants changed and checks the shipped file carries the production
# values. Run: bash deploy/test-host-ops.sh
set -euo pipefail
umask 022
root=$(CDPATH='' cd -- "$(dirname "$0")/.." && pwd)
src=$root/deploy/karb-host-ops
T=$(mktemp -d)
T=$(cd "$T" && pwd -P)
trap '[ -n "${KEEP:-}" ] || { chmod -R u+w "$T" 2>/dev/null; rm -rf "$T"; }' EXIT
R=$T/root
ops=$R/usr/local/sbin/karb-host-ops
me=$(id -u)
my_gid=$(id -g)
me_name=$(id -un)

fails=0 passes=0
ok() { echo "ok   $*"; passes=$((passes + 1)); }
bad() { echo "FAIL $*" >&2; fails=$((fails + 1)); }
check() { local what=$1; shift; if "$@"; then ok "$what"; else bad "$what"; fi; }
not() { ! "$@"; }
sha() { if command -v sha256sum >/dev/null; then sha256sum "$1"; else shasum -a 256 "$1"; fi | cut -c1-64; }

# --- the shipped file ---------------------------------------------------------
check "shipped: shebang is /usr/bin/bash -p" [ "$(head -1 "$src")" = '#!/usr/bin/bash -p' ]
check "shipped: no root prefix" grep -qx "readonly R=''" "$src"
check "shipped: runs as uid 0" grep -qx 'readonly OPS_UID=0' "$src"
check "shipped: installs as gid 0" grep -qx 'readonly OPS_GID=0' "$src"
check "shipped: re-execs /usr/bin/bash" grep -qx 'readonly BASH_BIN=/usr/bin/bash' "$src"
check "shipped: checks the system tools, bash included" grep -qx "readonly SYS_BINS='/usr/bin/bash /usr/bin/du /usr/bin/env /usr/bin/find /usr/bin/readlink /usr/bin/sed /usr/bin/sort /usr/bin/wc'" "$src"
check "shipped: stages are ubuntu's" grep -qx 'readonly OPERATOR=ubuntu' "$src"
check "shipped: no eval" not grep -Eq '(^|[^a-z_])eval([^a-z_]|$)' "$src"
check "shipped: no sh -c / bash -c" not grep -Eq '(sh|bash) -c' "$src"
check "shipped: exactly three verbs and help" [ "$(grep -Ec '^(install-new-sites|install-packs|upgrade-site|help)\)$' "$src")" = 4 ]

# --- a test root ---------------------------------------------------------------
L=$R/usr/local/lib/karb
mkdir -p "$R/usr/local/sbin" "$R/usr/bin" "$R/etc/karb" "$R/etc/systemd/system" "$R/run" "$R/tmp" \
	"$L/versions" "$L/sites" "$R/usr/local/share/karb" "$R/var/lib/karb-agent" \
	"$R/var/lib/private/karb" "$R/home/ubuntu" "$T/evil"
build() { # build [operator]: the test copy of the wrapper
	sed -e "1s|.*|#!$BASH -p|" \
		-e "s|^readonly R=''\$|readonly R='$R'|" \
		-e "s|^readonly OPS_UID=0\$|readonly OPS_UID=$me|" \
		-e "s|^readonly OPS_GID=0\$|readonly OPS_GID=$my_gid|" \
		-e "s|^readonly BASH_BIN=/usr/bin/bash\$|readonly BASH_BIN=$BASH|" \
		-e "s|^readonly SYS_BINS='/usr/bin/bash |readonly SYS_BINS='|" \
		-e "s|^readonly OPERATOR=ubuntu\$|readonly OPERATOR=${1:-$me_name}|" "$src" >"$ops"
	chmod 0755 "$ops"
}
build
strip() { sed -E -e 1d -e '/^readonly (R|OPS_UID|OPS_GID|BASH_BIN|SYS_BINS|OPERATOR)=/d' "$1"; }
check "test copy differs only in the seven install lines" diff <(strip "$src") <(strip "$ops")

cat >"$R/usr/local/sbin/karb-ctl" <<EOF
#!$BASH
echo "karb-ctl \$*" >>"$T/log"
env >"$T/env.karb-ctl"
if [ "\$1" = upgrade ] && [ ! -f "$T/rc.upgrade" ] && [ ! -f "$T/upgrade-noop" ]; then
	/bin/ln -sfn "\$3" "$L/sites/\$2"
fi
rc=0
[ -f "$T/rc.\$1" ] && rc=\$(<"$T/rc.\$1")
exit "\$rc"
EOF
cat >"$R/usr/bin/systemd-run" <<EOF
#!$BASH
echo "systemd-run \$*" >>"$T/log"
if [ "\${*: -1}" = --version ]; then exec "\${@: -2:1}" --version; fi
EOF
cat >"$R/usr/bin/flock" <<EOF
#!$BASH
[ ! -f "$T/lock-held" ]
EOF
cat >"$R/usr/bin/df" <<EOF
#!$BASH
printf 'Filesystem 1024-blocks Used Available Capacity Mounted on\n/dev/x 99999999 1 %s 1%% /\n' "\$(<"$T/df-avail")"
EOF
echo 20000000 >"$T/df-avail"
cat >"$R/usr/bin/logger" <<EOF
#!$BASH
[ -f "$T/logger-broken" ] && exit 1
echo "\$*" >>"$T/syslog"
EOF
# The file tools: the real ones. mv -T is GNU's; elsewhere it is emulated
# with rename(2), which is what GNU mv -T does on one filesystem.
for t in cp ln rm mkdir chmod chown; do
	p=/bin/$t
	[ -x "$p" ] || p=/usr/sbin/$t
	printf '#!%s\nexec %s "$@"\n' "$BASH" "$p" >"$R/usr/bin/$t"
done
cat >"$R/usr/bin/mv" <<EOF
#!$BASH
if /bin/mv --version >/dev/null 2>&1; then exec /bin/mv "\$@"; fi
t=0 a=()
for x in "\$@"; do case \$x in -T) t=1 ;; -f | --) ;; *) a+=("\$x") ;; esac; done
if [ "\$t" = 1 ]; then exec perl -e 'rename(\$ARGV[0], \$ARGV[1]) or die "mv: \$!\n"' "\${a[@]}"; fi
exec /bin/mv -f "\${a[@]}"
EOF
cat >"$R/usr/bin/sha256sum" <<EOF
#!$BASH
[ "\$1" = -- ] && shift
if command -v sha256sum >/dev/null; then exec sha256sum -- "\$@"; fi
exec shasum -a 256 "\$@"
EOF
chmod 0755 "$R/usr/local/sbin/karb-ctl" "$R/usr/bin/"*
for u in karb@.service karb-backup@.service karb-backup@.timer; do echo "# $u" >"$R/etc/systemd/system/$u"; done
# demo1 and demo2 were made by the job runner; clinic is a hand-made site.
printf '# site host port\ndemo1 demo1.karbaft.ir 18401\ndemo2 demo2.karbaft.ir 18402\nclinic clinic.karbaft.ir 18310\n' >"$R/etc/karb/instances"
printf 'demo1\ndemo2\n' >"$R/var/lib/karb-agent/provisioned"
chmod 0644 "$R/etc/karb/instances" "$R/var/lib/karb-agent/provisioned"
for c in demo1 demo2 clinic; do
	echo 'x = 1' >"$R/etc/karb/$c.toml"
	chmod 0600 "$R/etc/karb/$c.toml"
done
mkver() { # mkver <label>: an installed version
	printf '#!/bin/sh\necho "karb x"\n' >"$L/versions/karb-$1"
	chmod 0755 "$L/versions/karb-$1"
}
mkver v0.18.4-f.leads
mkver v0.19.0-f.leads
mkver v0.19.0-f.leads.shop
for c in demo1 demo2 clinic; do ln -sfn "$L/versions/karb-v0.18.4-f.leads" "$L/sites/$c"; done
find "$R" -type d -exec chmod 0755 {} +
chmod 1777 "$R/tmp"
chmod 0755 "$T"

run() { "$ops" "$@" >"$T/out" 2>&1; }
reset() { rm -f "$T/log" "$T/env."* "$T/rc."* "$T/upgrade-noop"; : >"$T/log"; : >"$T/syslog"; }
called() { grep -q -e "$1" "$T/log"; }
quiet() { ! grep -q '^karb-ctl' "$T/log"; }
# refused <code> <reason grep> <args...>
refused() {
	local want=$1 why=$2 rc=0
	shift 2
	reset
	"$ops" "$@" >"$T/out" 2>&1 || rc=$?
	[ "$rc" = "$want" ] && grep -q -- "$why" "$T/out" && quiet && [ ! -e "$R/var/lib/karb-host-ops" ]
}

# --- general -------------------------------------------------------------------
check "refused: no operation" refused 2 'no operation'
for o in status exec upgrade provision deploy rollback remove restore suspend resume pack-apply hub-upgrade sh INSTALL-PACKS; do
	check "refused: unknown op $o" refused 2 'unknown operation' "$o" x
done
check "help" run help
check "refused: five arguments" refused 2 'too many' upgrade-site demo1 v0.19.0 leads x
# shellcheck disable=SC2016 # literal metacharacters are the point
check "refused: \$(id) in an argument" refused 2 'not allowed' install-packs '/home/ubuntu/$(id)'
check "refused: a space in an argument" refused 2 'not allowed' install-packs '/home/ubuntu/a b'
check "refused: a newline in an argument" refused 2 'not allowed' upgrade-site $'demo1\nid' v0.19.0 leads
reset
SUDO_USER=ubuntu run help
check "log: the caller is SUDO_USER" grep -q 'caller=ubuntu op=start args=help' "$T/syslog"
touch "$T/logger-broken"
check "log: a broken logger stops the run" refused 3 'cannot log' help
rm -f "$T/logger-broken"
rm -f "$T/pwned"
printf 'touch %s/pwned\n' "$T" >"$T/evil/bashenv"
reset
env BASH_ENV="$T/evil/bashenv" PATH="$T/evil:$PATH" KARB_LIB="$T/evil" "$ops" help >"$T/out" 2>&1 || true
check "env: a hostile environment has no effect" [ ! -e "$T/pwned" ]
reset
rc=0
env KARB_HOST_OPS_REEXEC=1 FOO=1 "$ops" help >"$T/out" 2>&1 || rc=$?
check "env: a forged re-exec marker is refused" [ "$rc" = 3 ]
chmod g+w "$ops"
check "install: a group-writable wrapper is refused" refused 3 'group- or other-writable' help
chmod 0755 "$ops"
chmod g+w "$R/usr/local/sbin/karb-ctl"
check "install: a group-writable karb-ctl is refused" refused 3 'group- or other-writable' help
chmod 0755 "$R/usr/local/sbin/karb-ctl"
chmod o+w "$L/versions"
check "install: an other-writable versions directory is refused" refused 3 'group- or other-writable' help
chmod 0755 "$L/versions"

# --- install-new-sites -----------------------------------------------------------
S=$R/tmp/karb-agent-stage
stage() { # stage <name> [--version output]
	if [ -L "$S" ]; then rm -f "$S"; fi
	rm -rf "$S"
	mkdir -m 0755 "$S"
	printf '#!/bin/sh\necho "%s"\n' "$2" >"$S/$1"
	chmod 0755 "$S/$1"
	printf '%s  %s\n' "$(sha "$S/$1")" "$1" >"$T/sums.new"
	cp "$T/sums.new" "$S/SHA256SUMS"
}
P=$L/releases/new-sites
stage karb-v0.20.0-f.leads 'karb 0.20.0'
reset
check "install-new-sites v0.20.0 leads" run install-new-sites v0.20.0 leads
check "install-new-sites: the version is installed" cmp -s "$L/versions/karb-v0.20.0-f.leads" "$S/karb-v0.20.0-f.leads"
check "install-new-sites: ... 0755" [ -n "$(find "$L/versions/karb-v0.20.0-f.leads" -perm 0755 -user "$me")" ]
check "install-new-sites: new-sites points at it" [ "$(readlink "$P")" = "$L/versions/karb-v0.20.0-f.leads" ]
check "install-new-sites: the releases directory is root's 0755" [ -n "$(find "$L/releases" -maxdepth 0 -perm 0755 -user "$me")" ]
check "install-new-sites: run sandboxed for --version" called 'systemd-run .*DynamicUser=yes.*PrivateNetwork=yes.*--version$'
check "install-new-sites: no karb-ctl" quiet
check "install-new-sites: logged" grep -q 'op=install-new-sites new-sites=karb-v0.20.0-f.leads' "$T/syslog"
check "install-new-sites: work directory gone" [ ! -e "$R/var/lib/karb-host-ops" ]
check "install-new-sites: no temporary link left" [ ! -e "$P.tmp" ] && [ ! -L "$P.tmp" ]
reset
check "install-new-sites: the same bytes again" run install-new-sites v0.20.0 leads
stage karb-v0.20.1-f.leads.shop 'karb 0.20.1'
reset
check "install-new-sites: two features" run install-new-sites v0.20.1 leads.shop
check "install-new-sites: new-sites moved" [ "$(readlink "$P")" = "$L/versions/karb-v0.20.1-f.leads.shop" ]
check "install-new-sites: says what it was" grep -q 'was karb-v0.20.0-f.leads' "$T/out"
# Refusals.
for a in 'v0.20 leads' '0.20.0 leads' 'v0.20.0-rc1 leads' 'v01.0.0 leads' 'v0.20.0 Leads' 'v0.20.0 leads,shop' 'v0.20.0 .leads' 'v0.20.0 leads.' 'v0.20.0 ../x' 'v0.20.0 f.leads' 'v0.20.0 1leads'; do
	# shellcheck disable=SC2086 # two words on purpose
	check "refused: install-new-sites $a" refused 2 'refused' install-new-sites $a
done
check "refused: install-new-sites with one argument" refused 2 'install-new-sites <vX.Y.Z>' install-new-sites v0.20.0
stage karb-v0.20.0-f.leads 'karb 0.20.0'
printf 'x' >>"$S/karb-v0.20.0-f.leads"
check "refused: a binary that does not match SHA256SUMS" refused 5 'does not match' install-new-sites v0.20.0 leads
stage karb-v0.20.2-f.leads 'karb 0.20.2'
check "refused: a name not in SHA256SUMS" refused 5 'is missing' install-new-sites v0.20.3 leads
: >"$S/SHA256SUMS"
check "refused: an empty SHA256SUMS" refused 5 'does not list' install-new-sites v0.20.2 leads
stage karb-v0.20.2-f.leads 'karb 0.20.9'
check "refused: a binary reporting another version" refused 5 "reports 'karb 0.20.9'" install-new-sites v0.20.2 leads
stage karb-v0.20.2-f.leads 'karb 0.20.2'
mv "$S/karb-v0.20.2-f.leads" "$T/real"
ln -s "$T/real" "$S/karb-v0.20.2-f.leads"
check "refused: a symlinked binary" refused 5 'is a symlink' install-new-sites v0.20.2 leads
stage karb-v0.20.2-f.leads 'karb 0.20.2'
chmod g+w "$S/karb-v0.20.2-f.leads"
check "refused: a group-writable binary" refused 5 'group- or other-writable' install-new-sites v0.20.2 leads
stage karb-v0.20.2-f.leads 'karb 0.20.2'
build nobody
check "refused: a stage not owned by the operator" refused 5 'not a directory owned by nobody' install-new-sites v0.20.2 leads
build
stage karb-v0.20.0-f.leads 'karb 0.20.0'
printf '#!/bin/sh\necho "karb 0.20.0"\n# other bytes\n' >"$S/karb-v0.20.0-f.leads"
printf '%s  %s\n' "$(sha "$S/karb-v0.20.0-f.leads")" karb-v0.20.0-f.leads >"$S/SHA256SUMS"
check "refused: other bytes under an installed name" refused 5 'versions are immutable' install-new-sites v0.20.0 leads
check "refused: ... new-sites unchanged" [ "$(readlink "$P")" = "$L/versions/karb-v0.20.1-f.leads.shop" ]
stage karb-v0.20.2-f.leads 'karb 0.20.2'
chmod 0755 "$R/tmp"
check "refused: a /tmp that is not sticky" refused 3 'sticky' install-new-sites v0.20.2 leads
chmod 1777 "$R/tmp"
touch "$T/lock-held"
check "refused: another run holds the lock" refused 4 'another karb-host-ops' install-new-sites v0.20.2 leads
rm -f "$T/lock-held"

# --- install-packs -----------------------------------------------------------------
H=$R/home/ubuntu
mkpacks() { # mkpacks <dir> <pack>...: a staging tree as the operator leaves it
	local d=$H/$1 p
	shift
	rm -rf "$d"
	mkdir -p "$d/packs"
	for p in "$@"; do
		mkdir -p "$d/packs/$p/pages"
		echo "{\"name\": \"$p\"}" >"$d/packs/$p/pack.json"
		echo "<p>$p</p>" >"$d/packs/$p/pages/home.html"
	done
	chmod -R go-w "$d"
}
PK=$R/usr/local/share/karb/packs
mkdir -p "$PK/old-pack"
echo '{}' >"$PK/old-pack/pack.json"
chmod -R 0755 "$PK"
mkpacks stage1 dental mobile-shop
reset
check "install-packs" run install-packs /home/ubuntu/stage1
for p in dental mobile-shop; do
	check "install-packs: $p is a symlink into the store" [ -L "$PK/$p" ]
	check "install-packs: $p's pack.json is there" cmp -s "$PK/$p/pack.json" "$H/stage1/packs/$p/pack.json"
	check "install-packs: $p is root's and go=rX" [ -z "$(find "$PK/$p/" \( ! -user "$me" -o -perm -020 -o -perm -002 -o ! -perm -004 \) -print)" ]
done
check "install-packs: files are 0644, directories 0755" [ -n "$(find "$PK/dental/pages/home.html" -perm 0644)" ] && [ -n "$(find "$PK/dental/pages" -maxdepth 0 -perm 0755)" ]
check "install-packs: a pack it was not given stays" [ -f "$PK/old-pack/pack.json" ] && [ ! -L "$PK/old-pack" ]
check "install-packs: no karb-ctl" quiet
check "install-packs: logged" grep -q 'op=install-packs pack=dental' "$T/syslog"
first=$(readlink "$PK/dental")
sleep 1
echo '{"name": "dental", "v": 2}' >"$H/stage1/packs/dental/pack.json"
reset
check "install-packs: again, a new version" run install-packs /home/ubuntu/stage1
check "install-packs: the link moved" [ "$(readlink "$PK/dental")" != "$first" ]
check "install-packs: the new content is live" grep -q '"v": 2' "$PK/dental/pack.json"
check "install-packs: the previous version is kept" [ -d "$first" ]
sleep 1
reset
check "install-packs: a third time" run install-packs /home/ubuntu/stage1
check "install-packs: only two versions of a pack are kept" [ "$(find "$PK/.versions" -mindepth 1 -maxdepth 1 -name 'dental.*' | wc -l | tr -d ' ')" = 2 ]
check "install-packs: the oldest is gone" [ ! -e "$first" ]
# A pack installed before the wrapper (a plain directory) is moved aside once.
mkdir -p "$PK/legacy-pack"
echo '{"old": true}' >"$PK/legacy-pack/pack.json"
chmod -R 0755 "$PK/legacy-pack"
mkpacks stage2 legacy-pack
reset
check "install-packs: over a plain directory" run install-packs /home/ubuntu/stage2
check "install-packs: ... now a symlink" [ -L "$PK/legacy-pack" ]
check "install-packs: ... the old one kept in the store" [ -n "$(find "$PK/.versions" -maxdepth 1 -name 'legacy-pack.*-before')" ]
# Refusals: paths.
for a in /etc/karb /home/other/x /home/ubuntu /home/ubuntu/ /home/ubuntu/../etc /home/ubuntu/./x /home/ubuntu/.ssh home/ubuntu/stage1 /home/ubuntu/a/b/c/d/e /tmp/x '/home/ubuntu/stage1;id'; do
	check "refused: install-packs '$a'" refused 2 'refused' install-packs "$a"
done
check "refused: install-packs with two arguments" refused 2 'install-packs <directory' install-packs /home/ubuntu/stage1 x
check "refused: a missing directory" refused 5 'is missing' install-packs /home/ubuntu/nope
mkpacks stage3 dental
mv "$H/stage3" "$T/stage3-real"
ln -s "$T/stage3-real" "$H/stage3"
check "refused: a symlinked staging directory" refused 5 'is a symlink' install-packs /home/ubuntu/stage3
rm "$H/stage3"
mkpacks stage3 dental
chmod g+w "$H/stage3/packs"
check "refused: a group-writable packs directory" refused 5 'group- or other-writable' install-packs /home/ubuntu/stage3
mkpacks stage3 dental
ln -s /etc/passwd "$H/stage3/packs/dental/pages/leak.html"
check "refused: a symlink inside a pack" refused 5 'symlink or a special file' install-packs /home/ubuntu/stage3
mkpacks stage3 dental
ln -s "$H/stage1/packs/dental" "$H/stage3/packs/linked"
check "refused: a pack that is a symlink" refused 5 'symlink or a special file' install-packs /home/ubuntu/stage3
mkpacks stage3 dental
mkfifo "$H/stage3/packs/dental/pipe"
check "refused: a fifo inside a pack" refused 5 'symlink or a special file' install-packs /home/ubuntu/stage3
mkpacks stage3 dental Bad_Name
check "refused: a bad pack name" refused 5 'is not a pack name' install-packs /home/ubuntu/stage3
mkpacks stage3 dental .hidden
check "refused: a hidden entry" refused 5 'is not a pack name' install-packs /home/ubuntu/stage3
mkpacks stage3 dental
echo x >"$H/stage3/packs/stray-file"
check "refused: a file beside the packs" refused 5 'is not a directory' install-packs /home/ubuntu/stage3
mkpacks stage3 dental
rm "$H/stage3/packs/dental/pack.json"
check "refused: a pack without pack.json" refused 5 'has no pack.json' install-packs /home/ubuntu/stage3
mkpacks stage3
check "refused: no pack at all" refused 5 'holds no pack' install-packs /home/ubuntu/stage3
mkpacks stage3 dental
dd if=/dev/zero of="$H/stage3/packs/dental/big.bin" bs=1024 count=16385 2>/dev/null
check "refused: a file over 16 MiB" refused 5 'larger than' install-packs /home/ubuntu/stage3
mkpacks stage3 dental
build nobody
check "refused: a tree not owned by the operator" refused 5 'owned by nobody' install-packs /home/ubuntu/stage3
build
check "install-packs: a refusal changed nothing live" grep -q '"v": 2' "$PK/dental/pack.json"

# --- upgrade-site ---------------------------------------------------------------------
reset
check "upgrade-site demo1 v0.19.0 leads" run upgrade-site demo1 v0.19.0 leads
check "upgrade-site: karb-ctl upgrade with the installed version" called "^karb-ctl upgrade demo1 $L/versions/karb-v0.19.0-f.leads v0.19.0-f.leads\$"
check "upgrade-site: then smoke" called '^karb-ctl smoke demo1 v0.19.0$'
check "upgrade-site: no rollback" not called '^karb-ctl rollback'
check "upgrade-site: karb-ctl gets a clean PATH" grep -qx 'PATH=/usr/sbin:/usr/bin' "$T/env.karb-ctl"
check "upgrade-site: logged" grep -q 'op=upgrade-site site=demo1 from=v0.18.4-f.leads to=v0.19.0-f.leads' "$T/syslog"
check "refused: a hand-made site" refused 5 'not made by the job runner' upgrade-site clinic v0.19.0 leads
check "refused: a site not in the inventory" refused 5 'not listed once' upgrade-site ghost v0.19.0 leads
printf 'ghost\n' >>"$R/var/lib/karb-agent/provisioned"
check "refused: provisioned but not in the inventory" refused 5 'not listed once' upgrade-site ghost v0.19.0 leads
printf 'demo1\ndemo2\n' >"$R/var/lib/karb-agent/provisioned"
check "refused: a version not installed" refused 5 'is not installed' upgrade-site demo2 v0.21.0 leads
check "refused: a feature change" refused 5 'feature change needs the founder' upgrade-site demo2 v0.19.0 leads.shop
check "refused: an older version" refused 5 'older than the running' upgrade-site demo1 v0.18.4 leads || true
mkver v0.18.3-f.leads
check "refused: going back" refused 5 'older than the running' upgrade-site demo1 v0.18.3 leads
for a in 'Demo1 v0.19.0 leads' '-demo1 v0.19.0 leads' '../demo1 v0.19.0 leads' 'demo1 0.19.0 leads' 'demo1 v0.19.0 Leads' 'demo1 v0.19.0'; do
	# shellcheck disable=SC2086 # words on purpose
	check "refused: upgrade-site $a" refused 2 'refused' upgrade-site $a
done
chmod g+w "$R/var/lib/karb-agent/provisioned"
check "refused: a writable provisioned list" refused 3 'group- or other-writable' upgrade-site demo2 v0.19.0 leads
chmod 0644 "$R/var/lib/karb-agent/provisioned"
ln -sfn "$T/evil/bin" "$L/sites/demo2"
check "refused: a site link outside versions" refused 3 'points outside' upgrade-site demo2 v0.19.0 leads
ln -sfn "$L/versions/karb-v0.18.4-f.leads" "$L/sites/demo2"
echo 1000000 >"$T/df-avail"
check "refused: too little disk for the pre-upgrade backup" refused 4 'MiB free' upgrade-site demo2 v0.19.0 leads
mkdir -p "$R/var/lib/private/karb/demo2/themes"
head -c 1048576 /dev/urandom >"$R/var/lib/private/karb/demo2/themes/f"
echo 2097152 >"$T/df-avail"
check "refused: too little disk once the files count" refused 4 'need 20[45][0-9] MiB' upgrade-site demo2 v0.19.0 leads
rm -rf "$R/var/lib/private/karb/demo2/themes"
echo 20000000 >"$T/df-avail"
reset
echo 1 >"$T/rc.upgrade"
rc=0
"$ops" upgrade-site demo2 v0.19.0 leads >"$T/out" 2>&1 || rc=$?
check "failure: karb-ctl upgrade's code is kept" [ "$rc" = 1 ]
check "failure: ... no smoke" not called '^karb-ctl smoke'
reset
echo 1 >"$T/rc.smoke"
rc=0
"$ops" upgrade-site demo2 v0.19.0 leads >"$T/out" 2>&1 || rc=$?
check "failure: a failed smoke exits non-zero" [ "$rc" = 1 ]
check "failure: ... and rolls the site back" called '^karb-ctl rollback demo2$'
reset
touch "$T/upgrade-noop"
echo 1 >"$T/rc.smoke"
"$ops" upgrade-site demo1 v0.19.0 leads >"$T/out" 2>&1 || true
check "failure: no rollback when the version did not change" not called '^karb-ctl rollback'

if ((fails)); then
	echo "$fails karb-host-ops test(s) failed" >&2
	exit 1
fi
echo "karb-host-ops ok: $passes checks"
