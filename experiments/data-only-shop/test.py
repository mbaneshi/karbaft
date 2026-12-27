#!/usr/bin/env python3
"""The ten tests of REQUIREMENTS.md against a throwaway site. Invented data only.
usage: test.py <karb binary> <work dir>   (browser part: browser.cjs, needs playwright)
Each `saw()` asserts what the site really does: a change in behaviour fails the run."""
import atexit, concurrent.futures as cf, http.cookiejar, json, os, secrets, shutil, sqlite3, subprocess, sys, time, urllib.error, urllib.request
B, W = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2])
HERE = os.path.dirname(os.path.abspath(__file__))
shutil.rmtree(W, ignore_errors=True); os.makedirs(W)
APP = f"{HERE}/shop.json"
procs = []
atexit.register(lambda: [p.kill() for p in procs if p.poll() is None])

class Site:
    def __init__(self, name, port, extra="", app=APP):
        self.dir = f"{W}/{name}"; os.makedirs(self.dir)
        self.cfg = f"{self.dir}/site.toml"; self.base = f"http://127.0.0.1:{port}"
        open(self.cfg, "w").write(f'data_dir = "{self.dir}/data"\nbind = "127.0.0.1:{port}"\nbase_url = "{self.base}/"\n{extra}')
        self.env = dict(os.environ, KARB_DATA_APP=app)
        self.pw = {}
        self.add("owner", "admin")
        p = subprocess.Popen([B, "serve", "--config", self.cfg], env=self.env, stdout=open(f"{self.dir}/serve.log", "a"), stderr=subprocess.STDOUT)
        procs.append(p)
        for _ in range(100):
            time.sleep(0.1)
            try: urllib.request.urlopen(self.base + "/healthz", timeout=1); break
            except Exception:
                if p.poll() is not None: sys.exit("start failed: " + open(f"{self.dir}/serve.log").read()[-1500:])
        self.proc = p
    def add(self, user, role):
        self.pw[user] = secrets.token_urlsafe(18)
        r = subprocess.run([B, "user", "add", "--config", self.cfg, "--username", user, "--role", role],
                           input=self.pw[user] + "\n", text=True, capture_output=True, env=self.env)
        assert r.returncode == 0, ("user add", role, r.stderr[-300:])
    def client(self, user):
        op = urllib.request.build_opener(urllib.request.HTTPCookieProcessor(http.cookiejar.CookieJar()))
        def call(method, path, body=None):
            req = urllib.request.Request(self.base + path, method=method, data=None if body is None else json.dumps(body).encode(),
                                         headers={"content-type": "application/json", "origin": self.base})
            try:
                with op.open(req) as r: return r.status, json.loads(r.read() or "null")
            except urllib.error.HTTPError as e: return e.code, e.read().decode()[:400]
        s, _ = call("POST", "/v1/auth/login", {"username": user, "password": self.pw[user]})
        assert s < 300, ("login", user, s)
        return call
    def db(self, q, *a): return sqlite3.connect(f"{self.dir}/data/karb.db").execute(q, a).fetchall()

def saw(req, what, ok, detail=""):
    print(f"R{req} {'ok ' if ok else 'BAD'} {what}" + (f"  [{detail}]" if detail else ""))
    if not ok: sys.exit(f"R{req}: behaviour differs from what REQUIREMENTS answers rest on")

a = Site("a", 18981)
o = a.client("owner")
def new(type_, **data):
    return o("POST", f"/v1/entities/{type_}", {"data": data})
def made(type_, **data):
    s, r = new(type_, **data); assert s < 300, (type_, s, r); return r["id"]
def get(type_, i):
    return o("GET", f"/v1/entities/{type_}/{i}")[1]
def put(c, type_, i, data, version):
    return c("PUT", f"/v1/entities/{type_}/{i}", {"data": data, "version": version})
def qty(i): return get("stock", i)["data"]["qty"]
def set_qty(i, n, **more):
    r = get("stock", i); return put(o, "stock", i, dict(r["data"], qty=n, **more), r["version"])
TODAY = "2026-12-28"

art = made("article", name="پیچ نمونه", price=25000, min_qty=5)
shelf = made("place", name="انبار نمونه")
st = made("stock", article=art, place=shelf, qty=10)

