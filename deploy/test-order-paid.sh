#!/usr/bin/env bash
# One priced order, then its owner pays, on a host that is thrown away afterwards.
#   test-order-paid.sh BINARY
# A systemd host with karb-ctl installed and NO other site. Every price, business and payment here is
# invented; the gateway is a stand-in on 127.0.0.1 that says each payment succeeded. No money moves.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
bin=$1
work=$(mktemp -d)
trap 'kill "${gateway:-0}" 2>/dev/null || true; rm -rf "$work"' EXIT
chmod 755 "$work"

cat >"$work/gateway.py" <<'PY'
import itertools, json
from http.server import BaseHTTPRequestHandler, HTTPServer
ids, amounts = itertools.count(1000), {}
class H(BaseHTTPRequestHandler):
    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers["content-length"])))
        if self.path == "/v1/request":
            t = next(ids); amounts[t] = body["amount"]
            out = {"trackId": t, "result": 100, "message": "success"}
        else:
            out = {"result": 100, "status": 1, "amount": amounts[body["trackId"]], "refNumber": body["trackId"],
                   "paidAt": "2026-01-01T00:00:00", "cardNumber": "000000****0000", "message": "success"}
        data = json.dumps(out).encode()
        self.send_response(200); self.send_header("content-type", "application/json"); self.end_headers(); self.wfile.write(data)
    def log_message(self, *a): pass
HTTPServer(("127.0.0.1", 4700), H).serve_forever()
PY
# Keeps the link so that the "owner" below can use it. Only in this throwaway test.
printf '#!/bin/sh\ncat > %s/message\n' "$work" >"$work/sender"
chmod 700 "$work/sender"
cat >"$work/prices.toml" <<'T'
[[units]]
capability = "feature:module:appointments"
unit = "30d"
rial_per_unit = 900
[[units]]
capability = "feature:module:faq"
unit = "30d"
rial_per_unit = 700
T
chmod 644 "$work/prices.toml"
cat >"$work/order.json" <<'J'
{"order": 1, "site": "paidtest", "host": "paidtest.test", "trade": "salon", "country": "IR", "language": "fa",
 "features": ["appointments", "leads", "faq"],
 "business": {"business_name": "سالن پولی آزمایشی", "mobile": "09120000004"}}
J

python3 "$work/gateway.py" & gateway=$!
order() { "$here/karb-order" "$work/order.json" --binary "$bin" --send "$work/sender" --prices "$work/prices.toml" "$@"; }

echo "== 1. the order, faq granted"
order --grant faq --grant-note "invented grant"

echo "== 2. the owner signs in with the link and pays for appointments"
printf '\n[zibal]\nmerchant = "zibal"\napi_base = "http://127.0.0.1:4700/"\n' >>/etc/karb/paidtest.toml
systemctl restart karb@paidtest.service
cat >"$work/owner.py" <<'PY'
import json, sys, time, urllib.parse, http.client, secrets
port = int(sys.argv[1]); token = urllib.parse.parse_qs(urllib.parse.urlparse(json.load(open(sys.argv[2]))["link"]).query)["token"][0]
jar = {}
def call(method, path, body=None):
    c = http.client.HTTPConnection("127.0.0.1", port, timeout=30)
    head = {"content-type": "application/json", "origin": "https://paidtest.test", "host": "paidtest.test",
            "cookie": "; ".join(f"{k}={v}" for k, v in jar.items())}
    c.request(method, path, json.dumps(body) if body is not None else None, head)
    r = c.getresponse(); data = r.read()
    for k, v in r.getheaders():
        if k.lower() == "set-cookie":
            name, value = v.split(";")[0].split("=", 1); jar[name] = value
    print(f"   {method} {path.split('?')[0]} -> {r.status}")
    if r.status >= 400: sys.exit(data.decode()[:300])
    return json.loads(data) if data[:1] == b"{" else None
for _ in range(60):
    try: call("GET", "/readyz"); break
    except OSError: time.sleep(0.5)
call("POST", "/v1/auth/setup", {"token": token, "password": secrets.token_urlsafe(24)})
track = call("POST", "/v1/wallet/topup", {"amount_rial": 500000})["track_id"]
call("GET", f"/pay/callback?trackId={track}")
call("POST", "/v1/commands/entitlement.purchase", {"feature": "module:appointments", "unit": "30d", "amount_rial": 900})
PY
port=$(sed -n 's/^bind *= *"127.0.0.1:\([0-9]*\)".*/\1/p' /etc/karb/paidtest.toml)
python3 "$work/owner.py" "$port" "$work/message"

echo "== 3. the same order again: the check now reads what was paid"
order

echo "== 4. --remove after the owner is in must refuse"
if order --remove; then echo "FAIL: the site was set aside"; exit 1; fi

echo "== 5. the same, for a run that stopped before it was recorded as handed over"
python3 - /etc/karb/orders/paidtest.state <<'PY'
import json, sys
s = json.load(open(sys.argv[1])); s["done"] = ["site", "content", "link"]; json.dump(s, open(sys.argv[1], "w"), ensure_ascii=False)
PY
if order --remove; then echo "FAIL: the site was set aside"; exit 1; fi
grep -q '^paidtest ' /etc/karb/instances && echo "PASS: paid test"
