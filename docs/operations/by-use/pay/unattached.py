#!/usr/bin/env python3
"""A payment comes back while nothing would take it: what it pays for is not attached, then it is.

    scripts/by-use <old> <new> --features=leads,shop,studio,cad --dashboard=none -- python3 docs/operations/by-use/pay/unattached.py

Both commits have to carry the change of `detach.py`: a site of karb always attaches both, so it cannot be asked
otherwise. Four sites of their own, one for each program and each thing left out. They are begun whole, then
started without it, then whole again. Exit 0: every rule below holds on the new program.
"""
import concurrent.futures, http.server, json, os, re, socket, sqlite3, subprocess, sys, threading, time
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent)); sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "files"))
import pay
from files import owner, customer

CASES = {"paid": {"status": 2}, "paid, eight at once": {"status": 2}, "not paid": {"status": -1}, "cancelled": {"status": 3}, "another amount": {"status": 2, "lie": {"amount": 5}}, "another order": {"status": 2, "lie": {"orderId": "another"}}, "nobody comes back": {"status": 2}}


class Site(pay.Side):
    def __init__(self, side, without):
        super().__init__(side); self.side, self.without = side, without
        top = Path(os.environ["RECORD"]).parent; self.top, whole = top, self.data
        self.data = top / f"{side.lower()}-without-{without}"; self.data.mkdir(); self.toml = top / f"{self.data.name}.toml"
        with socket.socket() as free: free.bind(("127.0.0.1", 0)); port = free.getsockname()[1]
        text = (top / f"{whole.name}.toml").read_text().replace(str(whole), str(self.data)).replace(self.host, f"127.0.0.1:{port}").replace('"invented"', f'"{self.data.name}"')
        assert self.data.name in text.split("[zibal]")[1]; self.toml.write_text(text); self.host, self.run = f"127.0.0.1:{port}", None
    def start(self, without=""):
        self.stop(); env = dict(os.environ, KARB_TRY_WITHOUT=without)
        self.run = subprocess.Popen([self.karb, "serve", "--config", self.toml], stdout=open(self.top / f"{self.data.name}.log", "a"), stderr=subprocess.STDOUT, env=env)
        for _ in range(200):
            try:
                if self.raw("GET", "/healthz")[0] == 200: return
            except OSError: time.sleep(.2)
        raise SystemExit(f"{self.data.name} does not answer")
    def stop(self):
        if self.run: self.run.terminate(); self.run.wait(30); self.run = None
    def begin(self, kind):
        if kind == "charge": st, r, _ = self.ask(kind, "POST", "/v1/wallet/topup", who=self.boss, js={"amount_rial": 500000}); to = r.get("redirect_url", "") if st == 200 else ""
        else: st, _, h = self.ask(kind, "POST", "/plans/basic/buy", who=self.buyer); to = h.get("location", "")
        return st, int(to.rsplit("/", 1)[1]) if "/start/" in to else None
    def back(self, t):
        st, heads, _ = self.raw("GET", f"/pay/callback?trackId={t}"); return re.sub(r".*(?:pay|topup)=", "", dict(heads).get("location", str(st)))
    def asked(self, t): return " ".join(w for w, n, _ in list(pay.Gateway.calls) if n == t).replace("inquiry", "looked").replace("verify", "VERIFY") or "-"
    def state(self, t): return self.db("SELECT state FROM payment_intent WHERE track_id = ?", str(t))[0][0]
    def given(self, kind, t):
        return self.db("SELECT count(*) FROM ledger_entry l JOIN payment_intent i ON l.ref = i.ref WHERE i.track_id = ?" if kind == "charge" else "SELECT count(*) FROM entitlement e JOIN plan_purchase p ON p.id = e.purchase_id JOIN payment_intent i ON i.id = p.intent_id WHERE i.track_id = ?", str(t))[0][0]


def forget(tracks): pay.Gateway.calls[:] = [c for c in pay.Gateway.calls if c[1] not in tracks]


