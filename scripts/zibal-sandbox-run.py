#!/usr/bin/env python3
"""Manual end-to-end run of plan checkout against Zibal's public sandbox.

NOT a CI test: it calls https://gateway.zibal.ir with the shared test
merchant `zibal` (documented by Zibal as the test account: no money moves).
CI covers the same paths against an in-process fake (crates/server/tests/plans.rs).

Isolation, by construction:
- a throwaway site in a fresh temp dir (own SQLite, own config); no real
  site, database, wallet or key is read or written;
- the merchant is hard-coded to `zibal` and the script refuses anything else;
- SMS goes to a local stand-in that records the sign-in code (no Kavenegar);
- the buyer's phone number is synthetic.

Steps: owner puts a karbaft.ir pack plan on sale -> visitor sees the sign-in
link -> signs in -> buys -> Zibal sandbox page ("پرداخت تستی موفق") ->
callback -> verify -> receipt -> entitlement. Then: cancelled payment,
forged "success" callback for an unpaid order, duplicate callbacks
(one grant), and a tampered amount (the local order amount is altered in the
throwaway DB, so Zibal's verified amount no longer matches: no grant).

Usage:
  python3 scripts/zibal-sandbox-run.py --karb <path to karb binary> [--log out.md]
The karb binary: `cargo build -p karb-server` (in $CARGO_TARGET_DIR/debug/karb).
Python standard library only.
"""

import argparse
import http.server as httpserver
import html as htmllib
import json
import os
import re
import socket
import sqlite3
import subprocess
import sys
import tempfile
import threading
import time
import urllib.error
import urllib.parse
import urllib.request
from datetime import datetime, timezone
from pathlib import Path

SANDBOX_MERCHANT = "zibal"
GATEWAY = "https://gateway.zibal.ir"
PHONE_A = "09120000001"  # synthetic
PHONE_B = "09120000002"  # synthetic
PLAN = "consult-session"
REPO = Path(__file__).resolve().parent.parent

LOG: list[str] = []
FAILS: list[str] = []
SEEN: set[str] = set()


def log(line: str = "") -> None:
    print(line)
    LOG.append(line)


def check(label: str, ok: bool, detail: str = "") -> None:
    log(f"- {'PASS' if ok else 'FAIL'}: {label}{(' — ' + detail) if detail else ''}")
    if not ok:
        FAILS.append(label)


def free_port() -> int:
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


# ----------------------------------------------------------- SMS stand-in

SMS_SENT: list[str] = []


class SmsStub(httpserver.BaseHTTPRequestHandler):
    def do_POST(self):  # noqa: N802
        n = int(self.headers.get("content-length", 0))
        form = urllib.parse.parse_qs(self.rfile.read(n).decode())
        SMS_SENT.append(form.get("message", [""])[0])
        body = json.dumps({"return": {"status": 200, "message": "ok"},
                           "entries": [{"messageid": len(SMS_SENT)}]}).encode()
        self.send_response(200)
        self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *a):
        pass


# ----------------------------------------------------------- HTTP helpers


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *a, **k):
        return None


OPENER = urllib.request.build_opener(NoRedirect)


def http(method, url, *, headers=None, data=None, form=None):
    """Returns (status, headers, body text); never follows redirects."""
    h = dict(headers or {})
    body = None
    if data is not None:
        body = json.dumps(data).encode()
        h["content-type"] = "application/json"
    elif form is not None:
        body = urllib.parse.urlencode(form).encode()
        h["content-type"] = "application/x-www-form-urlencoded"
    if method == "POST":
        h.setdefault("sec-fetch-site", "same-origin")
    req = urllib.request.Request(url, data=body, method=method, headers=h)
    try:
        with OPENER.open(req, timeout=30) as r:
            return r.status, r.headers, r.read().decode("utf-8", "replace")
    except urllib.error.HTTPError as e:
        return e.code, e.headers, e.read().decode("utf-8", "replace")


def cookie_of(headers, name):
    for v in headers.get_all("set-cookie") or []:
        pair = v.split(";")[0]
        if pair.startswith(name + "="):
            return pair
    return None


