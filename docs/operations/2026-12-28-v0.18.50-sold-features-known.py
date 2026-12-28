"""2026-12-28-v0.18.50-sold-features.py TREE OUT OLD NEW [PLANT]: a made-up site that sells two features (shop, journeys): locked, bought,
granted, ended and bought again, by the old program and by the new one from the same starting database; then bought
on the new one, taken back with karb-ctl upgrade and carried on by the old one. PLANT (topup|contract|row|back): a change put
in during the run, to see a comparison turn red."""
import re, sys
from pathlib import Path
tree, out, old, new, *rest = sys.argv[1:]
PLANT = rest[0] if rest and rest[0] != "-" else None
script = Path(tree) / "scripts/there-and-back"
source = script.read_text()
g = {"__name__": "__main__", "__file__": str(script)}
sys.argv = [str(script), "--one=salon", f"--old={old}", f"--new={new}", f"--work={out}"]
exec(compile(source.split("\n# =====================================================================================================\n")[0], str(script), "exec"), g)
globals().update({k: v for k, v in g.items() if not k.startswith("__")})

PRICE, TOPUP = 700, 500_000
BIN = {"old": lib / "versions" / "karb-old", "new": lib / "versions" / "karb-new"}
shutil.copy(OLD, BIN["old"]); shutil.copy(NEW, BIN["new"])
link = lib / "sites" / "site"
def point(p):
    if link.is_symlink(): link.unlink()
    link.symlink_to(BIN[p])
prices = top / "prices.toml"
def price_file(amount):
    prices.write_text("".join(f'[[units]]\ncapability = "feature:module:{m}"\nunit = "30d"\nrial_per_unit = {amount}\n\n' for m in ("shop", "journeys")))
def cli(who, *a, inp=None):
    r = run(BIN[who], *a, "--config", str(cfg), inp=inp)
    return r.returncode, r.stdout, r.stderr
def stop(): systemctl("stop", "karb@site.service")
def start():
    global cookie
    systemctl("start", "karb@site.service"); assert wait_up(), "the site does not come up"
    cookie = login(); assert cookie
def mask(s):
    s = re.sub(r"\d{4}-\d\d-\d\d[T ]\d\d:\d\d:\d\d(\.\d+)?(Z|\+\d\d:\d\d)?", "<at>", s)
    s = re.sub(r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}", "<uuid>", s)
    return re.sub(r"\b[0-9a-f]{32,}\b", "<hex>", s)
def ask(method, path, js=None):
    s, _, b = http(method, path, js=js, cookie=cookie)
    return s, mask(b)
def command(name, js): return ask("POST", f"/v1/commands/{name}", js)
def buy(amount=PRICE, module="shop"): return command("entitlement.purchase", {"feature": f"module:{module}", "unit": "30d", "amount_rial": amount})
def probes():
    s, b = ask("GET", "/v1/modules")
    wallet_ = ask("GET", "/v1/wallet")
    return [("modules", s, [m for m in json.loads(b) if m["id"] in ("shop", "journeys")]),
            ("products page", ask("GET", "/products")[0], ""),
            ("switch on a locked feature", *command("modules.set_enabled", {"module": "journeys", "enabled": True})),
            ("buy at a wrong amount", *buy(PRICE + 1)),
            ("grant through the web door", *command("entitlement.grant", {"feature": "module:shop"})),
            ("end through the web door", *command("entitlement.expire", {})),
            ("wallet", *wallet_)]
TABLES = None
def rows():
    d = dump(data / "karb.db")
    keep = [t for t in d if re.search(r"entitle|wallet|ledger|site_modules|event_log|outbox|job_once|plan|purchase", t)]
    def one(t, r):
        r = mask(r)
        return r
    return {t: sorted(one(t, r) for r in d[t]) for t in sorted(keep)}
def events():
    return [tuple(mask(str(x)) for x in r) for r in q("SELECT event, command, after FROM event_log WHERE event LIKE 'entitlement%' OR command LIKE 'entitlement%' OR event LIKE '%wallet%' ORDER BY seq")]

