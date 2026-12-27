#!/usr/bin/env bash
# What karb-order refuses or repairs, on a host that is thrown away afterwards.
#   test-order-guards.sh BINARY
# A systemd host with karb-ctl installed and NO other site; invented business, no message is sent.
# shellcheck disable=SC2016 # the stand-in senders expand their own variables
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
bin=$1
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
chmod 755 "$work"
failures=0

printf '#!/bin/sh\ncat >> %s/sent\necho >> %s/sent\n' "$work" "$work" >"$work/sender"
chmod 700 "$work/sender"
order() { # order SITE [MOBILE]
	cat >"$work/$1.json" <<J
{"order": 1, "site": "$1", "host": "$1.test", "trade": "salon", "country": "IR", "language": "fa",
 "business": {"business_name": "سالن نگهبان آزمایشی", "mobile": "${2:-09120000007}"}}
J
}
run() { # run SITE [args]; the output is in $out, the exit code is returned
	local s=$1
	shift
	out=$("$here/karb-order" "$work/$s.json" --binary "$bin" --send "$work/sender" "$@" 2>&1)
}
drop() { # takes a case's site off this throwaway host
	karb-ctl remove "$1" >/dev/null 2>&1
	rm -rf "/var/lib/private/karb/$1" "/etc/karb/$1.toml" "/etc/karb/$1.d" "/etc/karb/orders/$1.state" "/usr/local/lib/karb/sites/$1"
	[[ ! -f /etc/karb/instances ]] || sed -i "/^$1 /d" /etc/karb/instances
}
ok() { printf 'ok    %s\n' "$1"; }
no() { printf 'FAIL  %s: %s\n' "$1" "$(tail -n 2 <<<"$out")"; failures=$((failures + 1)); }
people() { python3 -c 'import sqlite3,sys; print(sqlite3.connect("file:%s?mode=ro" % sys.argv[1], uri=True).execute("select count(*) from users").fetchone()[0])' "/var/lib/private/karb/$1/karb.db" 2>/dev/null || echo gone; }

# 1. a site someone has moved into is left as it is, on a second run and on --remove
order g1
KARB_ORDER_BREAK=after:site run g1
karb-ctl exec g1 -- user create-owner --config /etc/karb/g1.toml someone --setup-link >/dev/null 2>&1
if ! run g1 --remove && [[ $(people g1) == 1 ]]; then ok "--remove leaves another account's site"; else no "--remove leaves another account's site"; fi
run g1
if [[ $(people g1) == 1 ]] && grep -q 'left as it is' <<<"$out" && systemctl is-active -q karb@g1; then ok "a rerun leaves another account's site"; else no "a rerun leaves another account's site"; fi
drop g1

# 2. a host that a route or the inventory already covers is refused before anything
mkdir -p "$work/routes"
printf 'TRAEFIK_DYNAMIC=%s\n' "$work/routes" >/etc/karb/ctl.env
printf 'http:\n  routers:\n    x:\n      rule: "Host(`www.g2.test`)"\n' >"$work/routes/other.yml"
order g2
run g2
if (($? == 2)) && grep -q 'route already answers' <<<"$out" && ! grep -q '^g2 ' /etc/karb/instances 2>/dev/null; then ok "a routed www name is refused"; else no "a routed www name is refused"; fi
rm "$work/routes/other.yml" /etc/karb/ctl.env
drop g2
printf 'elsewhere www.g3.test 8900\n' >>/etc/karb/instances
order g3
run g3
if (($? == 2)) && grep -q 'already in the inventory' <<<"$out"; then ok "a listed www name is refused"; else no "a listed www name is refused"; fi
sed -i '/^elsewhere /d' /etc/karb/instances
drop g3

# 3. a site that does not pass sends nothing
rm -f "$work/sent"
order g4
KARB_ORDER_BREAK=before:verify run g4
python3 - /var/lib/private/karb/g4/karb.db <<'PY'
import sqlite3, sys
db = sqlite3.connect(sys.argv[1], timeout=30)
db.execute("update site_page set data=json_set(data,'$.published',json('false')) where json_extract(data,'$.slug')='contact'"); db.commit()
PY
systemctl restart karb@g4
sleep 2
run g4
if (($? == 1)) && [[ ! -s $work/sent ]]; then ok "a failed check sends no link"; else no "a failed check sends no link"; fi
drop g4

# 4. an inventory with a comment on a line and no last newline
printf 'keep keep.test 8900 # a note' >/etc/karb/instances
order g5
if run g5 && grep -qx 'keep keep.test 8900 # a note' /etc/karb/instances && grep -qE '^g5 g5\.test [0-9]+$' /etc/karb/instances; then
	ok "comments and a missing newline are handled"
else no "comments and a missing newline are handled"; fi
drop g5
sed -i '/^keep /d' /etc/karb/instances

# 5. the job runner's lock holds an order back
mkdir -p /var/lib/karb-agent
exec 8>>/var/lib/karb-agent/runner.lock
flock 8
order g6
out=$(timeout 8 "$here/karb-order" "$work/g6.json" --binary "$bin" --send "$work/sender" 2>&1 8>&-)
rc=$?
if ((rc == 124)) && grep -q 'waiting' <<<"$out" && [[ ! -e /etc/karb/g6.toml ]]; then ok "the runner's lock is taken"; else no "the runner's lock is taken"; fi
exec 8>&-
drop g6

echo "failures: $failures"
((failures == 0))
