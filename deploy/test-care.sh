#!/usr/bin/env bash
# karb-care, the `care` object of `karb-ctl status --json` and care-install, in
# a temporary root with stub systemctl, journalctl and openssl. Touches no real
# unit, port or host. Run: bash deploy/test-care.sh
# shellcheck disable=SC2016
set -uo pipefail
root=$(CDPATH='' cd -- "$(dirname "$0")/.." && pwd)
care=$root/deploy/karb-care
ctl=$root/deploy/karb-ctl
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
export KARB_ETC=$T/etc KARB_STATE=$T/state KARB_LIB=$T/lib
export SYSTEMCTL=$T/bin/systemctl JOURNALCTL=$T/bin/journalctl OPENSSL=$T/bin/openssl
export CURL=$T/bin/curl REQUIRE_ROOT=0 BACKUP_WAIT=0 STUB=$T
mkdir -p "$T/bin" "$KARB_ETC" "$KARB_STATE/karb-backups/alpha"
printf 'alpha alpha.example 18081\nbeta beta.example 18082\n' >"$KARB_ETC/instances"

cat >"$T/bin/systemctl" <<'STUB'
#!/usr/bin/env bash
echo "$*" >>"$STUB/calls"
case $1 in
list-units) if [[ -f $STUB/backup-running ]]; then rm -f "$STUB/backup-running"; echo "karb-backup@beta.service"; fi ;;
is-active) if [[ $* == *karb-backup@beta.timer ]]; then exit 3; fi; [[ $* == *--quiet* ]] || echo active ;;
is-enabled) ;;
esac
exit 0
STUB
cat >"$T/bin/journalctl" <<'STUB'
#!/usr/bin/env bash
[[ $* == *karb@alpha* ]] || exit 1
printf '2026-12-23T00:00:00Z \x1b[31mERROR\x1b[0m karb: private words\n'
printf '2026-12-23T00:00:01Z  INFO karb: an ERROR in a message\n'
printf '2026-12-23T00:00:02Z ERROR karb: more private words\n'
STUB
cat >"$T/bin/openssl" <<'STUB'
#!/usr/bin/env bash
if [[ $1 == s_client ]]; then echo "certificate for ${*: -1}"; else
	read -r line
	[[ $line == *alpha.example ]] || exit 1
	echo "notAfter=Mar  1 12:00:00 2027 GMT"
	if [[ -f $STUB/other-name ]]; then
		echo "Hostname alpha.example does NOT match certificate"
	else
		echo "Hostname alpha.example does match certificate"
	fi
