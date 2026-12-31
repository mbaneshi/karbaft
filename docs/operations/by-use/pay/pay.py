#!/usr/bin/env python3
"""Payments by use: a wallet's charge and a plan's purchase, on two programs, every answer and every row compared.

    scripts/by-use <old> <new> --config=docs/operations/by-use/pay/site.toml --features=leads,shop,studio,cad \\
        --dashboard=none -- python3 docs/operations/by-use/pay/pay.py

The gateway is a stand-in on this machine that speaks as Zibal does; no key, no address outside, no money. All
data is invented. Ids, times and track numbers are named in the order they are first seen; lengths of time are
written in days. Exit 0: no difference.
"""
import collections, concurrent.futures, difflib, http.server, json, os, re, sqlite3, sys, threading, time
from pathlib import Path
for there in (Path(__file__).resolve().parent.parent / "files",): sys.path.insert(0, str(there))
from files import Side, owner, customer


class Gateway(http.server.BaseHTTPRequestHandler):
    """Zibal's four calls. `mode` is how it behaves now; `orders` what it knows."""
    orders, next, mode, calls, slow = {}, 710000001, "", [], 0
    def do_POST(self):
        g, asked = Gateway, json.loads(self.rfile.read(int(self.headers["content-length"])))
        what = self.path.rsplit("/", 1)[1]
        g.calls.append((what, asked.get("trackId"), {k: v for k, v in asked.items() if k not in ("trackId",)}))
        o = g.orders.get(asked.get("trackId"), {})
        mode = g.mode or o.get("mode", "")
        if mode == "hang": return time.sleep(3.5)  # it takes no number: by then the caller has gone on
        if mode.isdigit() and len(mode) == 3 and mode[0] in "45": return self.send(int(mode), b"{}")
        if mode == "garbage": return self.send(200, b"<html>not json")
        if mode == "no result": return self.send(200, b"{}")
        if mode.startswith("result "): return self.send(200, json.dumps({"result": int(mode[7:])}).encode())
        if what == "request":
            t = g.next; g.next += 1
            g.orders[t] = {"amount": asked["amount"], "orderId": asked["orderId"], "status": -1}
            return self.send(200, json.dumps({"result": 100, "trackId": t}).encode())
        if not o: return self.send(200, b'{"result": 203}')
        if g.slow: time.sleep(g.slow)
        body = {"result": 100, "amount": o["amount"], "orderId": o["orderId"], "refNumber": o.get("refNumber", 900000 + asked["trackId"] % 1000000), "cardNumber": "621986******1234", "status": o["status"]}
        body.update(o.get("lie", {}))
        body = {k: v for k, v in body.items() if v is not None}
        if what == "verify":
            if o["status"] == 1: body["result"] = 201
            elif o["status"] != 2: body = {"result": 202}
            else: o["status"] = 1
            if body["result"] == 201 and o.get("short 201"): body = {"result": 201}
        self.send(200, json.dumps(body).encode())
    def send(self, status, body):
        try: self.send_response(status); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(body))); self.end_headers(); self.wfile.write(body)
        except (BrokenPipeError, ConnectionResetError): pass
    def log_message(self, *a): pass


