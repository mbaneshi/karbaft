#!/usr/bin/env bash
# Breaks karb-order on purpose and shows what is left and what the next run does.
# For a THROWAWAY host only (a systemd container with karb-ctl and its units installed): it makes
# sites, stops them and fills a disk. Run as root:
#
#   test-order-breaks.sh BINARY SENDER [ORDER.json]
#   BREAK_DISK=1 test-order-breaks.sh ...   only the full-disk case, on a host with no site yet
#
# SENDER is a stand-in for the message provider; it must refuse while /tmp/sender-says-no exists.
set -uo pipefail
here=$(CDPATH='' cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
bin=$1 sender=$2 base=${3:-$here/order.example.json}
work=$(mktemp -d)
failures=0

order() { # order NAME: a copy of the base order under a new site name
	python3 -I -c 'import json,sys
o=json.load(open(sys.argv[1])); o["site"]=sys.argv[2]; o["host"]=sys.argv[2]+".test"
json.dump(o,open(sys.argv[3],"w"),ensure_ascii=False)' "$base" "$1" "$work/$1.json"
}
go() { "$here/karb-order" "$work/$1.json" --binary "$bin" --send "$sender" >"$work/$1.log" 2>&1; }
remove() { "$here/karb-order" "$work/$1.json" --remove >>"$work/$1.log" 2>&1; }
left() { # what a run left behind, in one phrase
	local s=$1 line unit people=-
	line=$(grep -c "^$s " /etc/karb/instances 2>/dev/null || true)
	unit=$(systemctl is-active "karb@$s" 2>/dev/null || true)
	[[ -f /var/lib/private/karb/$s/karb.db ]] &&
		people=$(sqlite3 -readonly "/var/lib/private/karb/$s/karb.db" 'select count(*) from users' 2>/dev/null || echo '?')
	echo "listed=${line:-0} unit=$unit accounts=$people done=$(python3 -I -c 'import json,sys
try: print(",".join(json.load(open(sys.argv[1]))["done"]) or "none")
except OSError: print("no-state")' "/etc/karb/orders/$s.state")"
}
last() { tail -1 "$work/$1.log" | cut -c1-110; }
row() { printf '| %s | %s | %s | %s |\n' "$1" "$2" "$3" "$4"; }
judge() { # judge NAME WHERE LEFT: run the same order again; it must pass
	if go "$1"; then row "$2" "$3" "passed" "$(grep -c '^FAIL ' "$work/$1.log") failed checks"
	else row "$2" "$3" "DID NOT PASS" "$(last "$1")"; failures=$((failures + 1)); fi
}

echo "| broke at | left behind | next run | note |"
echo "|---|---|---|---|"

# A full disk, faked by a small file system under the sites' data. Only on a host with no site yet.
if [[ ${BREAK_DISK:-} == 1 ]]; then
	mkdir -p /var/lib/private && mount -t tmpfs -o size="${BREAK_DISK_SIZE:-600k}",mode=0700 tmpfs /var/lib/private
	s=brdisk; order $s; go $s; rc=$?; l=$(left $s); why=$(last $s)
	mount -o remount,size=500m /var/lib/private
	((rc == 1)) || { row "disk full" "-" "break not reached" "rc=$rc"; failures=$((failures + 1)); }
	judge $s "disk full" "$l"
	echo "# disk: $why"
	echo "failures: $failures"
	exit $((failures > 0))
fi

n=0
for point in before:check after:check before:site after:site before:content content:migrated after:content before:link after:link before:verify after:verify; do
	n=$((n + 1)); s=br$n; order $s
	KARB_ORDER_BREAK=$point go $s
	rc=$?
	((rc == 1)) || { row "$point" "-" "break not reached" "rc=$rc"; failures=$((failures + 1)); continue; }
	judge $s "$point" "$(left $s)"
done

s=brsender; order $s; touch /tmp/sender-says-no; go $s; l=$(left $s); why=$(last $s); rm /tmp/sender-says-no
judge $s "the sender says no" "$l"
echo "# sender: $why"

s=brkill; order $s
"$here/karb-order" "$work/$s.json" --binary "$bin" --send "$sender" >"$work/$s.log" 2>&1 & pid=$!
for _ in $(seq 600); do grep -q '^DONE  site' "$work/$s.log" 2>/dev/null && break; sleep 0.05; done
sleep 0.5; kill -9 $pid 2>/dev/null; wait $pid; rc=$?; sleep 3
((rc == 137)) || { row "kill -9 during content" "-" "break not reached" "rc=$rc"; failures=$((failures + 1)); }
judge $s "kill -9 during content" "$(left $s)"

s=brport; order $s; port=8100; while grep -q " $port\$" /etc/karb/instances; do port=$((port + 1)); done
python3 -I -m http.server $port --bind 127.0.0.1 >/dev/null 2>&1 & h=$!; sleep 1
if go $s; then row "the next port is taken" "-" "passed at once" "took $(awk -v s=$s '$1==s{print $3}' /etc/karb/instances), not $port"
else row "the next port is taken" "$(left $s)" "DID NOT PASS" "$(last $s)"; failures=$((failures + 1)); fi
kill $h

s=brtwice; order $s; go $s & a=$!; "$here/karb-order" "$work/$s.json" --binary "$bin" --send "$sender" >"$work/$s.2.log" 2>&1; rb=$?; wait $a; ra=$?
made=$(grep -c '^DONE  site' "$work/$s.log" "$work/$s.2.log" | awk -F: '{n+=$2} END{print n}')
row "the same order twice at once" "$(left $s)" "exit $ra and $rb" "site made $made time(s), $(grep -l 'waiting for it' "$work/$s.log" "$work/$s.2.log" | wc -l) run waited"
((ra == 0 && rb == 0 && made == 1)) || failures=$((failures + 1))

order brtwo; order brthree; go brtwo & a=$!; go brthree; rb=$?; wait $a; ra=$?
ports=$(awk '$1=="brtwo"||$1=="brthree"{print $3}' /etc/karb/instances | tr '\n' ' ')
row "two orders at once" "ports $ports" "exit $ra and $rb" "each has its own port"
((ra == 0 && rb == 0)) || failures=$((failures + 1))

s=brremove; order $s; KARB_ORDER_BREAK=after:content go $s; remove $s; l=$(left $s)
judge $s "after:content, then --remove" "after removing: $l"

echo "failures: $failures"
exit $((failures > 0))