def age_and_end():
    """The bought period put in the past, the daily job made due, and the site started."""
    k = sqlite3.connect(data / "karb.db")
    n = k.execute("UPDATE site_entitlement SET starts_at = '2020-01-01T00:00:00.000Z', expires_at = '2020-02-01T00:00:00.000Z' WHERE feature = 'module:shop'").rowcount
    k.execute("UPDATE job_state SET next_due_at = '2020-01-01T00:00:00.000Z' WHERE command = 'entitlement.expire'")
    k.commit(); k.close()
    assert n
    start()
    for _ in range(120):
        if q("SELECT 1 FROM job_state WHERE command = 'entitlement.expire' AND next_due_at > '2021'") and not json.loads(ask("GET", "/v1/modules")[1]) == []: break
        time.sleep(1)
    time.sleep(3)

def first_half(who):
    """locked, then bought. Starts and ends with the site stopped."""
    got = []
    start(); got += [("locked: " + n, s, b) for n, s, b in probes()]
    got.append(("buy with an empty wallet", *buy())); stop()
    rc, o, e = cli(who, "wallet", "topup", str(TOPUP + (1 if PLANT == "topup" and who == "new" else 0)), "--ref", "made-up-1"); got.append(("top up", rc, mask(e)))
    start(); got.append(("buy", *buy())); got += [("bought: " + n, s, b) for n, s, b in probes()]; stop()
    return got
def second_half(who):
    got = []
    start(); got.append(("buy again (renewal)", *buy())); stop()
    rc, o, e = cli(who, "entitlement", "grant", "--feature", "module:journeys", "--note", "made up"); got.append(("grant by the operator", rc, mask(o)))
    start(); got += [("granted: " + n, s, b) for n, s, b in probes()]; stop()
    age_and_end(); got += [("ended: " + n, s, b) for n, s, b in probes()]
    got.append(("buy after the end", *buy())); got += [("bought again: " + n, s, b) for n, s, b in probes()]; stop()
    return got

def snapshot(name):
    where = Path(str(top) + "." + name)
    shutil.copytree(top, where, symlinks=True, ignore=shutil.ignore_patterns("serve.pid")); atexit.register(lambda: shutil.rmtree(where, True))
    return where
def rewind(where):
    stop()
    for p in list(top.iterdir()):
        if p.is_dir() and not p.is_symlink(): shutil.rmtree(p)
        else: p.unlink()
    shutil.copytree(where, top, symlinks=True, dirs_exist_ok=True)
def compare(name, a, b):
    # v0.18.50 lets only the site's own jobs run entitlement.expire: exactly that, old 200 and new 403, is taken out and counted
    def told(x, y):
        o, n = sorted((x[1:], y[1:]), key=lambda v: v[0])
        return x[0] == y[0] and x[0].endswith("end through the web door") and o[0] == 200 and '"off":' in o[1] and n[0] == 403 and '"auth.forbidden"' in n[1]
    known = [x[0] for x, y in zip(a, b) if told(x, y)]
    bad = [(x[0], x[1:], y[1:]) for x, y in zip(a, b) if x != y and not told(x, y)]
    if name != "carried on by the old program it answers as a site that never left it":
        want = [x[0] for x in a if x[0].endswith("end through the web door")]
        check(f"{name.split(' ')[0]}: the web door refuses entitlement.expire on the new program and only there ({len(known)} of {len(want)})", known == want, (known, want))
    for x in bad[:3]: info(f"  differs: {x}"[:600])
    check(f"{name} ({len(a)} answers)", len(a) == len(b) and not bad, [x[0] for x in bad])
def compare_rows(name, a, b):
    bad = {t: (len(a.get(t, [])), len(b.get(t, []))) for t in sorted(set(a) | set(b)) if a.get(t) != b.get(t)}
    for t in list(bad)[:3]: info(f"  {t}: {sorted(set(a.get(t, [])) - set(b.get(t, [])))[:1]} / {sorted(set(b.get(t, [])) - set(a.get(t, [])))[:1]}"[:700])
    check(f"{name} ({len(a)} tables, {sum(map(len, a.values()))} rows)", not bad, bad)

info(f"old {run(OLD, '--version').stdout.strip()}, new {run(NEW, '--version').stdout.strip()}, plant {PLANT or 'none'}")
def contract(w):
    out = run(BIN[w], "contract", "export").stdout
    return re.sub(r'\n  "karb": "[^"]*",', "", out[out.index("\n{") + 1:] if not out.startswith("{") else out)
contracts = {w: contract(w) for w in BIN}
if PLANT == "contract": contracts["new"] = contracts["new"].replace("Unlock a feature", "Unlock one feature", 1)
check(f"the exported contract (commands and their shapes) is the same apart from the version string ({len(contracts['old'])} bytes)", contracts["old"] == contracts["new"] and "entitlement.purchase" in contracts["old"])
point("old")
for a, inp in ((("migrate",), None), (("user", "add", "--username", "owner", "--role", "admin"), PW + "\n")):
    rc, o, e = cli("old", *a, inp=inp); assert rc == 0, e[-300:]