class Pay(Side):
    ip, read = 0, 0
    def mask(self, text):
        text = re.sub(r"\b7[12](\d{7})\b", lambda m: f"<TRACK{int(m.group(1))}>", text)  # no amount looks like one
        return super().mask(text)
    def ask(self, what, method, path, *a, **k):
        # Each send from an address of its own: the limit of checkouts is asked for by itself.
        Pay.ip += 1
        k["heads"] = list(k.get("heads", [])) + ([] if any(h == "x-forwarded-for" for h, _ in k.get("heads", [])) else [("x-forwarded-for", f"10.{Pay.ip >> 16 & 255}.{Pay.ip >> 8 & 255}.{Pay.ip & 255}")])
        return super().ask(what, method, path, *a, **k)
    def asked(self):
        """What the gateway was asked since the last time."""
        calls, Gateway.calls[:] = list(Gateway.calls), []
        self.say("  the gateway was asked:", *(f"{w} {t or ''} {json.dumps(b, sort_keys=True)};" for w, t, b in calls) if calls else ("nothing",))
    def standing(self, what):
        """Everything money left behind."""
        c = sqlite3.connect(f"file:{self.data / 'karb.db'}?mode=ro", uri=True)
        q = lambda sql: c.execute(sql).fetchall()
        for table, order in (("wallet", "id"), ("ledger_entry", "id"), ("wallet_hold", "id"), ("payment_intent", "at, rowid"), ("plan", "created_at, rowid"), ("plan_purchase", "at, rowid"), ("entitlement", "rowid"), ("site_entitlement", "rowid"), ("outbox", "rowid")):
            rows = q(f"SELECT * FROM {table} ORDER BY {order}"); self.say(f"[{what}] {table}: {len(rows)}")
            for r in rows: self.say("   ", r)
        self.say(f"[{what}] days of each plan held, and from the payment to its start:", q("SELECT p.receipt_no, round(julianday(e.expires_at) - julianday(e.starts_at), 4), round(julianday(e.starts_at) - julianday(p.paid_at), 2), e.revoked_at IS NULL FROM entitlement e JOIN plan_purchase p ON p.id = e.purchase_id ORDER BY p.receipt_no"))
        self.say(f"[{what}] days of each feature held:", q("SELECT feature, source, round(julianday(expires_at) - julianday(starts_at), 4) FROM site_entitlement ORDER BY rowid"))
        for r in q("SELECT event, coalesce(command, ''), coalesce(actor, ''), coalesce(actor_kind, ''), entity_type, entity_id, before, after FROM event_log WHERE seq > %d AND (entity_type IN ('payment_intent', 'plan', 'plan_purchase', 'entitlement', 'wallet', 'ledger_entry', 'module') OR event LIKE 'wallet%%') ORDER BY seq" % self.read): self.say(f"[{what}] event", r)
        self.say(f"[{what}] the books agree:", q("""SELECT
            (SELECT balance_rial FROM wallet) = (SELECT sum(CASE kind WHEN 'topup' THEN amount_rial WHEN 'capture' THEN -amount_rial ELSE 0 END) FROM ledger_entry),
            (SELECT count(*) FROM ledger_entry WHERE kind = 'topup') = (SELECT count(*) FROM payment_intent WHERE purpose = 'topup' AND state = 'verified'),
            (SELECT count(*) FROM entitlement) = (SELECT count(*) FROM payment_intent WHERE purpose = 'purchase' AND state = 'verified'),
            (SELECT count(*) FROM plan_purchase WHERE paid_at IS NOT NULL) = (SELECT count(*) FROM entitlement)"""))
        self.read = q("SELECT max(seq) FROM event_log")[0][0]  # each event is written once
        c.close()
        for p in ("/v1/wallet", "/v1/wallet/ledger?limit=200", "/v1/plans", "/v1/plans/purchases?limit=200", "/v1/plans/purchases?paid=1&limit=200"): self.ask(what, "GET", p, who=self.boss)


