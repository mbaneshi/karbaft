#!/usr/bin/env bash
# One real run of karb-backup@.service under systemd: DynamicUser=,
# StateDirectory= (so both directories are links into private/) and the second
# ExecStart calling karb-ctl. test-ctl.sh stubs systemd; this does not. Only
# `karb backup` is a stand-in. Needs root and systemd, and says when it skips
# (REQUIRE_SYSTEMD=1 makes that a failure). Everything it creates carries a
# throwaway name and is removed. Run: sudo bash deploy/test-backup-systemd.sh
set -euo pipefail
root=$(CDPATH='' cd -- "$(dirname "$0")/.." && pwd)
ctl=${CTL:-$root/deploy/karb-ctl}

skip() {
	echo "test-backup-systemd: SKIPPED: $1"
	[[ ${REQUIRE_SYSTEMD:-0} != 1 ]] || exit 1
	exit 0
}
[[ -d /run/systemd/system ]] || skip "systemd is not running here"
((EUID == 0)) || skip "not root (sudo bash deploy/test-backup-systemd.sh)"

site=citest-$$
unit=karb-citest-backup
# Not under /run or /tmp: noexec on some hosts, private to the unit.
W=/usr/local/lib/$unit-$$
data=/var/lib/karb/$site
out=/var/lib/karb-backups/$site
made=()
for d in /var/lib/karb /var/lib/karb-backups /var/lib/private/karb /var/lib/private/karb-backups; do
	[[ -e $d ]] || made+=("$d")
done
cleanup() {
	systemctl stop "$unit@$site.service" 2>/dev/null || true
	systemctl reset-failed "$unit@$site.service" 2>/dev/null || true
	rm -f "/run/systemd/system/$unit@.service"
	systemctl daemon-reload
	rm -rf "$W" "$data" "$out" "/var/lib/private/karb/$site" "/var/lib/private/karb-backups/$site"
	for d in ${made[@]+"${made[@]}"}; do rmdir "$d" 2>/dev/null || true; done
}
trap cleanup EXIT
fail() {
	echo "FAIL $*" >&2
	journalctl -u "$unit@$site.service" --no-pager -o cat 2>/dev/null | tail -15 >&2
	exit 1
}

install -d -m 0755 "$W"
install -m 0755 "$ctl" "$W/karb-ctl"
echo 'marker = true' >"$W/config.toml"
# Root-only: the site's user cannot read it, so FILES_KEEP=2 arrives only
# through the unit's EnvironmentFile=.
printf 'FILES_KEEP=2\nFILES_RESERVE_KB=0\n' >"$W/ctl.env"
chmod 0600 "$W/config.toml" "$W/ctl.env"
# Called as: karb backup --config <file> --dir <dir> --keep-days <n>
cat >"$W/karb" <<'STUB'
#!/bin/sh
set -eu
grep -q marker "$3"
data=$(echo "$5" | sed 's#/karb-backups/#/karb/#')
# Written once: a later run finds the same files, times included.
if [ ! -d "$data/storage" ]; then
	mkdir -p "$data/storage/objects" "$data/themes/active"
	echo PICTURE >"$data/storage/objects/picture"
	echo THEME >"$data/themes/active/home.html"
fi
printf 'SQLite format 3\n' >"$5/karb-$(date -u +%Y%m%dT%H%M%SZ).db"
STUB
chmod 0755 "$W/karb"

# The repository's unit, with only its host paths pointed at the above.
sed -e "s#^LoadCredential=config:.*#LoadCredential=config:$W/config.toml#" \
	-e "s#/usr/local/lib/karb/sites/%i#$W/karb#" \
	-e "s#/usr/local/sbin/karb-ctl#$W/karb-ctl#" \
	-e "s#^EnvironmentFile=.*#EnvironmentFile=$W/ctl.env\\nEnvironment=KARB_ETC=$W#" \
	-e '/^OnFailure=/d' \
	"$root/deploy/karb-backup@.service" >"/run/systemd/system/$unit@.service"
[[ $(grep -c "^ExecStart=$W/" "/run/systemd/system/$unit@.service") == 2 ]] ||
	fail "karb-backup@.service no longer has the two ExecStart lines this test rewrites"
systemctl daemon-reload

for i in 1 2 3; do
	systemctl start "$unit@$site.service" || fail "backup run $i failed"
	sleep 1.1 # copies are named by the second
done
[[ -L $data && -L $out ]] || fail "the unit's directories are not links: DynamicUser= was not exercised"
archives=("$out"/karb-*.files.tar)
[[ ${#archives[@]} == 2 && -f ${archives[0]} ]] || fail "expected 2 files archives, found: ${archives[*]}"
last=${archives[1]}
[[ -f ${last%.files.tar}.db ]] || fail "$last has no database copy beside it"
[[ $(tar -xOf "$last" storage/objects/picture) == PICTURE ]] || fail "$last lacks storage/"
[[ $(tar -xOf "$last" themes/active/home.html) == THEME ]] || fail "$last lacks themes/"
[[ ${archives[0]} -ef $last ]] || fail "unchanged files were stored twice"
echo "test-backup-systemd ok: the real unit wrote the files archive ($(systemctl --version | head -1))"