fi
STUB
printf '#!/usr/bin/env bash\nprintf 200\n' >"$T/bin/curl"
chmod +x "$T"/bin/*

fails=0
check() {
	local what=$1
	shift
	if "$@" >"$T/out" 2>&1; then echo "ok   $what"; else
		echo "FAIL $what"
		cat "$T/out"
		fails=$((fails + 1))
	fi
}
care_of() { bash "$ctl" status --json alpha | jq -e ".[0].care | $1" >/dev/null; }

check "status before any job: everything unknown" care_of '.backup_bytes == null and .check_ok == null and .errors_24h == null and .cert_not_after == null and .restored_at == null'

check "a site with its backup timer" care_of '.backup_timer == true'
check "a site without it" eval 'bash "$ctl" status --json beta | jq -e ".[0].care.backup_timer == false" >/dev/null'

db=$KARB_STATE/karb-backups/alpha
python3 -c 'import sqlite3, sys
db = sqlite3.connect(sys.argv[1]); db.execute("CREATE TABLE t (x)"); db.commit()' "$db/karb-20261201T033000Z.db"
cp "$db/karb-20261201T033000Z.db" "$db/karb-20261223T033000Z.db"
check "sizes of the newest and the oldest copy" care_of '.backup_bytes > 0 and .oldest_backup_bytes > 0 and .oldest_backup == "karb-20261201T033000Z.db" and .backup_has_files == false'
: >"$db/karb-20261223T033000Z.files.tar"
check "a backup with its files" care_of '.backup_has_files == true'

check "check runs" bash "$care" check
check "a sound copy" care_of '.check_ok == true and .checked_at != null'
printf 'not a database, not a database, not a database' >"$db/karb-20261224T033000Z.db"
check "check of a damaged copy runs" bash "$care" check
check "a damaged copy is said" care_of '.check_ok == false'
rm "$db/karb-20261224T033000Z.db"
touch "$T/backup-running"
: >"$T/calls"
check "check waits for a running backup" bash "$care" check
check "it looked again before reading" eval '[[ $(grep -c list-units "$T/calls") -ge 2 ]]'
check "and then checked" care_of '.check_ok == true'

check "errors run" bash "$care" errors
check "two lines at level ERROR" care_of '.errors_24h == 2'
check "no line of the log is kept" eval '! grep -r "private words" "$KARB_STATE/karb-care"'
echo "9 1000" >"$KARB_STATE/karb-care/alpha/errors"
check "an old count is unknown" care_of '.errors_24h == null'

check "cert runs" bash "$care" cert
check "the day the certificate ends" care_of '.cert_not_after == "2027-03-01T12:00:00Z" and .cert_for_host == true'
touch "$T/other-name"
check "cert runs against another name" bash "$care" cert
check "a certificate for another name is said, with no day" care_of '.cert_for_host == false and .cert_not_after == null'
rm "$T/other-name"
check "cert runs again" bash "$care" cert
check "and the right one is back" care_of '.cert_for_host == true'
check "a site with no journal and no certificate writes nothing" eval '[[ ! -e $KARB_STATE/karb-care/beta/errors && ! -e $KARB_STATE/karb-care/beta/cert ]]'
check "an unknown job is refused" eval '! bash "$care" nothing'

sbin=$T/sbin units=$T/units
mkdir -p "$sbin" "$units"
install_it() { SBIN_DIR=$sbin SYSTEMD_DIR=$units bash "$root/deploy/care-install" "$@"; }
# A karb-ctl of the host that accepts the verbs $1.
host_ctl() {
	rm -rf "$sbin" "$units"
	mkdir -p "$sbin" "$units"
	printf '#!/bin/sh\ncase $cmd in\n%s) ;;\nesac\n' "$1" >"$sbin/karb-ctl"
	cp "$sbin/karb-ctl" "$T/earlier"
}
nothing_changed() {
	cmp -s "$sbin/karb-ctl" "$T/earlier" && [[ $(ls "$sbin") == karb-ctl && -z $(ls "$units") && ! -s $T/calls ]]
}

host_ctl 'status | backup'
check "install" install_it
check "install again" install_it
check "the new karb-ctl and the timers are there" eval 'cmp -s "$sbin/karb-ctl" "$ctl" && [[ -x $sbin/karb-care && -f $units/karb-care-check.timer ]]'
check "undo" install_it --undo
check "the earlier karb-ctl is back and nothing is left" eval 'cmp -s "$sbin/karb-ctl" "$T/earlier" && [[ $(ls "$sbin") == karb-ctl && -z $(ls "$units") ]]'

host_ctl 'status | backup | newer-verb | another-verb'
: >"$T/calls"
check "a host with verbs ours lacks is refused" eval '! install_it 2>"$T/said"'
check "the verbs are named" grep -q 'newer-verb another-verb' "$T/said"
check "and nothing changed" nothing_changed
rm -rf "$sbin" "$units"
mkdir -p "$sbin" "$units"
echo something >"$sbin/karb-ctl"
cp "$sbin/karb-ctl" "$T/earlier"
check "a karb-ctl with no list of verbs is refused" eval '! install_it'
check "and nothing changed" nothing_changed

host_ctl 'status | backup'
check "install before a later update" install_it
echo "# a later release" >>"$sbin/karb-ctl"
cp "$sbin/karb-ctl" "$T/later"
check "undo after the update" eval 'install_it --undo >"$T/said"'
check "the later karb-ctl stays" cmp -s "$sbin/karb-ctl" "$T/later"
check "and it is said" grep -q 'left as it is' "$T/said"
check "the rest is undone" eval '[[ ! -e $sbin/karb-care && ! -e $sbin/karb-ctl.care-sha256 && -z $(ls "$units") ]]'
check "install over the later one" install_it
check "undo again" install_it --undo
check "the later one is what comes back" cmp -s "$sbin/karb-ctl" "$T/later"

rm -rf "$sbin" "$units"
mkdir -p "$sbin" "$units"
check "a host with no karb-ctl" install_it
check "gets ours" cmp -s "$sbin/karb-ctl" "$ctl"

((fails == 0)) || {
	echo "$fails failed"
	exit 1
}