def walk(s):
    say, g = lambda t: s.say(f"##### {t}"), Gateway
    s.boss, s.writer = owner(s, "owner", "admin"), owner(s, "writer", "writer")
    boss = s.boss
    (one, a), (two, b), (three, c) = (customer(s, n) for n in (1, 2, 3))
    command = lambda name, js, who=boss: s.ask(name, "POST", f"/v1/commands/{name}", who=who, js=js)
    command("settings.update", {"group": "notify", "version": 0, "value": {"bale_chat_id": "777"}})
    command("modules.set_enabled", {"module": "shop", "enabled": True})

    def plan(slug, /, **js):
        """Saves a plan as it stands with these changes; returns it."""
        old = next((p for p in s.raw_json("/v1/plans") if p["slug"] == slug), None)
        base = {k: old[k] for k in ("id", "version", "slug", "name", "description", "price_rial", "duration_days", "quotas", "active", "position")} if old else {"slug": slug, "name": slug, "description": "", "price_rial": 1500000, "duration_days": 30, "quotas": {}, "active": True, "position": 1}
        return command("plans.save", {**base, **js})[1]
    s.raw_json = lambda path: json.loads(s.raw("GET", path, heads=[("cookie", boss)])[2])["items"]
    plan("basic", name="پایه", quotas={"seats": 3, "storage_bytes": 2000000000}); plan("yearly", name="سالانه", price_rial=12000000, duration_days=365)

    def charge(amount=500000, what="a charge"):
        s.ask(what, "POST", "/v1/wallet/topup", who=boss, js={"amount_rial": amount}); return g.next - 1
    def buy(who=a, slug="basic", what="buys"):
        s.ask(f"{what} {slug}", "POST", f"/plans/{slug}/buy", who=who); return g.next - 1
    def back(t, what="the payer comes back", who="", more=""):
        st, _, h = s.ask(what, "GET", f"/pay/callback?trackId={t}{more}", who=who)
        if h.get("location", "").startswith("/plans/"): s.ask("  the receipt", "GET", h["location"], who=who or a)
        return h.get("location", "")
    paid = lambda t: g.orders[t].update(status=2)
    both = (("charge", charge), ("plan", buy))

    say("paid, the same callback again and again")
    for name, begin in both:
        t = begin(); s.asked(); paid(t)
        for i in range(3): back(t, f"{name}, callback {i}"); s.asked()
        back(t, f"{name}, and it says it failed", more="&success=0&status=3"); s.asked()
        s.standing(name)
    say("not paid, whatever the address says; paid afterwards; cancelled")
    for name, begin in both:
        t = begin(); back(t, f"{name}, not paid", more="&success=1&status=2"); back(t, f"{name}, not paid, again"); paid(t); back(t, f"{name}, paid after all"); back(t, f"{name}, and again"); s.asked()
        t = begin(); g.orders[t]["status"] = 3; back(t, f"{name}, cancelled"); s.asked()
    say("eight at the same moment")
    for name, begin in both:
        t = begin(); paid(t); g.slow = .3
        with concurrent.futures.ThreadPoolExecutor(8) as pool: got = set(pool.map(lambda i: re.sub(r".*=", "", dict(s.raw("GET", f"/pay/callback?trackId={t}")[1])["location"]), range(8)))
        g.slow = 0; g.calls.clear()  # which of them asks first is chance
        s.say(f"{name}: all of them ok or pending: {got <= {'ok', 'pending'}}, one ok at least: {'ok' in got}"); back(t, f"{name}, afterwards"); s.standing(f"{name}, eight at once")
    say("two payments of one customer at the same moment, and two customers")
    for who in ((a, a), (a, b)):
        ts = [buy(w) for w in who]; [paid(t) for t in ts]; g.slow = .3
        with concurrent.futures.ThreadPoolExecutor(2) as pool: list(pool.map(lambda t: s.raw("GET", f"/pay/callback?trackId={t}"), ts))
        g.slow = 0; g.calls.clear()
        rows = s.db("SELECT receipt_no FROM plan_purchase WHERE paid_at IS NOT NULL ORDER BY receipt_no"); s.say("receipts:", rows)
        s.say("one customer's times, end to end:", s.db("SELECT subject_id, count(*), round(sum(julianday(expires_at) - julianday(starts_at)), 3), round(max(julianday(expires_at)) - min(julianday(starts_at)), 2) FROM entitlement GROUP BY subject_id ORDER BY subject_id"))
        # Which of the two came first is chance: what is written from here on does not hang on it.
        s.db("DELETE FROM entitlement WHERE purchase_id IN (SELECT id FROM plan_purchase WHERE receipt_no > ?)", rows[-3][0]); s.db("DELETE FROM plan_purchase WHERE receipt_no > ?", rows[-3][0])
        for t in ts: s.db("DELETE FROM payment_intent WHERE track_id = ?", str(t))
    s.read = s.db("SELECT max(seq) FROM event_log")[0][0]

    say("an unknown one")
    t = charge(); paid(t); s.asked()
    for q in ("trackId=424242", "trackId=", "trackId=%20", "", "success=1", "trackId=abc", "trackId=-1", "trackId=99999999999999999999", "trackId=1%27%20OR%201=1", f"trackid={t}", "Authority=424242", f"trackId=424242&trackId={t}", f"Authority={t}", f"trackId={t}%00"):
        s.ask("unknown", "GET", f"/pay/callback?{q}")
    for m in ("POST", "PUT", "HEAD"): s.ask(m, m, f"/pay/callback?trackId={t}")
    s.asked(); s.standing("unknown")

    say("the gateway silent, broken, refusing; then well again")
    for mode in ("hang", "500", "503", "401", "404", "garbage", "no result", "result 102", "result 115", "result 999"):
        for name, begin in both:
            t = begin(); paid(t); g.mode = mode; back(t, f"{name}, gateway: {mode}"); g.mode = ""; back(t, f"{name}, well again"); s.asked()
        g.mode = mode; charge(what=f"a charge begun, gateway: {mode}"); buy(what=f"begun, gateway: {mode}"); g.mode = ""; s.asked()
    for mode in ("result 105", "result 106", "result 113"): g.mode = mode; charge(what=f"a charge begun, gateway: {mode}"); buy(what=f"begun, gateway: {mode}"); g.mode = ""
    s.standing("after the silences")
    say("the gateway's answer does not fit")
    for lie in ({"amount": 1}, {"amount": 10**9}, {"amount": None}, {"amount": "500000"}, {"orderId": "another"}, {"orderId": None}, {"orderId": 7}, {"refNumber": None}, {"refNumber": "abc"}, {"cardNumber": None}):
        for name, begin in both:
            t = begin(); paid(t); g.orders[t]["lie"] = lie; back(t, f"{name}, {lie}"); g.orders[t]["lie"] = {}; back(t, f"{name}, {lie}, then right"); s.asked()
    for name, begin in both:
        for short in (False, True): t = begin(); g.orders[t].update({"status": 1, "short 201": short}); back(t, f"{name}, verified before, short {short}"); s.asked()
    s.standing("after the lies")

    say("how much, and who")
    for amount in (0, -1, 9999, 10000, 500000000, 500000001, 10.5, "10000", None, 2**63): s.ask(f"a charge of {amount}", "POST", "/v1/wallet/topup", who=boss, js={"amount_rial": amount})
    for who, name in (("", "nobody"), (a, "a customer"), (s.writer, "a writer")):
        s.ask(f"{name} charges", "POST", "/v1/wallet/topup", who=who, js={"amount_rial": 500000}); s.ask(f"{name} buys", "POST", "/plans/basic/buy", who=who); s.ask(f"{name} looks", "GET", "/v1/wallet", who=who); s.ask(f"{name} looks", "GET", "/v1/plans/purchases", who=who)
    for slug in ("none", "Basic", "", "basic/x"): s.ask("buys what is not there", "POST", f"/plans/{slug}/buy", who=a)
    s.ask("from another site", "POST", "/plans/basic/buy", who=a, heads=[("origin", "https://evil.example")]); s.ask("the list", "GET", "/plans", who=a); s.ask("the list, nobody", "GET", "/plans"); s.asked()
    say("too many purchases from one address")
    s.say([s.ask("one address", "POST", "/plans/basic/buy", who=b, heads=[("x-forwarded-for", "203.0.113.9")])[0] for _ in range(12)]); s.asked()

    say("it comes after the plan has changed")
    for what, js in (("dearer", {"price_rial": 9000000}), ("cheaper", {"price_rial": 20000}), ("shorter", {"duration_days": 1}), ("longer", {"duration_days": 700}), ("other limits", {"quotas": {"seats": 99}}), ("another name", {"name": "نام تازه"}), ("another address", {"slug": "basic-2"}), ("sold no more", {"active": False})):
        slug = "basic"; t = buy(c); paid(t); plan(slug, **js); s.asked(); back(t, f"paid, {what}", who=c); s.asked()
        slug = js.get("slug", slug); plan(slug, slug="basic", name="پایه", price_rial=1500000, duration_days=30, quotas={"seats": 3, "storage_bytes": 2000000000}, active=True)
    t, u = buy(c), buy(c, "yearly"); paid(u); back(u, "the later one first", who=c); paid(t); back(t, "then the earlier", who=c); t = buy(c); paid(t); back(t, "the same plan once more: it goes on", who=c)
    s.ask("what they hold", "GET", f"/v1/plans/entitlements?subject={three}", who=boss); s.ask("what they hold", "GET", f"/v1/plans/entitlements?subject_id={three}", who=boss)
    say("it comes after the account is gone")
    t = buy(b); paid(t); s.ask("erased", "POST", "/u/account/erase", b"confirm=yes", b, "application/x-www-form-urlencoded"); back(t, "paid by nobody any more", who=b); s.asked()
    s.standing("after the changes")

    say("given back")
    bought = [p for p in s.raw_json("/v1/plans/purchases?paid=1&limit=200") if p["subject_id"] == three]
    for n, amounts in enumerate(((1500000, 1), (700000, 800000), (1500001,), (0,), (-5,))):
        for m in amounts: s.ask(f"given back {m}", "POST", f"/v1/plans/purchases/{bought[n]['id']}/refund", who=boss, js={"amount_rial": m, "note": "به خواست خریدار"})
        s.ask("  its receipt", "GET", f"/plans/receipt/{bought[n]['id']}", who=c); s.ask("  its receipt, somebody else", "GET", f"/plans/receipt/{bought[n]['id']}", who=a)
    intent = s.db("SELECT i.track_id FROM payment_intent i JOIN plan_purchase p ON p.intent_id = i.id WHERE p.id = ?", bought[0]["id"])[0][0]; back(intent, "the callback once more after it was given back", who=c); s.ask("the writer gives back", "POST", f"/v1/plans/purchases/{bought[3]['id']}/refund", who=s.writer, js={"amount_rial": 1, "note": "x"}); s.asked()

    say("a feature paid from the wallet")
    pay = lambda **js: command("entitlement.purchase", {"feature": "module:shop", "unit": "30d", "amount_rial": 700000, **js})
    pay(amount_rial=1); pay(unit="365d"); pay(feature="module:none"); pay(); pay(); s.db("UPDATE site_entitlement SET starts_at = '2026-12-02T00:00:00.000Z', expires_at = strftime('%Y-%m-%dT00:00:00.000Z', 'now', '+2 days')"); pay()
    s.db("UPDATE site_entitlement SET expires_at = strftime('%Y-%m-%dT00:00:00.000Z', 'now', '+3 days')")
    with concurrent.futures.ThreadPoolExecutor(6) as pool: got = sorted(pool.map(lambda i: s.raw("POST", "/v1/commands/entitlement.purchase", json.dumps({"feature": "module:shop", "unit": "30d", "amount_rial": 700000}).encode(), [("cookie", boss), ("content-type", "application/json"), ("sec-fetch-site", "same-origin")])[0], range(6)))
    s.say("six at once:", got); s.ask("what is held", "GET", "/v1/commands/entitlement", who=boss)
    s.standing("the wallet spent")

    say("left open: the pass that asks the gateway by itself")
    s.left = {}
    for name, begin in both:
        for what, order in (("paid, nobody came back", {"status": 2}), ("never paid", {"status": -1}), ("cancelled", {"status": 3}), ("unknown to it", None), ("paid, another amount", {"status": 2, "lie": {"amount": 5}}), ("paid, silent once", {"status": 2, "mode": "500"}), ("said not paid, then paid", {"status": -1, "back": 1, "then": 2}), ("said not paid, waits", {"status": -1, "back": 1}), ("said not paid, a day old", {"status": -1, "back": 1, "old": 1, "then": 2})):
            t = begin(what=f"{name}: {what};") if begin is charge else begin(c, what=f"{name}: {what};")
            if order is None: del g.orders[t]
            else:
                g.orders[t].update({k: v for k, v in order.items() if k in ("status", "lie", "mode")})
                if order.get("back"): back(t, "comes back unpaid", who=c)
                if "then" in order: g.orders[t]["status"] = order["then"]
            s.left[t] = "-26 hours" if (order or {}).get("old") else "-20 minutes"
    s.asked()


