#!/usr/bin/env bash
# One round: order a site, change it, keep its home, and build it again on another host.
#   test-order-rebuild.sh BINARY first OUT    on one throwaway host
#   test-order-rebuild.sh BINARY second OUT   on a second one, given the same OUT directory
# Systemd hosts with karb-ctl and git installed and NO other site; invented business, no remote.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
bin=$1
phase=$2
out=$3
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$out"
cat >"$work/order.json" <<'J'
{"order": 1, "site": "homesalon", "host": "homesalon.test", "trade": "salon", "country": "IR", "language": "fa",
 "business": {"business_name": "سالن خانهٔ آزمایشی", "city": "شهر نمونه", "mobile": "09120000006",
              "address": "خیابان ساختگی، پلاک ۶", "hours": "هر روز ۹ تا ۱۷ (ساختگی)"}}
J
# Keeps the link so that the "owner" below can use it. Only in this throwaway test.
printf '#!/bin/sh\ncat > %s/message\n' "$work" >"$work/sender"
chmod 700 "$work/sender"

pages() { # pages DIR: what a visitor gets, without what differs from one server or minute to the next
	local port p
	port=$(sed -n 's/^bind *= *"127.0.0.1:\([0-9]*\)".*/\1/p' /etc/karb/homesalon.toml)
	mkdir -p "$1"
	for p in / /services /contact /nobat; do
		curl -s -H 'Host: homesalon.test' -w '\nstatus %{http_code}\n' "http://127.0.0.1:$port$p" |
			sed -E 's/\?v=[0-9a-f]+//g; s/nonce="[^"]*"/nonce=""/g; s/(name="(csrf|token|ts)" value=)"[^"]*"/\1""/g' \
				>"$1/$(tr / _ <<<"$p").html"
	done
}

if [[ $phase == first ]]; then
	"$here/karb-order" "$work/order.json" --binary "$bin" --send "$work/sender" | tee "$out/first.check"
	port=$(sed -n 's/^bind *= *"127.0.0.1:\([0-9]*\)".*/\1/p' /etc/karb/homesalon.toml)
	echo "== the owner signs in and changes one page and one setting"
	python3 - "$port" "$work/message" /var/lib/karb/homesalon/karb.db <<'PY'
import json, sys, urllib.parse, http.client, secrets, sqlite3
port = int(sys.argv[1]); jar = {}
token = urllib.parse.parse_qs(urllib.parse.urlparse(json.load(open(sys.argv[2]))["link"]).query)["token"][0]
def call(method, path, body=None):
    c = http.client.HTTPConnection("127.0.0.1", port, timeout=30)
    c.request(method, path, json.dumps(body) if body is not None else None,
              {"content-type": "application/json", "origin": "https://homesalon.test", "host": "homesalon.test",
               "cookie": "; ".join(f"{k}={v}" for k, v in jar.items())})
    r = c.getresponse(); data = r.read()
    for k, v in r.getheaders():
        if k.lower() == "set-cookie":
            name, value = v.split(";")[0].split("=", 1); jar[name] = value
    print(f"   {method} {path} -> {r.status}")
    if r.status >= 400: sys.exit(data.decode()[:300])
    return json.loads(data) if data[:1] == b"{" else None
call("POST", "/v1/auth/setup", {"token": token, "password": secrets.token_urlsafe(24)})
db = sqlite3.connect(f"file:{sys.argv[3]}?mode=ro", uri=True)
page, version = db.execute("select id, version from site_page where json_extract(data,'$.slug')='contact'").fetchone()
call("POST", "/v1/commands/page.change", {"page_id": page, "version": version,
     "ops": [{"op": "set", "id": "hours", "props": {"title": "ساعت کاری تازه (تغییر آزمایشی)"}}]})
site = call("GET", "/v1/settings/site")
value = dict(site["value"], tagline="شعار تازه (تغییر آزمایشی)")
call("PUT", "/v1/settings/site", {"value": value, "version": site["version"]})
PY
	echo "== its home"
	karb-ctl home init homesalon >/dev/null
	systemctl start karb-home-commit@homesalon.service
	rm -rf "${out:?}/home"
	git -c safe.directory='*' clone -q /var/lib/karb-home-out/homesalon/head.bundle -b main "$out/home"
	pages "$out/pages-first"
else
	"$here/karb-order" "$work/order.json" --binary "$bin" --send "$work/sender" --home "$out/home" | tee "$out/second.check"
	pages "$out/pages-second"
	echo "== the two sites, check lines"
	verdicts() { grep -E '^(PASS|FAIL)  ' "$1"; }
	diff <(verdicts "$out/first.check") <(verdicts "$out/second.check") && echo "same check result"
	echo "== the two sites, what a visitor gets"
	for f in "$out"/pages-first/*.html; do
		if cmp -s "$f" "$out/pages-second/$(basename "$f")"; then echo "same    $(basename "$f")"; else
			echo "DIFFERS $(basename "$f"): $(diff "$f" "$out/pages-second/$(basename "$f")" | grep -c '^[<>]') lines"; fi
	done
	grep -q "تغییر آزمایشی" "$out/pages-second/_contact.html" && echo "the owner's page change came back"
fi
