#!/usr/bin/env bash
# What deploy/test-cut.sh and test-ctl.sh can only stand in for, under a real
# systemd: the repository's karb@.service and karb-recover@.service, with their
# host paths pointed at a throwaway folder, and karb-ctl's way of running a
# program as the site's user. Needs root and systemd, and says when it skips
# (REQUIRE_SYSTEMD=1 makes that a failure). Run: sudo bash deploy/test-cut-systemd.sh
set -euo pipefail
root=$(CDPATH='' cd -- "$(dirname "$0")/.." && pwd)

skip() {
	echo "test-cut-systemd: SKIPPED: $1"
	[[ ${REQUIRE_SYSTEMD:-0} != 1 ]] || exit 1
	exit 0
}
[[ -d /run/systemd/system ]] || skip "systemd is not running here"
((EUID == 0)) || skip "not root (sudo bash deploy/test-cut-systemd.sh)"

site=citest-$$
app=karbcut$$
rec=karbcut$$-recover
# Not under /run or /tmp: noexec on some hosts, private to the unit.
W=/usr/local/lib/karbcut-$$
data=/var/lib/karb/$site
made=()
for d in /var/lib/karb /var/lib/private/karb; do [[ -e $d ]] || made+=("$d"); done
cleanup() {
	systemctl stop "$app@$site.service" "$rec@$site.service" 2>/dev/null || true
	systemctl reset-failed "$app@$site.service" "$rec@$site.service" 2>/dev/null || true
	rm -f "/run/systemd/system/$app@.service" "/run/systemd/system/$rec@.service"
	systemctl daemon-reload
	rm -rf "${W:?}" "${data:?}" "/var/lib/private/karb/${site:?}"
	for d in ${made[@]+"${made[@]}"}; do rmdir "$d" 2>/dev/null || true; done
}
trap cleanup EXIT
fail() {
	echo "FAIL $*" >&2
	journalctl -u "$app@$site.service" -u "$rec@$site.service" --no-pager -o cat 2>/dev/null | tail -20 >&2
	exit 1
}

install -d -m 0755 "$W" "$W/lib/sites" "$W/$site.d"
printf 'marker = "read"\n' >"$W/$site.toml"
chmod 0600 "$W/$site.toml"
echo "$site $site.invalid 18999" >"$W/instances"
# The program: serves by sleeping; `status` reads the config it was handed.
cat >"$W/program" <<'STUB'
#!/bin/sh
case $1 in
serve) exec sleep 600 ;;
status) grep -q marker "$3" && echo 'overall    healthy' ;;
esac
STUB
chmod 0755 "$W/program"
ln -s "$W/program" "$W/lib/sites/$site"
swap=$W/lib/sites/$site.swap

units() { # units <what karb-recover@ runs>
	sed -e "s#karb-recover@%i#$rec@%i#g" \
		-e "s#^AssertPathExists=!/usr/local/lib/karb/sites/%i.swap#AssertPathExists=!$W/lib/sites/%i.swap#" \
		-e "s#^LoadCredential=config:.*#LoadCredential=config:$W/%i.toml#" \
		-e "s#^LoadCredential=keys:.*#LoadCredential=keys:$W/%i.d#" \
		-e "s#/usr/local/lib/karb/sites/%i serve#$W/program serve#" \
		"$root/deploy/karb.service" >"/run/systemd/system/$app@.service"
	sed -e "s#^Before=karb@%i.service#Before=$app@%i.service#" \
		-e "s#^ExecStart=.*#ExecStart=$1#" \
		"$root/deploy/karb-recover@.service" >"/run/systemd/system/$rec@.service"
	grep -q "^AssertPathExists=!$W/lib/sites/%i.swap\$" "/run/systemd/system/$app@.service" ||
		fail "karb.service no longer has the assert this test rewrites"
	grep -q "^After=$rec@%i.service\$" "/run/systemd/system/$app@.service" ||
		fail "karb.service no longer waits for karb-recover@"
	systemctl daemon-reload
}

# 1. A swap that nothing finishes: the site does not start.
units /bin/true
touch "$swap"
systemctl start "$app@$site.service" 2>/dev/null && fail "1: the site started over a half-done swap"
[[ $(systemctl is-active "$app@$site.service" || true) != active ]] || fail "1: the site is active over a half-done swap"
echo "ok 1: a start is refused while the swap file exists"

# 2. A cut that karb-recover@ finishes: the assert is judged after it, so the
# site starts. The unit takes a second, so that an early look would see the file.
units "/bin/sh -c 'sleep 1; rm -f $swap'"
touch "$swap"
systemctl reset-failed "$app@$site.service" 2>/dev/null || true
systemctl start "$app@$site.service" || fail "2: the site stays down after karb-recover@ finished the swap"
[[ ! -e $swap ]] || fail "2: karb-recover@ did not run"
echo "ok 2: the assert is judged after karb-recover@"

# 3. The old program, asked to read the config: run by karb-ctl as the site's
# user, the config arriving as a credential.
said=$(env KARB_ETC="$W" KARB_LIB="$W/lib" bash "$root/deploy/karb-ctl" exec "$site" -- status --config "$W/$site.toml") ||
	fail "3: karb-ctl could not run the program as the site's user"
grep -q '^overall ' <<<"$said" || fail "3: the program did not answer: $said"
echo "ok 3: the program reads the config as the site's user"

# 4. What karb-ctl reads and does: is-active, and disable --now.
[[ $(systemctl is-active "$app@$site.service") == active ]] || fail "4: is-active does not say active"
systemctl disable --now "$app@$site.service" 2>/dev/null || fail "4: disable --now failed"
[[ $(systemctl is-active "$app@$site.service" || true) == inactive ]] || fail "4: still not inactive"
echo "ok 4: is-active and disable --now"
