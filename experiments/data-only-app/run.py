#!/usr/bin/env python3
"""Drive a throwaway site with the data-described app. Invented data only.
usage: run.py <karb binary> <work dir>"""
import json, os, secrets, shutil, subprocess, sys, time, copy, http.cookiejar, urllib.request, urllib.error
B, W = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2])
HERE = os.path.dirname(os.path.abspath(__file__))
shutil.rmtree(W, ignore_errors=True); os.makedirs(W)
APP = f"{W}/app.json"; shutil.copy(f"{HERE}/loans.json", APP)
CFG = f"{W}/site.toml"; BASE = "http://127.0.0.1:18977"
open(CFG, "w").write(f'data_dir = "{W}/data"\nbind = "127.0.0.1:18977"\nbase_url = "{BASE}/"\n')
env = dict(os.environ, KARB_DATA_APP=APP)
def cli(*a, stdin=None):
    r = subprocess.run([B, *a], input=stdin, text=True, capture_output=True, env=env)
    print("$ karb", " ".join(x for x in a if W not in x), "->", r.returncode, (r.stdout + r.stderr).strip()[-700:])
    return r
PW = {u: secrets.token_urlsafe(18) for u in ("owner", "sec")}
proc = None
import atexit; atexit.register(lambda: proc and proc.poll() is None and proc.kill())
def start():
    global proc
    proc = subprocess.Popen([B, "serve", "--config", CFG], env=env, stdout=open(f"{W}/serve.log", "a"), stderr=subprocess.STDOUT)
    for _ in range(100):
        time.sleep(0.1)
        try: urllib.request.urlopen(BASE + "/healthz", timeout=1); return
        except Exception:
            if proc.poll() is not None: break
    sys.exit("start failed: " + open(f"{W}/serve.log").read()[-1500:])
def stop():
    proc.terminate(); proc.wait()
def client(user):
    op = urllib.request.build_opener(urllib.request.HTTPCookieProcessor(http.cookiejar.CookieJar()))
    def call(method, path, body=None):
        req = urllib.request.Request(BASE + path, method=method, data=None if body is None else json.dumps(body).encode(),
                                     headers={"content-type": "application/json", "origin": BASE})
        try:
            with op.open(req) as r: return r.status, json.loads(r.read() or "null")
        except urllib.error.HTTPError as e: return e.code, e.read().decode()[:400]
    s, why = call("POST", "/v1/auth/login", {"username": user, "password": PW[user]})
    assert s < 300, ("login", user, s, why)
    return call
def show(tag, r): print(f"## {tag}: {r[0]} {json.dumps(r[1], ensure_ascii=False)[:600]}")
cli("user", "add", "--config", CFG, "--username", "owner", "--role", "admin", stdin=PW["owner"] + "\n")
start()
# the ready roles are written at the first start
cli("user", "add", "--config", CFG, "--username", "sec", "--role", "secretary", stdin=PW["sec"] + "\n")
o = client("owner"); s = client("sec")
show("modules", (200, [m for m in o("GET", "/v1/modules")[1] if m.get("id") == "loans"] if isinstance(o("GET", "/v1/modules")[1], list) else o("GET", "/v1/modules")[1]))
cmds = json.dumps(o("GET", "/v1/commands")[1], ensure_ascii=False)
import re; print("## loan commands:", sorted(set(re.findall(r'"loan\.[a-z]+"', cmds))))
row = {"item": "دریل", "borrower": "همسایهٔ نمونه", "out_on": "2026-12-01", "due_back": "2026-12-10", "returned": False}
c = o("POST", "/v1/entities/loan", {"data": row}); show("create", c)
if c[0] >= 300: c = o("POST", "/v1/commands/loan.create", {"data": row}); show("create via command", c)
ident = c[1]["id"]; ver = c[1].get("version", 1)
show("rule: returned without date", o("POST", "/v1/entities/loan", {"data": dict(row, returned=True)}))
show("cross-field: due before out (no way to say it)", o("POST", "/v1/entities/loan", {"data": dict(row, item="نردبان", due_back="2026-11-01")}))
show("unknown key", o("POST", "/v1/entities/loan", {"data": dict(row, colour="red")}))
show("edit", o("PUT", f"/v1/entities/loan/{ident}", {"data": dict(row, returned=True, returned_on="2026-12-09"), "version": ver}))
show("get", o("GET", f"/v1/entities/loan/{ident}"))
show("list+search", o("GET", "/v1/entities/loan?q=%D8%AF%D8%B1%DB%8C%D9%84"))
show("secretary list", s("GET", "/v1/entities/loan"))
show("secretary create", s("POST", "/v1/entities/loan", {"data": row}))
show("agent read loan.find", o("POST", "/v1/commands/loan.find", {}))
show("schema has type", (200, "loan" in json.dumps(o("GET", "/v1/schema")[1])))
cli("audit", "verify", "--config", CFG)
stop()
import sqlite3
def db(q): return sqlite3.connect(f"{W}/data/karb.db").execute(q).fetchall()
print("## events:", db("select event, count(*) from event_log where event like 'loan%' group by event"))
print("## columns:", [r[1] for r in db("pragma table_info(loans_loan)")])
cli("home", "export", "--config", CFG, "--dir", f"{W}/home")
print("## loan in home export:", subprocess.run(["grep", "-rl", "loan", f"{W}/home"], capture_output=True, text=True).stdout.replace(W, ""))
cli("contract", "--help")
def spec(f):
    a = json.load(open(APP)); f(a["types"][0]["schema"]); json.dump(a, open(APP, "w"), ensure_ascii=False)
def stored(): return db(f"select data from loans_loan where id='{ident}'")[0][0]
# add a field, data existing
def add(sc):
    sc["properties"]["note"] = {"type": "string", "x-label": "یادداشت", "x-widget": "textarea"}; sc["x-order"].append("note")
spec(add); start(); o = client("owner")
g = o("GET", f"/v1/entities/loan/{ident}"); show("after ADD, old row", g)
show("after ADD, edit old row", o("PUT", f"/v1/entities/loan/{ident}", {"data": dict(row, note="سالم", returned=False), "version": g[1]["version"]}))
stop(); print("## stored:", stored())
# rename it
def rename(sc):
    p = sc["properties"]; p["remark"] = p.pop("note"); sc["x-order"][-1] = "remark"
spec(rename); start(); o = client("owner")
g = o("GET", f"/v1/entities/loan/{ident}"); show("after RENAME, old row", g)
old = g[1]["data"]
show("after RENAME, save the row back unchanged", o("PUT", f"/v1/entities/loan/{ident}", {"data": old, "version": g[1]["version"]}))
show("after RENAME, save what the form knows", o("PUT", f"/v1/entities/loan/{ident}", {"data": {k: v for k, v in old.items() if k != "note"}, "version": g[1]["version"]}))
stop(); print("## stored after rename save:", stored())
# a required field added late, and a type narrowed
spec(lambda sc: (sc["properties"].__setitem__("serial", {"type": "string", "x-label": "شماره"}), sc["required"].append("serial")))
start(); o = client("owner"); g = o("GET", f"/v1/entities/loan/{ident}"); show("after ADD required, old row reads", g)
show("after ADD required, edit old row", o("PUT", f"/v1/entities/loan/{ident}", {"data": g[1]["data"], "version": g[1]["version"]}))
stop()
