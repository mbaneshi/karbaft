#!/usr/bin/env bash
# The owner's setup link reaches the sender and nothing else, on a host that is thrown away afterwards.
# shellcheck disable=SC2016 # the stand-in senders expand their own variables
#   test-order-link.sh BINARY
# A systemd host with karb-ctl installed and NO other site; invented business, no message is sent.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
bin=$1
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
fail() { echo "FAIL: $*" >&2; exit 1; }

cat >"$work/order.json" <<'J'
{"order": 1, "site": "linktest", "host": "linktest.test", "trade": "salon", "country": "IR", "language": "fa",
 "business": {"business_name": "سالن پیوند آزمایشی", "mobile": "09120000005"}}
J
# Each sender keeps what it was given in $work/seen (the test needs it) and then misbehaves.
sender() {
	printf '#!/bin/sh\ninput=$(cat); printf "%%s\\n" "$input" >>%s/seen\n%s\n' "$work" "$2" >"$work/$1"
	chmod 700 "$work/$1"
}
sender refuses 'echo "$input"; echo "$input" >&2; exit 3'
sender garbles 'printf "\377\n"; echo "$input" >&2; exit 0'
sender takes 'exit 0'
: >"$work/output"
order() { "$here/karb-order" "$work/order.json" --binary "$bin" --send "$work/$1" >>"$work/output" 2>&1; }

if order refuses; then fail "a sender that says no passed"; fi
if order garbles; then fail "a sender that garbles passed"; fi
if order no-such-sender; then fail "a missing sender passed"; fi
order takes || fail "the last run did not pass: $(tail -5 "$work/output")"

tokens=$(sed -n 's/.*token=\([A-Za-z0-9_-]*\).*/\1/p' "$work/seen" | sort -u)
[[ $(wc -l <<<"$tokens") -ge 3 ]] || fail "expected a new link for each try"
printf '%s\n' "$tokens" >"$work/tokens"
journalctl --no-pager >"$work/journal"
if grep -qFf "$work/tokens" "$work/output"; then fail "a link is in karb-order's output"; fi
if grep -qFf "$work/tokens" "$work/journal"; then fail "a link is in the journal"; fi
found=$(grep -rlaFf "$work/tokens" /etc /var /run /tmp /opt /root 2>/dev/null | grep -v "^$work/" || true)
[[ -z $found ]] || fail "a link is on disk: $found"
echo "PASS: $(wc -l <"$work/tokens") links, each only at the sender"
