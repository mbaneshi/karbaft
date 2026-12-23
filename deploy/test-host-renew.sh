#!/usr/bin/env bash
# Tests for karb-host-renew, on a made-up root with stubbed systemctl/runuser.
set -u
here=$(cd "$(dirname "$0")" && pwd)
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
passes=0 fails=0
check() { # check <what> <command...>
	local what=$1
	shift
	if "$@"; then
		passes=$((passes + 1))
		echo "ok   $what"
	else
		fails=$((fails + 1))
		echo "FAIL $what"
		cat "$T/out"
	fi
}
not() { ! "$@"; }
R=$T/root
mkdir -p "$R/usr/local/bin" "$R/usr/local/sbin" "$R/usr/local/lib/karb/releases" \
	"$R/usr/local/share/karb/packs/salon" "$T/new"
ln -s ../versions/karb-v1 "$R/usr/local/lib/karb/releases/new-sites"
echo '[]' >"$R/usr/local/share/karb/packs/salon/demo.json"
old() {
	echo old-agent >"$R/usr/local/bin/karb-agent"
	echo old-runner >"$R/usr/local/sbin/karb-job-runner"
	echo old-ctl >"$R/usr/local/sbin/karb-ctl"
}
old
echo new-agent >"$T/new/karb-agent"
echo new-runner >"$T/new/karb-job-runner"
echo old-ctl >"$T/new/karb-ctl"
# The outbound unit is the one that runs.
cat >"$T/systemctl" <<STUB
#!/bin/sh
echo "\$*" >>"$T/log"
case "\$*" in
'is-active --quiet karb-agent.service') exit 3 ;;
restart*) [ ! -e "$T/fail-restart" ] || { rm "$T/fail-restart"; exit 1; } ;;
esac
exit 0
STUB
cat >"$T/runuser" <<STUB
#!/bin/sh
[ ! -e "$T/fail-self-test" ]
STUB
chmod 0755 "$T/systemctl" "$T/runuser"
run() { KARB_RENEW_ROOT=$R KARB_SYSTEMCTL=$T/systemctl KARB_RUNUSER=$T/runuser bash "$here/karb-host-renew" "$@" >"$T/out" 2>&1; }
is() { [ "$(cat "$1")" = "$2" ]; }
says() { grep -q -- "$1" "$T/out"; }
olds() { is "$R/usr/local/bin/karb-agent" old-agent && is "$R/usr/local/sbin/karb-job-runner" old-runner && is "$R/usr/local/sbin/karb-ctl" old-ctl; }

check "--check runs" run --check "$T/new"
check "it names the unit" says 'agent unit: karb-agent-outbound.service'
check "it says what would change" says 'karb-job-runner: .* -> '
check "and what would not" says 'karb-ctl: .*, unchanged'
check "it names the release for new sites" says 'release for new sites: karb-v1'
check "and counts the packs with sample data" says 'packs with sample data: 1'
check "--check changes nothing" olds

check "renew" run "$T/new"
check "the new agent is in place" is "$R/usr/local/bin/karb-agent" new-agent
check "the unit that runs was restarted" grep -qx 'restart karb-agent-outbound.service' "$T/log"
stamp=$(sed -n 's/^  karb-host-renew --back //p' "$T/out")
check "it says how to go back" test -n "$stamp"
check "the old file is kept beside the new one" is "$R/usr/local/bin/karb-agent.before-$stamp" old-agent
check "--back" run --back "$stamp"
check "all three are back" olds

rm "$R"/usr/local/*bin/*.before-*
touch "$T/fail-self-test"
check "a failing self-test fails the renewal" not run "$T/new"
check "and the old files are back" olds
rm "$T/fail-self-test" "$R"/usr/local/*bin/*.before-*
touch "$T/fail-restart"
check "a failing restart fails the renewal" not run "$T/new"
check "and the old files are back again" olds

rm "$T/new/karb-ctl"
check "a missing file is refused" not run "$T/new"
check "before anything is touched" olds
check "a made-up stamp is refused" not run --back ../etc

# A backup unit that calls backup-files: an older karb-ctl under it would fail
# every backup, so neither way puts one there.
new_ctl='status | backup | backup-files | restore) ;;'
mkdir -p "$R/etc/systemd/system"
echo 'ExecStart=/usr/local/sbin/karb-ctl backup-files /a /b' >"$R/etc/systemd/system/karb-backup@.service"
rm "$R"/usr/local/*bin/*.before-*
old
echo old-ctl >"$T/new/karb-ctl"
check "an older karb-ctl is refused under the files unit" not run "$T/new"
check "and says why" says 'has no backup-files command'
check "with nothing changed" olds
check "--check refuses it too" not run --check "$T/new"
echo "$new_ctl" >"$T/new/karb-ctl"
check "a karb-ctl with the command is taken" run "$T/new"
stamp=$(sed -n 's/^  karb-host-renew --back //p' "$T/out")
check "going back to one without it is refused" not run --back "$stamp"
check "and the newer one stays" is "$R/usr/local/sbin/karb-ctl" "$new_ctl"
check "as do the others" is "$R/usr/local/bin/karb-agent" new-agent
# Ended in the middle: a file that cannot take its place, or a signal.
rm -f "$R/etc/systemd/system/karb-backup@.service" "$R"/usr/local/*bin/*.before-*
old
echo new-ctl >"$T/new/karb-ctl"
cat >"$T/mv" <<STUB
#!/bin/sh
case "\$*" in
*karb-job-runner.next*)
	if [ -e "$T/fail-mv" ]; then rm "$T/fail-mv"; exit 1; fi
	if [ -e "$T/kill-mv" ]; then rm "$T/kill-mv"; kill -TERM \$PPID; exit 0; fi
	;;
esac
exec $(command -v mv) "\$@"
STUB
chmod 0755 "$T/mv"
for how in fail kill; do
	touch "$T/$how-mv"
	check "a $how between two files fails the renewal" not env PATH="$T:$PATH" \
		KARB_RENEW_ROOT="$R" KARB_SYSTEMCTL="$T/systemctl" KARB_RUNUSER="$T/runuser" \
		bash "$here/karb-host-renew" "$T/new"
	check "and leaves the old set ($how)" olds
	rm -f "$R"/usr/local/*bin/*.before-*
done

chmod 0700 "$R/usr/local/sbin/karb-ctl"
check "renew once" run "$T/new"
stamp=$(sed -n 's/^  karb-host-renew --back //p' "$T/out")
check "renew again with the same files" run "$T/new"
check "says there is nothing to do" says 'nothing to renew'
echo newer-ctl >"$T/new/karb-ctl"
check "renew with another file" run "$T/new"
check "--back to before the first" run --back "$stamp"
check "gives the first files" olds
check "with their own mode" test "$(stat -c %a "$R/usr/local/sbin/karb-ctl")" = 700

echo "$passes passed, $fails failed"
[ "$fails" = 0 ]