price_file(PRICE)
rc, o, e = cli("old", "wallet", "prices", "set", "--file", str(prices), "--off-modules", "sell"); assert rc == 0, e[-300:]
packs = top / "packs-old"; packs.mkdir()
subprocess.run(["tar", "-x", "-C", str(packs)], input=subprocess.run(["git", "archive", "8cd97d6a", "packs"], cwd=ROOT, capture_output=True, check=True).stdout, check=True)
rc, o, e = cli("old", "pack", "apply", "--pack", str(packs / "packs" / "salon"), "--demo"); assert rc == 0, e[-300:]
seeded = snapshot("seeded")

print("== the same actions, old program and new, from the same database", flush=True)
res = {}
for who in ("old", "new"):
    rewind(seeded); point(who)
    a = first_half(who) + second_half(who)
    if PLANT == "row" and who == "new":
        k = sqlite3.connect(data / "karb.db"); k.execute("DELETE FROM site_entitlement WHERE id = (SELECT max(id) FROM site_entitlement)"); k.commit(); k.close()
    res[who] = (a, rows(), events())
    by = {n: (s, b) for n, s, b in a}
    check(f"{who}: locked, the shop page is not served and the shop is off", by["locked: products page"][0] == 404 and "locked" in str(by["locked: modules"][1]), by["locked: modules"])
    check(f"{who}: bought, the shop page is served and the price left the wallet", by["buy"][0] == 200 and by["bought: products page"][0] == 200 and str(TOPUP - PRICE) in by["bought: wallet"][1], (by["buy"], by["bought: wallet"]))
    check(f"{who}: an empty wallet and a wrong amount are refused", by["buy with an empty wallet"][0] >= 400 and by["locked: buy at a wrong amount"][0] >= 400, (by["buy with an empty wallet"], by["locked: buy at a wrong amount"]))
    check(f"{who}: the operator's grant is taken", by["grant by the operator"][0] == 0, by["grant by the operator"])
    check(f"{who}: the period ended, the shop page is gone and can be bought again", by["ended: products page"][0] == 404 and by["buy after the end"][0] == 200 and by["bought again: products page"][0] == 200, (by["ended: modules"], by["buy after the end"]))
    for n in ("locked: grant through the web door", "locked: end through the web door", "locked: switch on a locked feature", "buy with an empty wallet"): info(f"{who}: {n}: {by[n]}"[:300])
compare("old and new answer the same", res["old"][0], res["new"][0])
compare_rows("old and new store the same rows", res["old"][1], res["new"][1])
check(f"old and new record the same events ({len(res['old'][2])})", res["old"][2] == res["new"][2] and len(res["old"][2]) >= 4, [x[0] for x in res["new"][2]])

print("== bought on the new program, back with karb-ctl upgrade, carried on by the old one", flush=True)
rewind(seeded); point("old")
start(); stop(); start()
check("karb-ctl upgrade to the new program", ctl("upgrade", "site", NEW, "new48") == 0)
stop()
made = first_half("new")
kept = rows()
start(); on_new = probes()
check("karb-ctl upgrade back to the old program", ctl("upgrade", "site", OLD, "old47") == 0)
if PLANT == "back":
    stop(); k = sqlite3.connect(data / "karb.db"); k.execute("UPDATE site_entitlement SET revoked_at = '2020-01-01T00:00:00.000Z' WHERE source = 'purchase'"); k.commit(); k.close(); start()
cookie = login()
on_old = probes()
stop()
compare("after going back the old program answers as the new one did", on_new, on_old)
now = rows()
lasting = [t for t in kept if re.search(r"entitle|wallet|ledger|site_modules", t)]
compare_rows("after going back the stored rows are the same", {t: kept[t] for t in lasting}, {t: now.get(t, []) for t in lasting})
rest_ = second_half("old")
all_old = dict((n, (s, b)) for n, s, b in res["old"][0])
compare("carried on by the old program it answers as a site that never left it", [(n, *all_old[n]) for n, _, _ in rest_], rest_)
rc, last = audit(BIN["old"]); check("the event chain verifies at the end", rc == 0, last)
print(f"TOTAL {counts}", flush=True)
sys.exit(1 if counts["FAIL"] else 0)
