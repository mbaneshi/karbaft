#!/usr/bin/env bash
# karb-watch in a temporary root: stand-in systemctl, curl, df and alert door,
# and a real SQLite file as the site's message queue. Touches no real unit,
# port or group. Run: bash deploy/test-watch.sh
# shellcheck disable=SC2016
set -uo pipefail
root=$(CDPATH='' cd -- "$(dirname "$0")/.." && pwd)
watch=$root/deploy/karb-watch
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
export KARB_ETC=$T/etc KARB_STATE=$T/state KARB_LIB=$T/lib STUB=$T
export SYSTEMCTL=$T/bin/systemctl CURL=$T/bin/curl DF=$T/bin/df ALERT=$T/bin/door REQUIRE_ROOT=0

# A unit's state is a file: $STUB/u/<unit>.<property>.
cat >"$T.systemctl" <<'STUB'
#!/usr/bin/env bash
get() { if [[ -f $STUB/u/$1 ]]; then cat "$STUB/u/$1"; else echo "$2"; fi; }
case $1 in
is-enabled) unit=${*: -1}; d=enabled; [[ $unit != karb-home-* ]] || d=disabled; [[ $(get "$unit.enabled" $d) == enabled ]] ;;
is-active) unit=${*: -1}; d=active; [[ $unit != karb-backup@* && $unit != karb-home-* ]] || d=inactive; s=$(get "$unit.active" $d); echo "$s"; [[ $s == active ]] ;;
show) get "${*: -1}.restarts" 0 ;;
esac
STUB
cat >"$T.curl" <<'STUB'
#!/usr/bin/env bash
url=${*: -1}; port=${url#*127.0.0.1:}; port=${port%%/*}
[[ $url == */healthz ]] || exit 1
if [[ -f $STUB/health-$port ]]; then cat "$STUB/health-$port"; else printf 200; fi
STUB
cat >"$T.df" <<'STUB'
#!/usr/bin/env bash
echo 'Filesystem 1024-blocks Used Available Capacity Mounted'
echo "/dev/x 100 1 1 $(cat "$STUB/disk" 2>/dev/null || echo 40)% /"
STUB
cat >"$T.door" <<'STUB'
#!/usr/bin/env bash
rc=$(cat "$STUB/door-rc" 2>/dev/null || echo 0)
if [[ $1 == --check ]]; then echo check >>"$STUB/checks"; [[ ! -f $STUB/check-rc ]] || rc=$(cat "$STUB/check-rc"); exit "$rc"; fi
[[ ! -f $STUB/hang ]] || sleep 30
# A line that arrives and is not confirmed.
[[ ! -f $STUB/unconfirmed ]] || { echo "$2" >>"$STUB/sent"; exit 1; }
[[ $rc == 1 ]] || echo "$2" >>"$STUB/sent"
exit "$rc"
STUB

fails=0
NOW=1800000000
fresh() {
	rm -rf "${T:?}"/*
	mkdir -p "$T/bin" "$T/u" "$KARB_ETC" "$KARB_STATE/karb/alpha" "$KARB_LIB/sites"
	for s in systemctl curl df door; do cp "$T.$s" "$T/bin/$s"; chmod +x "$T/bin/$s"; done
	printf 'alpha alpha.example 18081\nbeta beta.example 18082\n' >"$KARB_ETC/instances"
	: >"$T/sent"
	NOW=1800000000
}
# run [n]: n checks, a minute apart.
run() {
	local i
	for ((i = 0; i < ${1:-1}; i++)); do
		NOW=$((NOW + 60))
		WATCH_NOW=$NOW "$watch" 2>>"$T/log" || echo "karb-watch failed" >>"$T/sent"
	done
}
lines() { grep -c . "$T/sent"; }
check() { # what, expected number of lines, pattern the last one holds
	if [[ $(lines) == "$2" ]] && { [[ -z ${3:-} ]] || tail -n 1 "$T/sent" | grep -q -- "$3"; }; then
		echo "ok   $1"
	else
		echo "FAIL $1 (wanted $2 lines, last with: ${3:-})"
		cat "$T/sent" "$T/log" 2>/dev/null
		fails=$((fails + 1))
	fi
}
set_u() { echo "$2" >"$T/u/$1"; }

fresh
run 5
check 'a quiet night sends nothing' 0

fresh
printf 000 >"$T/health-18081"
run 2
check 'two failed checks are not yet an alarm' 0
run 1
check 'three in a row are' 1 'alpha is DOWN'
run 30
check 'and it is said once' 1
rm "$T/health-18081"
run 2
check 'one or two good answers do not end it' 1
run 1
check 'it is over, said once' 2 'alpha answers again'
run 5
check 'then quiet' 2

fresh
set_u karb@beta.service.active failed
run 3
check 'a stopped program' 1 'beta is DOWN'

fresh
printf 000 >"$T/health-18081"
run 2
rm "$T/health-18081"
run 2
check 'a planned restart does not ring' 0

fresh
set_u karb@alpha.service.enabled disabled
set_u karb@alpha.service.active inactive
printf 000 >"$T/health-18081"
run 10
check 'a suspended site does not ring' 0

fresh
touch -d @$NOW "$KARB_STATE/karb/alpha/maintenance"
set_u karb@alpha.service.active inactive
printf 503 >"$T/health-18081"
run 20
check 'an upgrade with the site closed does not ring' 0
run 60
check 'a site left closed for over an hour does' 1 'alpha is DOWN or closed'

fresh
printf 000 >"$T/health-18081"
: >"$KARB_LIB/sites/alpha.upgrade.lock"
(flock -x 9 && sleep 20) 9>"$KARB_LIB/sites/alpha.upgrade.lock" &
locker=$!
sleep 0.3
run 5
check 'an upgrade that holds its lock does not ring' 0
kill "$locker" 2>/dev/null
pkill -P "$locker" 2>/dev/null
wait "$locker" 2>/dev/null

fresh
set_u karb-backup@alpha.service.active activating
set_u karb@alpha.service.active inactive
run 5
check 'a site stopped while its backup runs does not ring' 0

fresh
run 1
for n in 1 2 3 4; do
	set_u karb@alpha.service.restarts $n
	run 1
done
check 'a program that keeps restarting' 1 'alpha keeps restarting'
run 30
check 'and then stops' 2 'alpha has stopped restarting'

fresh
echo 93 >"$T/disk"
run 4
check 'a filling disk' 1 'disk is 93% full'
echo 88 >"$T/disk"
run 2
check 'no end while it is still near the line' 1
echo 60 >"$T/disk"
run 2
check 'room again' 2 'room again'

fresh
mkdir -p "$KARB_STATE/karb-care/alpha"
date -u -d @$((NOW + 40 * 86400)) +%FT%TZ >"$KARB_STATE/karb-care/alpha/cert"
run 2
check 'a certificate with 40 days left' 0
date -u -d @$((NOW + 10 * 86400)) +%FT%TZ >"$KARB_STATE/karb-care/alpha/cert"
run 3
check 'a certificate ending within 14 days' 1 'alpha: its certificate ends'
date -u -d @$((NOW + 80 * 86400)) +%FT%TZ >"$KARB_STATE/karb-care/alpha/cert"
run 2
check 'renewed' 2 'renewed'

fresh
mkdir -p "$KARB_STATE/karb-care/alpha"
echo '2027-01-01T05:30:00Z failed' >"$KARB_STATE/karb-care/alpha/check"
run 3
check 'a damaged backup copy' 1 'DAMAGED'
echo '2027-01-08T05:30:00Z ok' >"$KARB_STATE/karb-care/alpha/check"
run 2
check 'sound again' 2 'sound'

fresh
set_u karb-home-push@alpha.timer.enabled enabled
set_u karb-home-push@alpha.service.active failed
run 3
check 'a home that cannot be saved' 1 'alpha: its home cannot be saved (push)'
set_u karb-home-push@alpha.service.active activating
run 2
check 'no end while the next try runs' 1
set_u karb-home-push@alpha.service.active inactive
run 2
check 'saved again' 2 'saved again'

# The queue: a real SQLite file with the two tables that are read.
queue() {
	python3 -I -c 'import sqlite3, sys, datetime
db = sqlite3.connect(sys.argv[1])
db.execute("CREATE TABLE IF NOT EXISTS settings (\"group\" TEXT PRIMARY KEY, value TEXT)")
db.execute("CREATE TABLE IF NOT EXISTS outbox (channel TEXT, recipient TEXT, body TEXT, status TEXT, created_at TEXT)")
db.execute("INSERT OR REPLACE INTO settings VALUES (?, ?)", ("notify", "{\"sms_phone\": \"09120000000\", \"bale_chat_id\": \"42\"}"))
if len(sys.argv) > 2:
    at = datetime.datetime.fromtimestamp(int(sys.argv[5]), datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%S.000000Z")
    db.execute("INSERT INTO outbox VALUES (?, ?, ?, ?, ?)", (sys.argv[2], sys.argv[3], "SECRET-BODY", sys.argv[4], at))
db.commit()' "$KARB_STATE/karb/alpha/karb.db" "$@"
}
settle() {
	python3 -I -c 'import sqlite3, sys
db = sqlite3.connect(sys.argv[1]); db.execute("UPDATE outbox SET status = ?", (sys.argv[2],)); db.commit()' "$KARB_STATE/karb/alpha/karb.db" "$1"
}
for channel in sms bale; do
	to=+989120000000
	[[ $channel == sms ]] || to=42
	fresh
	queue "$channel" "$to" pending $((NOW - 600))
	run 2
	check "$channel: ten minutes of waiting is not an alarm" 0
	queue "$channel" "$to" pending $((NOW - 4000))
	run 3
	check "$channel: over an hour is" 1 'alpha: messages to its owner'
	if grep -qE 'SECRET|9120000000' "$T/sent" "$T/log"; then
		echo "FAIL $channel: a line holds a number or a text"
		fails=$((fails + 1))
	fi
	settle failed
	run 3
	check "$channel: given up on is still not through" 1
	queue "$channel" "$to" sent $((NOW))
	run 2
	check "$channel: a later one gets through" 2 'nothing to its owner is waiting'
done
fresh
queue sms +989350000000 pending $((NOW - 4000))
run 3
check 'a visitor waiting is not the owner waiting' 0

fresh
printf 000 >"$T/health-18081"
printf 000 >"$T/health-18082"
echo 93 >"$T/disk"
export DAILY_LIMIT=2
run 3
check 'the limit: the last line says how many more' 2 '(and 1 more'
rm "$T/health-18081" "$T/health-18082"
echo 40 >"$T/disk"
run 5
check 'past the limit nothing is sent' 2
NOW=$((NOW + 86400))
echo 1 >"$T/door-rc"
run 1
rm "$T/door-rc"
run 1
check 'the next day says how many were held' 3 'more changes were not sent'
unset DAILY_LIMIT

fresh
printf 000 >"$T/health-18081"
echo 1 >"$T/door-rc"
run 4
check 'a door that cannot send' 0
state=$("$watch" status)
table=$("$root/deploy/karb-ctl" status alpha 2>"$T/ctl.err")
if grep -q 'CANNOT SEND' "$T/log" && [[ $state == *'CANNOT SEND'* && $table == *'alert door cannot send'* ]]; then
	echo 'ok   shows in the log, in karb-watch status and in karb-ctl status'
else
	echo 'FAIL the closed door is not shown'
	printf '%s\n' "$state" "$table"
	cat "$T/ctl.err"
	fails=$((fails + 1))
fi
rm "$T/door-rc"
run 8
check 'the line goes out once the door opens' 1 'alpha is DOWN'
state=$("$watch" status)
if [[ $state == 'door: works (last line arrived 20'* ]]; then echo 'ok   the door is fine again'; else
	echo 'FAIL door still shown closed'
	fails=$((fails + 1))
fi

fresh
printf 000 >"$T/health-18081"
echo 2 >"$T/door-rc"
run 10
check 'a line that reached one group is not said again' 1

# Arrives, never confirmed: the tries are what the limit counts.
fresh
printf 000 >"$T/health-18081"
: >"$T/unconfirmed"
run 30
check 'unconfirmed: the waits grow' 5 'alpha is DOWN'
run 600
check 'unconfirmed: the tenth try is the last of the day' 10
run 200
check 'unconfirmed: never more than the daily limit' 10
NOW=$((NOW + 86400))
rm "$T/unconfirmed"
run 1
check 'unconfirmed: still owed the next day, once' 11 'alpha is DOWN'
run 5
check 'unconfirmed: then quiet' 11

# A door that hangs is cut off and written down.
fresh
printf 000 >"$T/health-18081"
: >"$T/hang"
began=$SECONDS
ALERT_TIMEOUT=1 run 3
if [[ $("$watch" status) == 'door: CANNOT SEND'* ]] && ((SECONDS - began < 20)); then
	echo 'ok   a door that hangs shows as cannot send'
else
	echo "FAIL a door that hangs: $((SECONDS - began)) s, $("$watch" status | head -n 1)"
	fails=$((fails + 1))
fi

door_is() { # what, how the first line of status starts
	if [[ $("$watch" status) == "$2"* ]]; then echo "ok   $1"; else
		echo "FAIL $1: $("$watch" status | head -n 1)"
		fails=$((fails + 1))
	fi
}
fresh
run 2
door_is 'no line yet is not "works"' 'door: never tried'
printf 000 >"$T/health-18081"
echo 1 >"$T/door-rc"
run 3
rm "$T/health-18081"
run 5
door_is 'a trouble that ended by itself leaves the failure shown' 'door: CANNOT SEND'
rm "$T/door-rc"
run 11
door_is 'a repaired door clears with nothing new to say' 'door: never tried'
check 'and asking it posts nothing' 0
if [[ -s $T/checks ]]; then echo 'ok   it was asked'; else
	echo 'FAIL the door was never asked'
	fails=$((fails + 1))
fi
fresh
printf 000 >"$T/health-18081"
echo 1 >"$T/door-rc"
run 200
rm "$T/door-rc"
run 12
check 'after a long outage the line goes out within minutes' 1 'alpha is DOWN'

# The install steps leave karb-ctl to care-install, which first checks that
# the host loses no verb; a copy by hand would pass that check by itself.
book=${RUNBOOK:-$root/docs/runbooks/site-alarms-install.md}
if grep -q 'command -v [^`]*jq' "$book"; then echo 'ok   the runbook looks for jq'; else
	echo 'FAIL the runbook does not look for jq'
	fails=$((fails + 1))
fi
hand='(install|cp|mv|ln|rsync|tee|dd) [^`]*(sbin/karb-ctl|karb-ctl[^`]* /usr/local/sbin/?) *(`|$|&&|;)|> */usr/local/sbin/karb-ctl([ `]|$)'
if ! grep -En -- "$hand" "$book" && grep -q 'bash deploy/care-install`' "$book" &&
	grep -q 'bash deploy/care-install --undo`' "$book"; then
	echo 'ok   the runbook installs and takes back karb-ctl through care-install only'
else
	echo 'FAIL the runbook writes karb-ctl by hand, or misses care-install or its --undo'
	fails=$((fails + 1))
fi

rm -f "$T".{systemctl,curl,df,door}
((fails == 0)) || { echo "$fails failed"; exit 1; }
echo 'all watch tests passed'