def passes(sides):
    """The job runs every minute: what was left open is made old, for both at once."""
    for s in sides:
        for t, ago in s.left.items(): s.db("UPDATE payment_intent SET at = strftime('%Y-%m-%dT%H:%M:%f', at, ?) || 'Z' WHERE track_id = ?", ago, str(t))
    for what in ("the first pass", "the second pass"):
        time.sleep(68)
        for o in Gateway.orders.values(): o.pop("mode", None)
        calls, Gateway.calls[:] = list(Gateway.calls), []
        for n, s in enumerate(sides, 1): Gateway.calls[:] = sorted((c for c in calls if str(c[1]).startswith(f"7{n}")), key=lambda c: (c[0], c[1])); s.say(f"##### {what}"); s.asked(); s.standing(what)
    for s in sides:
        for t in s.left: s.ask("the payer comes back at last", "GET", f"/pay/callback?trackId={t}")
        s.standing("at the end")


def main():
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 18556), Gateway); threading.Thread(target=server.serve_forever, daemon=True).start()
    top, sides = Path(os.environ["RECORD"]).parent, [Pay("OLD"), Pay("NEW")]
    write = lambda: [(top / f"pay-{s.name.lower()}.log").write_text("\n".join(s.log) + "\n") for s in sides]
    try:
        for n, s in enumerate(sides, 1): Gateway.next, Pay.ip = 700000000 + n * 10000000 + 1, 0; walk(s)
        passes(sides)
    finally: write()
    logs = [s.log for s in sides]
    differ = [x for x in difflib.unified_diff(*logs, "old", "new", lineterm="", n=0) if not x.startswith(("---", "+++", "@@"))]
    print(f"{sides[0].count} and {sides[1].count} requests, {len(logs[0])} and {len(logs[1])} lines, {len(differ)} lines differ")
    for x in differ[:60]: print(x[:500])
    with open(os.environ["RECORD"], "a") as f: f.write(f"{sides[0].count} and {sides[1].count} requests, {len(logs[0])} and {len(logs[1])} lines written down, **{len(differ)} differ**.\n")
    return 1 if differ else 0


if __name__ == "__main__":
    sys.exit(main())
