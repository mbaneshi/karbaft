#!/usr/bin/env bash
# An order through karb-job-runner, end to end, on a host that is thrown away afterwards.
#   test-order.sh
# A systemd host with karb-ctl, karb-job-runner, its ctl.env, a release and the packs installed, git,
# and NO site. Invented business; the sender writes to a file; no remote, no network.
# shellcheck disable=SC2016 # the stand-in senders expand their own variables
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
chmod 755 "$work"
A=/var/lib/karb-agent
failures=0
zone=$(sed -n 's/^PROVISION_ZONE=//p' /etc/karb/ctl.env)

printf '#!/bin/sh\ncat >> %s/sent\necho >> %s/sent\n' "$work" "$work" >"$work/sender"
printf '#!/bin/sh\nexit 3\n' >"$work/refusing"
printf '#!/bin/sh\nsleep 30\n' >"$work/slow"
chmod 700 "$work"/sender "$work"/refusing "$work"/slow

order() { # order SITE [MOBILE]
	cat >"$work/$1.json" <<J
{"order": 1, "site": "$1", "trade": "salon", "features": ["appointments", "leads", "faq"],
 "business": {"business_name": "سالن آزمایشی $1", "city": "شهر نمونه", "mobile": "${2:-09120000007}"}}
J
}
run() { # run SITE [args]; the output is in $out, the exit code is returned
	local s=$1
	shift
	out=$("$here/karb-order" "$work/$s.json" --send "$work/sender" "$@" 2>&1)
}
drop() { # takes a site off this throwaway host
	karb-ctl remove "$1" >/dev/null 2>&1
	rm -rf "/var/lib/private/karb/$1" "/var/lib/private/karb-backups/$1" /etc/karb/"$1".* "/etc/karb/built/$1" "/etc/karb/orders/$1.json" "/usr/local/lib/karb/sites/$1"
	sed -i "/^$1 /d" /etc/karb/instances
	[[ ! -f $A/provisioned ]] || sed -i "/^$1\$/d" $A/provisioned
	rm -f $A/runner/*/half
}
ok() { printf 'ok    %s\n' "$1"; }
check() { local what=$1; shift; if "$@"; then ok "$what"; else
	printf 'FAIL  %s: %s\n' "$what" "$(tail -n 3 <<<"$out")"
	failures=$((failures + 1))
fi; }
said() { grep -q "$1" <<<"$out"; }
links() { grep -c token= "$work/sent" 2>/dev/null || true; }
db() { python3 -c 'import sqlite3,sys; print(*(r[0] for r in sqlite3.connect("file:%s?mode=ro" % sys.argv[1], uri=True).execute(sys.argv[2])))' "/var/lib/private/karb/$1/karb.db" "$2" 2>/dev/null; }
port() { awk -v s="$1" '$1 == s { print $3 }' /etc/karb/instances; }
page() { curl -s -H "Host: $1.$zone" -H 'X-Forwarded-Proto: https' "http://127.0.0.1:$(port "$1")$2"; }
pages() { # pages SITE DIR: what a visitor gets, without what differs from one minute to the next
	mkdir -p "$2"
	for p in / /services /contact /nobat; do
		page "$1" "$p" | sed -E 's/\?v=[0-9a-f]+//g; s/nonce="[^"]*"/nonce=""/g; s/(name="(csrf|token|ts)" value=)"[^"]*"/\1""/g' >"$2/$(tr / _ <<<"$p").html"
	done
}

echo "== an order becomes a checked site"
order site1
start=$(date +%s.%N)
run site1
rc=$?
echo "seconds from order to checked site and sent link: $(python3 -c "print(f'{$(date +%s.%N)-$start:.1f}')")"
check "the order passes" test "$rc" = 0
check "one link, at the sender" test "$(links)" = 1
check "the home page shows the business" grep -q 'سالن آزمایشی site1' <<<"$(page site1 /)"
check "the ordered features are on" test "$(db site1 "select module from site_modules where enabled and module in ('appointments','leads','faq') order by 1" )" = 'appointments faq leads'
check "what it was built from is recorded" grep -q '^program=karb-' /etc/karb/built/site1
check "the link is kept nowhere" test -z "$(grep -rl "$(sed -n 's/.*token=\([A-Za-z0-9_-]*\).*/\1/p' "$work/sent")" /etc/karb $A 2>/dev/null)"
run site1
check "a second run sends nothing more" test "$(links)" = 1
order site1 09120000008
run site1
check "another order for the name is refused" said 'another order'


echo "== a sender that does not take the link"
order site2
out=$("$here/karb-order" "$work/site2.json" --send "$work/refusing" 2>&1)
check "a refusing sender is told" said 'did not take the link'
out=$(KARB_SEND_TIMEOUT=2 "$here/karb-order" "$work/site2.json" --send "$work/slow" 2>&1)
check "a sender that hangs is given up on" said 'did not take the link'
run site2
check "the next run sends a fresh link" test "$(links)" = 2
drop site2

echo "== what an order may not do"
order site3 12345
run site3
check "a number that is no mobile is refused" said 'needs a mobile number'

order admin
run admin
check "a reserved name is refused by the runner" said 'reserved name'
printf 'other www.site4.%s 8190' "$zone" >>/etc/karb/instances
order site4
run site4
check "an address already listed is refused" said 'already in use'
echo >>/etc/karb/instances
sed -i '/^$/d; /^other /d' /etc/karb/instances
order site5
printf 'keep keep.test 8191 # a note' >>/etc/karb/instances
run site5
check "a comment and a missing last newline are handled" grep -qx 'keep keep.test 8191 # a note' /etc/karb/instances
check "and the new line stands alone" grep -qE "^site5 site5\.$zone [0-9]+\$" /etc/karb/instances
drop site5
sed -i '/^keep /d' /etc/karb/instances

echo "== a half-built site someone has moved into"
printf 'not a price list' >/etc/karb/prices.toml
chmod 644 /etc/karb/prices.toml
echo 'PRICES_FILE=/etc/karb/prices.toml' >>/etc/karb/ctl.env
order site6
before=$(links)
run site6
check "a build that fails sends nothing" test "$(links)" = "$before"
sed -i '/^PRICES_FILE=/d' /etc/karb/ctl.env
karb-ctl exec site6 -- user create-owner --config /etc/karb/site6.toml someone --setup-link >/dev/null 2>&1
run site6
check "a site with another account is left" test "$(db site6 "select count(*) from users where username='someone'")" = 1
check "and the order is told the name is taken" said 'name_taken'
drop site6
echo 'PRICES_FILE=/etc/karb/prices.toml' >>/etc/karb/ctl.env
run site6
sed -i '/^PRICES_FILE=/d' /etc/karb/ctl.env
run site6
check "a half-built site nobody entered is built again" said 'PASS: site6'
drop site6

echo "== a priced feature"
cat >/etc/karb/prices.toml <<'P'
# Invented prices for this test only.
[[units]]
capability = "feature:module:appointments"
unit = "30d"
rial_per_unit = 900
P
echo 'PRICES_FILE=/etc/karb/prices.toml' >>/etc/karb/ctl.env
order site7
run site7
check "a priced feature is built off" test "$(db site7 "select enabled from site_modules where module='appointments'")" = 0
check "and the others on" test "$(db site7 "select enabled from site_modules where module='faq'")" = 1
karb-ctl exec site7 -- entitlement grant --config /etc/karb/site7.toml --feature module:appointments --note 'invented grant' >/dev/null 2>&1
systemctl restart karb@site7
sleep 3
check "the operator's grant turns it on" test "$(db site7 "select enabled from site_modules where module='appointments'")" = 1
drop site7
sed -i '/^PRICES_FILE=/d' /etc/karb/ctl.env

echo "== the runner's lock"
exec 8>>$A/runner.lock
flock 8
order site8
out=$(timeout 6 "$here/karb-order" "$work/site8.json" --send "$work/sender" 2>&1 8>&-)
check "an order waits for the runner's lock" test "$?" = 124 -a ! -e /etc/karb/site8.toml
exec 8>&-
rm -f $A/orders/*.job $A/orders/*.vars /etc/karb/orders/site8.json

echo "== who is told of requests, and booking hours"
check "the order's mobile is told of requests" grep -q '09120000007' <<<"$(db site1 "select value from settings where \"group\" = 'notify'")"
check "no hours in the order, no hours on the site" test "$(db site1 'select count(*) from appointments_availability_rule')" = 0
check "and they are named as left to enter" grep -q '^to enter: booking hours' /etc/karb/built/site1.notes
order site9
sed -i 's/"city"/"open": "sat-wed 10:00-20:00", "phone": "07100000000", "city"/' "$work/site9.json"
run site9
check "an order with hours passes" test "$?" = 0
check "and gives bookable hours" test "$(db site9 'select count(*) from appointments_availability_rule')" -gt 0
check "with nothing left to enter for them" test -z "$(grep 'booking hours' /etc/karb/built/site9.notes)"
check "the answer says who is told, digits hidden" said '0912\.\.\.007'
check "the pages print the shop's number" grep -q '07100000000' <<<"$(page site9 /contact)"
check "and not the owner's" test -z "$(for p in / /services /contact /nobat; do page site9 $p; done | grep -E '09120000007|989120000007')"
drop site9

echo "== the same site again, from its home"
pages site1 "$work/first"
karb-ctl home init site1 >/dev/null 2>&1
systemctl start karb-home-commit@site1.service
git -c safe.directory='*' clone -q /var/lib/karb-home-out/site1/head.bundle -b main "$work/home"
drop site1
order site1
start=$(date +%s.%N)
run site1 --home "$work/home"
rc=$?
echo "seconds from order to site rebuilt from its home: $(python3 -c "print(f'{$(date +%s.%N)-$start:.1f}')")"
check "the rebuild passes" test "$rc" = 0
check "what it was built from is the home" grep -q '^home=' /etc/karb/built/site1
pages site1 "$work/second"
for f in "$work"/first/*.html; do
	printf '      %s %s differing lines\n' "$(basename "$f")" "$(diff "$f" "$work/second/$(basename "$f")" | grep -c '^[<>]')"
done
diff "$work/first/_.html" "$work/second/_.html" | cut -c1-300
check "the home page shows the business again" grep -q 'سالن آزمایشی site1' <<<"$(page site1 /)"
check "and says what a person must still enter" said '^to enter: staff'

echo "failures: $failures"
((failures == 0))