# 1 stock per article and place
saw(1, "a row per article and place, kept and read back", qty(st) == 10)
s, _ = new("stock", article="no-such-article", place="nowhere", qty=1)
saw(1, "a row for an article and place that do not exist is ACCEPTED", s < 300, s)
s, _ = new("stock", article=art, place=shelf, qty=99)
saw(1, "a second row for the same pair is ACCEPTED", s < 300, s)

# 2 a sale lowers stock
made("sale", article=art, place=shelf, qty=3, on=TODAY)
saw(2, "recording a sale of 3 leaves the stock row unchanged", qty(st) == 10, qty(st))

# 3 never below zero, two at once
s, _ = set_qty(st, -1); saw(3, "a change to -1 is refused", s == 422 and qty(st) == 10, s)
rounds, both, neg = 40, 0, 0
two = [a.client("owner"), a.client("owner")]
with cf.ThreadPoolExecutor(2) as ex:
    for _ in range(rounds):
        set_qty(st, 1)
        r = get("stock", st)
        got = list(ex.map(lambda c: put(c, "stock", st, dict(r["data"], qty=r["data"]["qty"] - 1), r["version"])[0], two))
        both += sum(x < 300 for x in got) != 1
        neg += qty(st) != 0
saw(3, f"{rounds} rounds, two writes from one reading: exactly one succeeds each time", both == 0 and neg == 0, f"wrong rounds {both}, wrong counts {neg}")
# many sellers, each rereading and retrying, until the shelf is empty
set_qty(st, 30)
def seller(c):
    sold = 0
    while True:
        r = c("GET", f"/v1/entities/stock/{st}")[1]
        if r["data"]["qty"] == 0: return sold
        s, _ = put(c, "stock", st, dict(r["data"], qty=r["data"]["qty"] - 1), r["version"])
        sold += s < 300
cs = [a.client("owner") for _ in range(4)]
with cf.ThreadPoolExecutor(4) as ex: total = sum(ex.map(seller, cs))
saw(3, "4 sellers with retry sell exactly the 30 that were there", total == 30 and qty(st) == 0, total)
n0 = a.db("select count(*) from shopdata_sale")[0][0]
made("sale", article=art, place=shelf, qty=2, on=TODAY)
s, _ = set_qty(st, -2)
saw(3, "stock refused, but the sale record of it STAYS (two writes, not one)", s == 422 and a.db("select count(*) from shopdata_sale")[0][0] == n0 + 1)

# 4 a purchase raises stock
made("purchase", article=art, place=shelf, qty=5, on=TODAY)
saw(4, "recording a purchase of 5 leaves the stock row unchanged", qty(st) == 0, qty(st))

# 5 price in the site's currency
saw(5, "price stored as a whole number", get("article", art)["data"]["price"] == 25000)
s1, _ = new("article", name="x", price=2.5, min_qty=0); s2, _ = new("article", name="x", price=-1, min_qty=0)
saw(5, "a fraction and a negative price are refused", s1 == 422 and s2 == 422, f"{s1} {s2}")
r = subprocess.run([B, "serve", "--config", f"{W}/aed.toml"], capture_output=True, text=True, timeout=20) if open(f"{W}/aed.toml", "w").write(
    f'data_dir = "{W}/aed"\nbind = "127.0.0.1:18983"\nbase_url = "http://127.0.0.1:18983/"\ncurrency = "AED"\n') else None
saw(5, "no site can be set to another currency yet", r.returncode != 0 and 'takes "IRR" only' in r.stderr + r.stdout)

# 6 a return
sale = made("sale", article=art, place=shelf, qty=2, on=TODAY)
set_qty(st, 4)
s, _ = new("goods_return", sale=sale, qty=100, on=TODAY)
saw(6, "a return of 100 on a sale of 2 is ACCEPTED and the stock does not move", s < 300 and qty(st) == 4, s)
s, _ = new("goods_return", sale="no-such-sale", qty=1, on=TODAY)
saw(6, "a return of a sale that does not exist is ACCEPTED", s < 300, s)