def walk(s):
    out, g = {}, pay.Gateway
    s.start(); s.boss = owner(s, "owner", "admin"); _, s.buyer = customer(s, 1)
    s.ask("plan", "POST", "/v1/commands/plans.save", who=s.boss, js={"slug": "basic", "name": "پایه", "description": "", "price_rial": 1500000, "duration_days": 30, "quotas": {}, "active": True, "position": 1})
    tracks = {}
    for kind in ("charge", "plan"):
        for name, order in CASES.items(): _, t = s.begin(kind); tracks[kind, name] = t; g.orders[t].update(order)
    note = lambda stage, k, answer="": out.setdefault(k, []).append((stage, answer, s.asked(tracks[k]), s.state(tracks[k]), s.given(k[0], tracks[k])))
    def callbacks(stage):
        for k, t in tracks.items():
            if k[1] == "nobody comes back": continue
            forget([t])
            if "eight" in k[1]:
                with concurrent.futures.ThreadPoolExecutor(8) as pool: a = "/".join(sorted(set(pool.map(lambda _: s.back(t), range(8)))))
            else: a = f"{s.back(t)}, {s.back(t)}"
            note(stage, k, a)
    forget(tracks.values()); s.start(s.without); callbacks("without")
    for kind in ("charge", "plan"):
        n = len(s.db("SELECT 1 FROM payment_intent")); st, t = s.begin(kind); out[kind, "begun meanwhile"] = [("without", f"answers {st}", "asked for a page" if t else "-", f"{len(s.db('SELECT 1 FROM payment_intent')) - n} written", 0)]
    s.db("UPDATE payment_intent SET at = strftime('%Y-%m-%dT%H:%M:%f', at, '-20 minutes') || 'Z'"); forget(tracks.values()); time.sleep(68)
    for k in tracks: note("the pass, without", k)
    s.start(); callbacks("whole again")
    forget(tracks.values()); time.sleep(68)
    for k in tracks: note("the pass, whole", k)
    out["books"] = s.db("""SELECT (SELECT balance_rial FROM wallet), (SELECT sum(amount_rial) FROM ledger_entry), (SELECT count(*) FROM entitlement), (SELECT count(*) FROM payment_intent WHERE state = 'verified' AND purpose = 'purchase'), (SELECT round(sum(julianday(expires_at) - julianday(starts_at)), 3) FROM entitlement)""")[0]
    s.stop(); return out


def rules(s, out):
    """What has to hold; each a line said."""
    kind = {"purchases": "plan", "wallet": "charge"}[s.without]; other = {"plan": "charge", "charge": "plan"}[kind]
    of = lambda k, n: {stage: rest for stage, *rest in out[k, n]}
    yield "left out: the gateway is not asked to verify", all("VERIFY" not in of(kind, n)["without"][1] for n in CASES if n != "nobody comes back")
    yield "left out: the pass does not ask it to verify either", all("VERIFY" not in of(kind, n)["the pass, without"][1] for n in CASES)
    yield "left out: a paid one stays open", all(r[2] == "redirected" for n in ("paid", "paid, eight at once", "nobody comes back") for st, r in of(kind, n).items() if "without" in st)
    yield "left out: nothing is given", all(r[3] == 0 for n in CASES for st, r in of(kind, n).items() if "without" in st)
    yield "left out: none is begun", out[kind, "begun meanwhile"][0][3] == "0 written"
    yield "whole again: each paid one settled and given once", all(of(kind, n)["the pass, whole"][2:] == ["verified", 1] for n in ("paid", "paid, eight at once", "nobody comes back"))
    yield "whole again: nothing else given", all(of(kind, n)["the pass, whole"][3] == 0 for n in ("not paid", "cancelled", "another amount", "another order"))
    yield "the other kind goes on as ever", all(of(other, n)["without"][2:] == ["verified", 1] for n in ("paid", "paid, eight at once"))
    b = out["books"]; yield "the books agree", b[0] == b[1] == 1500000 and b[2] == b[3] == 3 and b[4] == 90


def main():
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 18556), pay.Gateway); threading.Thread(target=server.serve_forever, daemon=True).start()
    sites, bad, lines = [Site(side, w) for side in ("OLD", "NEW") for w in ("purchases", "wallet")], 0, []
    try:
        with concurrent.futures.ThreadPoolExecutor(4) as pool: outs = list(pool.map(walk, sites))
    finally: [s.stop() for s in sites]
    for s, out in zip(sites, outs):
        lines.append(f"\n## {s.side.lower()}, without {s.without}\n\n| | when | the callback says | the gateway was asked | the payment | given |\n|---|---|---|---|---|---|")
        lines += [f"| {k[0]}: {k[1]} | {' | '.join(map(str, row))} |" for k, rows in out.items() if k != "books" for row in rows]
        lines.append(f"\nBalance, ledger, plans held, purchases paid, days: {out['books']}\n")
        for what, holds in rules(s, out): lines.append(f"- {'holds' if holds else '**DOES NOT HOLD**'}: {what}"); bad += s.side == "NEW" and not holds; print(s.side, s.without, "|", "holds" if holds else "DOES NOT HOLD", "|", what)
    with open(os.environ["RECORD"], "a") as f: f.write("\n".join(lines) + "\n")
    print(f"{bad} rules do not hold on the new program"); return 1 if bad else 0


if __name__ == "__main__": sys.exit(main())