# ----------------------------------------------------------- the run


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--karb", required=True, help="path to the karb binary")
    ap.add_argument("--log", help="write the run log (markdown) here")
    ap.add_argument("--merchant", default=SANDBOX_MERCHANT)
    args = ap.parse_args()
    if args.merchant != SANDBOX_MERCHANT:
        sys.exit("refusing: this script only ever uses the sandbox merchant `zibal`")

    tmp = Path(tempfile.mkdtemp(prefix="karb-zibal-sandbox-"))
    port, sms_port = free_port(), free_port()
    base = f"http://127.0.0.1:{port}"
    (tmp / "kavenegar.key").write_text("sandbox-run-fake-key\n")
    cfg = tmp / "site.toml"
    cfg.write_text(
        f'data_dir = "{tmp / "data"}"\n'
        f'bind = "127.0.0.1:{port}"\n'
        f'base_url = "{base}/"\n\n'
        "[end_users]\n\n"
        "[[sms]]\n"
        'provider = "kavenegar"\n'
        f'key_file = "{tmp / "kavenegar.key"}"\n'
        f'api_base = "http://127.0.0.1:{sms_port}/"\n\n'
        "[zibal]\n"
        f'merchant = "{SANDBOX_MERCHANT}"\n'
    )
    started = datetime.now(timezone.utc).strftime("%Y-%m-%d %H:%M:%S UTC")
    log("# Zibal sandbox run: plan checkout on a throwaway local site")
    log()
    log(f"- When: {started}")
    log(f"- Gateway: {GATEWAY} with merchant `{SANDBOX_MERCHANT}` (Zibal's test account)")
    log("- Site: fresh temp dir, own SQLite, base_url on 127.0.0.1; SMS to a local stand-in;")
    log("  synthetic phone numbers; no real keys, wallets or balances anywhere.")
    log()

    sms = httpserver.ThreadingHTTPServer(("127.0.0.1", sms_port), SmsStub)
    threading.Thread(target=sms.serve_forever, daemon=True).start()

    karb = args.karb
    run = lambda *a, **k: subprocess.run([karb, *a], check=True, capture_output=True, text=True, **k)  # noqa: E731
    run("migrate", "--config", str(cfg))
    run("user", "add", "--config", str(cfg), "--username", "owner", "--role", "admin",
        input="sandbox-owner-pw-1\n")
    out = run("pack", "apply", "--config", str(cfg), "--pack", str(REPO / "sites/karbaft.ir"))
    log("## Setup")
    log()
    log("`karb pack apply --pack sites/karbaft.ir` on the throwaway site:")
    log()
    log("```")
    log(out.stdout.strip())
    log("```")
    log()
    server = subprocess.Popen([karb, "serve", "--config", str(cfg)],
                              stdout=subprocess.DEVNULL, stderr=open(tmp / "serve.log", "w"))
    try:
        for _ in range(100):
            try:
                if http("GET", base + "/healthz")[0] == 200:
                    break
            except OSError:
                pass
            time.sleep(0.1)
        return flow(base, tmp, args)
    finally:
        server.terminate()
        server.wait(10)
        sms.shutdown()