# 7 low stock
tables = [t for (t,) in a.db("select name from sqlite_master where type='table'") if t in ("outbox", "jobs", "job", "inbox_item", "notification", "notifications")]
before = {t: a.db(f"select count(*) from {t}")[0][0] for t in tables}
set_qty(st, 1)
after = {t: a.db(f"select count(*) from {t}")[0][0] for t in tables}
saw(7, "falling under the article's minimum queues nothing for anyone", before == after, f"{before}")
every = o("GET", "/v1/entities/stock?limit=100")[1]
some = o("GET", "/v1/entities/stock?limit=100&qty_max=5&sort=qty")[1]
rows = lambda x: [i["id"] for i in x["items"]]
saw(7, "the list cannot be filtered or ordered by quantity (both ignored)", rows(every) == rows(some), len(rows(every)))

# 8 who may correct, and the trace
a.add("seller", "secretary"); sec = a.client("seller")
r = get("stock", st)
s, _ = put(sec, "stock", st, dict(r["data"], qty=50), r["version"])
saw(8, "a seller's account may not change a count (nor record a sale)", s == 403 and sec("POST", "/v1/entities/sale", {"data": {"article": art, "place": shelf, "qty": 1, "on": TODAY}})[0] == 403, s)
cmds = o("GET", "/v1/commands")[1]
names = [c["name"] for c in (cmds if isinstance(cmds, list) else cmds.get("commands", cmds.get("items", [])))]
role = [n for n in names if "role" in n]
print("R8     commands about roles:", role)
s, _ = set_qty(st, 7)
saw(8, "a correction without a reason is ACCEPTED", s < 300, s)
cols = [c[1] for c in a.db("pragma table_info(event_log)")]
ev = dict(zip(cols, a.db("select * from event_log where entity_id=? and event='stock.updated' order by rowid desc limit 1", st)[0]))
print("R8     last correction in the log:", {k: ev[k] for k in cols if k in ("at", "actor", "actor_kind", "event", "command", "before", "after", "changed")})
kept = json.dumps([ev.get("before"), ev.get("after")])
saw(8, "the log keeps who, when and which field, NOT the old and new number", bool(ev["actor"]) and "qty" in str(ev.get("changed")) + kept and '"qty":1' not in kept.replace("\\", "").replace(" ", "") and '"qty":7' not in kept.replace("\\", "").replace(" ", ""))
assert subprocess.run([B, "audit", "verify", "--config", a.cfg], env=a.env, capture_output=True).returncode == 0
saw(8, "the log's chain verifies", True)

strict = json.load(open(APP)); strict["types"][2]["schema"]["required"].append("reason")
json.dump(strict, open(f"{W}/strict.json", "w"), ensure_ascii=False)
c = Site("c", 18984, app=f"{W}/strict.json"); oc = c.client("owner")
row = {"article": "a", "place": "p", "qty": 3, "reason": "count of Monday"}
made_ = oc("POST", "/v1/entities/stock", {"data": row})[1]
s, _ = put(oc, "stock", made_["id"], dict(row, qty=9), made_["version"])
saw(8, "with the reason made required in the file, the OLD reason satisfies the next correction", s < 300, s)

# 10 a second business, another language (API half; screens in browser.cjs)
b = Site("b", 18982, 'dashboard_languages = ["en"]\n')
ob = b.client("owner")
schema = json.dumps(ob("GET", "/v1/modules")[1], ensure_ascii=False)
saw(10, "the same file runs a second, separate business", ob("GET", "/v1/entities/article")[1]["items"] == [] and "shopdata" in schema)
saw(10, "an English-only site is served the Persian labels", "کمینهٔ موجودی" in schema)
import re
dict_hit = [f for f in subprocess.run(["grep", "-rlF", "کمینهٔ موجودی", f"{HERE}/../../web/dashboard/src"], capture_output=True, text=True).stdout.split()]
saw(10, "no dictionary in the dashboard has this application's words", dict_hit == [])

# 9 (and 10) screens
if shutil.which("node"):
    env = dict(os.environ, A=a.base, APW=a.pw["owner"], Bb=b.base, BPW=b.pw["owner"], ART=art, PLACE=shelf, STOCK=st, OUT=W)
    r = subprocess.run(["node", f"{HERE}/browser.cjs"], env=env, text=True, capture_output=True, timeout=240)
    print(r.stdout.strip() or r.stderr[-1500:])
    saw(9, "browser run finished", r.returncode == 0)
print("ALL RUN")
