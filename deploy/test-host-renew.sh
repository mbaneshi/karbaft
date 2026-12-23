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
UNITS=$R/etc/systemd/system
mkdir -p "$R/usr/local/bin" "$R/usr/local/sbin" "$R/usr/local/lib/karb/releases" \
	"$R/var/lib/karb-agent" "$T/new" "$T/old" "$T/bin" "$UNITS"
ln -s ../versions/karb-v1 "$R/usr/local/lib/karb/releases/new-sites"

# Stand-ins that pass for the real things: an ELF header, and named scripts.
agent() { printf '\177ELF\002\001\001\000\000\000\000\000\000\000\000\000\002\000\076\000%s' "$1"; }
script() { printf '#!/usr/bin/env bash\n# %s: %s\n' "$1" "$2"; }
ctl_with_files() { script karb-ctl new && printf 'case x in\nstatus | backup | backup-files | restore) ;;\nesac\n'; }
agent old >"$T/old/karb-agent"
script karb-job-runner old >"$T/old/karb-job-runner"
script karb-ctl old >"$T/old/karb-ctl"
fresh_new() {
	rm -f "$T"/new/*
	agent new >"$T/new/karb-agent"
	script karb-job-runner new >"$T/new/karb-job-runner"
	cp "$T/old/karb-ctl" "$T/new/karb-ctl"
}
fresh_old() {
	rm -f "$R"/usr/local/bin/* "$R"/usr/local/sbin/*
	cp "$T/old/karb-agent" "$R/usr/local/bin/"
	cp "$T/old/karb-job-runner" "$T/old/karb-ctl" "$R/usr/local/sbin/"
	chmod 0755 "$R"/usr/local/*bin/*
	rm -f "$T/log" "$T"/fail-* "$T"/kill-* "$T/loop"
}
fresh_new
fresh_old

# The outbound unit is the one that runs. $T/loop: it keeps crashing.
cat >"$T/systemctl" <<STUB
#!/bin/sh
echo "\$*" >>"$T/log"
case "\$*" in
'is-active --quiet karb-agent.service') exit 3 ;;
show*) if [ -e "$T/loop" ]; then grep -c '^show' "$T/log"; else echo 0; fi ;;
restart*) [ ! -e "$T/fail-restart" ] || { rm "$T/fail-restart"; exit 1; } ;;
esac
exit 0
STUB
# runuser -u karb-agent -- <agent> ...
cat >"$T/runuser" <<STUB
#!/bin/sh
case "\$4 \$*" in
*.next\ *self-test*) [ ! -e "$T/fail-staged" ] ;;
*self-test*) [ ! -e "$T/fail-self-test" ] ;;
esac
STUB
# Ends a run between two files: \$T/fail-mv, \$T/kill-mv.
cat >"$T/bin/mv" <<STUB
#!/bin/sh
case "\$*" in
*karb-job-runner.next*)
	if [ -e "$T/fail-mv" ]; then rm "$T/fail-mv"; exit 1; fi
	if [ -e "$T/kill-mv" ]; then rm "$T/kill-mv"; kill -TERM \$PPID; exit 0; fi
	;;
esac
exec $(command -v mv) "\$@"
STUB
# A full disk: \$T/fail-cp.
cat >"$T/bin/cp" <<STUB
#!/bin/sh
[ ! -e "$T/fail-cp" ] || exit 1
exec $(command -v cp) "\$@"
STUB
chmod 0755 "$T/systemctl" "$T/runuser" "$T/bin/mv" "$T/bin/cp"
run() { PATH=$T/bin:$PATH KARB_RENEW_ROOT=$R KARB_SYSTEMCTL=$T/systemctl KARB_RUNUSER=$T/runuser KARB_SETTLE=0 bash "$here/karb-host-renew" "$@" >"$T/out" 2>&1; }
says() { grep -q -- "$1" "$T/out"; }
olds() {
	cmp -s "$R/usr/local/bin/karb-agent" "$T/old/karb-agent" &&
		cmp -s "$R/usr/local/sbin/karb-job-runner" "$T/old/karb-job-runner" &&
		cmp -s "$R/usr/local/sbin/karb-ctl" "$T/old/karb-ctl" &&
		[ -z "$(find "$R/usr/local" -name '*.next')" ]
}
stamp() { sed -n 's/^  karb-host-renew --back //p' "$T/out"; }
kept() { [ -n "$(find "$R/usr/local" -name '*.before-*')" ]; }

check "--check runs, with no packs folder" run --check "$T/new"
check "it counts no packs" says 'packs with sample data: 0'
mkdir -p "$R/usr/local/share/karb/packs/salon"
echo '[]' >"$R/usr/local/share/karb/packs/salon/demo.json"
check "--check runs" run --check "$T/new"
check "it names the unit" says 'agent unit: karb-agent-outbound.service'
check "it says what would change" says 'karb-job-runner: .* -> '
check "and what would not" says 'karb-ctl: .*, unchanged'
check "it names the release for new sites" says 'release for new sites: karb-v1'
check "and counts the packs with sample data" says 'packs with sample data: 1'
check "--check changes nothing" olds

chmod 0700 "$R/usr/local/sbin/karb-ctl"
check "renew" run "$T/new"
check "the new agent is in place" cmp -s "$R/usr/local/bin/karb-agent" "$T/new/karb-agent"
check "the unit was reset before it was restarted" grep -qx 'reset-failed karb-agent-outbound.service' "$T/log"
stamp=$(stamp)
check "it says how to go back" test -n "$stamp"
check "renew again with the same files" run "$T/new"
check "says there is nothing to do" says 'nothing to renew'
script karb-ctl newer >"$T/new/karb-ctl"
check "renew with another file" run "$T/new"
touch "$T/fail-cp"
check "--back to before the first, on a full disk" run --back "$stamp"
check "all three are back" olds
check "with their own mode" test "$(stat -c %a "$R/usr/local/sbin/karb-ctl")" = 700

# Files that are not what they should be.
refused() { # refused <what> <why>
	check "$1 is refused" not run "$T/new"
	check "and says why" says "$2"
	check "with nothing changed" olds
	check "--check refuses it too" not run --check "$T/new"
	fresh_new
}
fresh_old
fresh_new
: >"$T/new/karb-job-runner"
refused "an empty runner" 'is not the karb-job-runner script'
echo '<!DOCTYPE html><title>404</title>' >"$T/new/karb-ctl"
refused "a web page as karb-ctl" 'is not the karb-ctl script'
{ script karb-ctl cut && echo 'if true; then'; } >"$T/new/karb-ctl"
refused "a cut-off script" 'is not a whole script'
echo not-a-program >"$T/new/karb-agent"
refused "an agent that is no program" 'is not a program'
printf '\177ELF\002\001\001\000\000\000\000\000\000\000\000\000\002\000\267\000' >"$T/new/karb-agent"
refused "an agent for another machine" 'for another machine'
(cd "$T/new" && sha256sum karb-agent karb-job-runner karb-ctl >SHA256SUMS)
script karb-ctl changed >"$T/new/karb-ctl"
refused "a file that SHA256SUMS does not agree with" 'is not the file SHA256SUMS names'
echo "0000  other" >"$T/new/SHA256SUMS"
refused "a SHA256SUMS that names none of them" 'names none of the three'
(cd "$T/new" && sha256sum karb-agent karb-job-runner karb-ctl >SHA256SUMS)
check "files that agree with SHA256SUMS pass" run --check "$T/new"
fresh_new
rm "$T/new/karb-ctl"
refused "a missing file" 'no file'

# The agent.
fresh_old
touch "$T/fail-staged"
check "a failing self-test of the staged agent stops the renewal" not run "$T/new"
check "before anything is replaced" says 'Nothing was changed'
check "nothing was kept" not kept
check "old set" olds
for how in self-test restart; do
	fresh_old
	touch "$T/fail-$how"
	check "a failing $how after the swap fails the renewal" not run "$T/new"
	check "and the old files are back" olds
done
fresh_old
touch "$T/loop"
check "a crash-looping agent is not called renewed" not run "$T/new"
check "and says so" says 'did not stay running'
check "old set" olds

# Ended between two files, both ways.
for how in fail kill; do
	fresh_old
	touch "$T/$how-mv"
	check "a $how between two files fails the renewal" not run "$T/new"
	check "and leaves the old set" olds
done
fresh_old
check "renew" run "$T/new"
stamp=$(stamp)
touch "$T/kill-mv"
check "a signal during --back" not run --back "$stamp"
check "still ends with the whole old set" olds
check "and says so" says 'are back all the same'

# A kept file that was changed, or has no record.
fresh_old
check "renew" run "$T/new"
stamp=$(stamp)
echo cut >"$R/usr/local/sbin/karb-ctl.before-$stamp.tmp"
mv -f "$R/usr/local/sbin/karb-ctl.before-$stamp.tmp" "$R/usr/local/sbin/karb-ctl.before-$stamp"
check "a cut-off kept file is refused" not run --back "$stamp"
check "and says so" says 'no longer what was kept'
check "with the new set untouched" cmp -s "$R/usr/local/sbin/karb-job-runner" "$T/new/karb-job-runner"
rm "$R/usr/local/sbin/karb-host-renew.before-$stamp.sha256"
check "a stamp with no record is refused" not run --back "$stamp"
check "a made-up stamp is refused" not run --back ../etc

# Locks.
mkdir -p "$R/usr/local/lib/karb"
for f in "$R/var/lib/karb-agent/runner.lock" "$R/usr/local/lib/karb/.lock"; do
	fresh_old
	exec 7>>"$f"
	flock -n 7
	check "refused while ${f##*/} is held" not run "$T/new"
	check "and says to run again" says 'run this again when it is done'
	check "with nothing changed" olds
	exec 7>&-
done

# A backup unit that calls backup-files: an older karb-ctl under it would fail
# every backup, so neither way puts one there.
for where in "$UNITS" "$R/usr/local/lib/karb/units"; do
	fresh_old
	fresh_new
	mkdir -p "$where"
	echo 'ExecStart=/usr/local/sbin/karb-ctl backup-files /a /b' >"$where/karb-backup@.service"
	check "an older karb-ctl is refused under ${where#"$R"}" not run "$T/new"
	check "and says why" says 'has no backup-files command'
	check "with nothing changed" olds
	ctl_with_files >"$T/new/karb-ctl"
	check "a karb-ctl with the command is taken" run "$T/new"
	check "going back to one without it is refused" not run --back "$(stamp)"
	rm "$where/karb-backup@.service"
done
# An older unit with a newer karb-ctl works, and is said.
fresh_old
echo 'ExecStart=/usr/local/sbin/karb backup' >"$UNITS/karb-backup@.service"
check "--check says an older unit saves the database only" run --check "$T/new"
check "and names the cure" says 'rollout-backup'
check "so does the renewal" run "$T/new"
check "at its end" says 'saves the database only'

echo "$passes passed, $fails failed"
[ "$fails" = 0 ]