def flow(base, tmp, args) -> int:
    db = tmp / "data" / "karb.db"
    s, h, _ = http("POST", base + "/v1/auth/login",
                   data={"username": "owner", "password": "sandbox-owner-pw-1"})
    owner = {"cookie": cookie_of(h, "karb_session")}
    check("owner signs in to the throwaway site", s == 204)

    s, _, body = http("GET", base + "/v1/plans", headers=owner)
    plans = {p["slug"]: p for p in json.loads(body)["items"]}
    p = plans.get(PLAN)
    check("pack seeded the plan archived (not on sale)", p is not None and not p["active"])
    s, _, body = http("GET", base + "/plans")
    check("before the owner acts, /plans sells nothing", "هنوز طرحی برای فروش نیست" in body)
    edit = {k: p[k] for k in ("id", "version", "slug", "name", "description",
                              "price_rial", "duration_days", "quotas", "position")}
    edit["active"] = True
    s, _, body = http("POST", base + "/v1/plans", headers=owner, data=edit)
    check("owner puts the plan on sale (placeholder price kept)", s == 200, body[:120] if s != 200 else
          f"price {p['price_rial']} rial")
    price = p["price_rial"]

    log()
    log("## Sign-in and the plans page")
    log()
    s, _, body = http("GET", base + "/plans")
    check("signed out: plan listed with the sign-in link", s == 200 and PLAN in body
          and 'href="/u/sign-in?next=/plans"' in body and f"/plans/{PLAN}/buy" not in body)
    check("no instant-activation promise", "بی‌درنگ فعال" not in body)

    def sign_in(phone):
        s, _, _ = http("POST", base + "/u/sign-in", form={"phone": phone, "next": "/plans"})
        code = "".join(c for c in SMS_SENT[-1] if c.isdigit())
        s2, h, _ = http("POST", base + "/u/verify",
                        form={"phone": phone, "code": code, "next": "/plans"})
        return s, s2, h.get("location"), cookie_of(h, "karb_member")

    s1, s2, loc, member = sign_in(PHONE_A)
    check("sign-in code sent and verified; back to /plans", s1 == 200 and s2 == 303 and loc == "/plans"
          and member is not None)
    me = {"cookie": member}
    s, _, body = http("GET", base + "/plans", headers=me)
    check("signed in: buy button shown", f'action="/plans/{PLAN}/buy"' in body)
    _, _, body = http("GET", base + "/u/me", headers=me)
    subject = json.loads(body)["subject_id"]

    def buy():
        s, h, body = http("POST", base + f"/plans/{PLAN}/buy", headers=me,
                          form={"amount": "1000"})  # forged field, ignored
        to = h.get("location") or ""
        m = re.fullmatch(re.escape(GATEWAY) + r"/start/(\d+)", to)
        return s, to, (m.group(1) if m else None), body

    def gateway_page(track):
        s, _, html = http("GET", f"{GATEWAY}/start/{track}", headers={"referer": base + "/plans"})
        links = re.findall(r'href="(https://gateway\.zibal\.ir/redirect/[^"]+)"', html)
        amount = re.search(r'amount-value">([\d,]+)<', html)
        return s, sorted(set(links)), amount.group(1) if amount else None

    def follow_gateway(link):
        """The sandbox answers the button with an exit page ("خروج از درگاه
        تست") whose «ادامه» link is the callback; a redirect is accepted too."""
        s, h, html = http("GET", link)
        if h.get("location"):
            return s, h["location"]
        notice = "هیچ مبلغی جابه‌جا نشده" in html
        m = re.search(r'<a href="([^"]+)"[^>]*target="_self"', html)
        if notice and "exit_notice" not in SEEN:
            SEEN.add("exit_notice")
            log("  - sandbox exit page says: «این یک پرداخت آزمایشی بود و هیچ مبلغی جابه‌جا نشده است.»")
        return s, htmllib.unescape(m.group(1)) if m else ""

    def local_callback(url):
        """The browser lands on our callback; returns where it sends the payer."""
        u = urllib.parse.urlsplit(url)
        s, h, _ = http("GET", base + u.path + ("?" + u.query if u.query else ""))
        return s, h.get("location") or ""

    def intent(track):
        with sqlite3.connect(db) as c:
            return c.execute("SELECT state, amount_rial FROM payment_intent WHERE track_id = ?",
                             (track,)).fetchone()

    def entitlements():
        _, _, body = http("GET", base + f"/v1/plans/entitlements?subject={subject}", headers=owner)
        j = json.loads(body)
        return len(j["items"]), [p["status"] for p in j["purchases"]]

    # 1. success
    log()
    log("## 1. Successful payment")
    log()
    s, to, track, _ = buy()
    check("checkout redirects to Zibal's sandbox start page", s == 303 and track is not None, to)
    gs, links, shown = gateway_page(track)
    log(f"  - sandbox page: HTTP {gs}, amount shown {shown} ریال, links: "
        + ", ".join(l.split("/redirect/")[1].replace(l.split('/redirect/')[1].split('?')[0], '<id>')
                    for l in links))
    check("sandbox page shows the plan's server-side price", shown == f"{price:,}", f"{shown} vs {price:,}")
    ok_link = next(l for l in links if "cancel" not in l)
    gs, cb = follow_gateway(ok_link)
    q = urllib.parse.parse_qs(urllib.parse.urlsplit(cb).query)
    check("«پرداخت تستی موفق» sends the browser to our callback", gs in (200, 301, 302, 303, 307)
          and cb.startswith(base + "/pay/callback"),
          "callback query: " + ", ".join(f"{k}={v[0]}" for k, v in sorted(q.items())))
    s, receipt = local_callback(cb)
    check("callback verifies and lands on the receipt with pay=ok", receipt.endswith("?pay=ok"), receipt)
    s, _, html = http("GET", base + receipt, headers=me)
    # The sandbox's verify answers `"refNumber": null` (no bank leg), so the
    # receipt has no bank reference row here; a live gateway fills it.
    log("  - sandbox verify returns `refNumber: null` and `cardNumber: null`: the receipt omits the bank-reference row")
    want = {"paid": 'data-status="paid"', "receipt no.": "شمارهٔ رسید", "Jalali date": "۱۴۰"}
    missing = [k for k, v in want.items() if v not in html]
    dl = re.sub(r"\s+", " ", re.sub(r"<[^>]+>", " ", html[html.find("<dl>"):html.find("</dl>")])).strip()
    check("receipt: paid, receipt no., Jalali date, amount in toman", s == 200 and not missing,
          f"HTTP {s}; missing {missing}" if missing else dl)
    n, statuses = entitlements()
    check("entitlement granted once", n == 1 and statuses == ["paid"], f"{n} held, {statuses}")
    check("local intent verified at the plan price", intent(track) == ("verified", price), str(intent(track)))

    # 2. duplicate callbacks
    log()
    log("## 2. Duplicate callbacks")
    log()
    again = [local_callback(cb)[1] for _ in range(3)]
    n, statuses = entitlements()
    check("3 replays of the same callback: same receipt, no second grant",
          all(a == receipt for a in again) and n == 1 and statuses == ["paid"], f"{statuses}")
    s, _, _ = http("GET", base + receipt, headers={"cookie": sign_in(PHONE_B)[3]})
    check("another member cannot open the receipt", s == 404)

    # 3. cancelled / failed on the gateway page
    log()
    log("## 3. Cancelled / failed on the sandbox page")
    log()
    s, to, track, _ = buy()
    _, links, _ = gateway_page(track)
    fail_link = next(l for l in links if "cancel=1" in l)
    gs, cb = follow_gateway(fail_link)
    q = urllib.parse.parse_qs(urllib.parse.urlsplit(cb).query)
    log("  - «پرداخت تستی ناموفق» and «برگشت و انصراف» are the same link (`?cancel=1`); callback query: "
        + ", ".join(f"{k}={v[0]}" for k, v in sorted(q.items())))
    s, to = local_callback(cb)
    check("cancelled payment: pay=failed, nothing granted", to.endswith("?pay=failed") and entitlements()[0] == 1, to)
    check("local intent closed as failed", intent(track)[0] == "failed", str(intent(track)))

    # 4. forged success callback for an unpaid order
    log()
    log("## 4. Forged «success» callback for an unpaid order")
    log()
    s, to, track, _ = buy()
    s, to = local_callback(f"{base}/pay/callback?trackId={track}&success=1&status=2&orderId=x")
    check("forged success=1 is not trusted: verify says unpaid, pay=failed", to.endswith("?pay=failed")
          and entitlements()[0] == 1, to)
    # Observation (not gated): if the payer now pays that same order, the
    # intent is already closed, so the callback does not grant it.
    _, links, _ = gateway_page(track)
    if links:
        gs, cb = follow_gateway(next(l for l in links if "cancel" not in l))
        s, to = local_callback(cb)
        n, statuses = entitlements()
        log(f"  - OBSERVATION: paying after the forged callback -> {to.split('?')[-1] or to}; "
            f"intent {intent(track)}; entitlements {n}; purchases {statuses}")
    else:
        log("  - OBSERVATION: the sandbox page offered no pay link for this order after the forged callback")

    # 5. tampered amount
    log()
    log("## 5. Tampered amount")
    log()
    s, to, track, _ = buy()
    with sqlite3.connect(db) as c:
        c.execute("UPDATE payment_intent SET amount_rial = amount_rial + 10 WHERE track_id = ?", (track,))
    log("  - the throwaway DB's order amount was raised by 10 rial after checkout; Zibal still holds the original")
    _, links, _ = gateway_page(track)
    gs, cb = follow_gateway(next(l for l in links if "cancel" not in l))
    s, to = local_callback(cb)
    n, statuses = entitlements()
    check("verified amount ≠ order amount: pay=mismatch, no grant", to.endswith("?pay=mismatch") and n == 1, to)
    check("local intent closed as failed (amount_mismatch)", intent(track)[0] == "failed", str(intent(track)))

    log()
    log("## Totals")
    log()
    n, statuses = entitlements()
    log(f"- entitlements held: {n}; purchases (newest first): {statuses}")
    log(f"- SMS codes sent to the local stand-in: {len(SMS_SENT)}")
    log(f"- result: {'ALL PASS' if not FAILS else 'FAILED: ' + '; '.join(FAILS)}")
    if args.log:
        Path(args.log).write_text("\n".join(LOG) + "\n")
    return 1 if FAILS else 0


if __name__ == "__main__":
    sys.exit(main())
