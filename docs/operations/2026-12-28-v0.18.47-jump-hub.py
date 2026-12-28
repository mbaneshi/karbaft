"""2026-12-28-v0.18.47-jump-hub.py TREE OUT BINDIR [PLANT]: the site and the Bale hub taken from the version running now (BASE_N=41 or 42) to v0.18.47 and back, together
(karb-ctl upgrade and hub-upgrade), with a stand-in Bale on this machine. PLANT (link|other): a change made in the
hub's database before the way back is read, to see the comparison turn red."""
import os, sys, textwrap, threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
tree, out, bindir, *rest = sys.argv[1:]
PLANT = rest[0] if rest and rest[0] != "-" else None
BASE_N = int(os.environ.get("BASE_N", "41"))
bindir = Path(bindir)
script = Path(tree) / "scripts/there-and-back"
source = script.read_text()
g = {"__name__": "__main__", "__file__": str(script)}
sys.argv = [str(script), "--one=salon", f"--old={bindir}/karb-kb{os.environ.get("BASE_N", "41")}", f"--new={bindir}/karb-kb47", f"--work={out}"]
exec(compile(source.split("\n# =====================================================================================================\n")[0], str(script), "exec"), g)
globals().update({k: v for k, v in g.items() if not k.startswith("__")})

sent, updates = [], []
class Bale(BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def answer(self, js):
        b = json.dumps(js).encode()
        self.send_response(200); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        u = urllib.parse.urlparse(self.path)
        offset = int(urllib.parse.parse_qs(u.query).get("offset", ["0"])[0])
        self.answer({"ok": True, "result": [x for x in updates if x["update_id"] >= offset] if u.path.endswith("/getUpdates") else []})
    def do_POST(self):
        js = json.loads(self.rfile.read(int(self.headers["content-length"])) or b"{}")
        if self.path.endswith("/sendMessage"): sent.append(js.get("text"))
        self.answer({"ok": True, "result": {"message_id": 1}})
bale = ThreadingHTTPServer(("127.0.0.1", 0), Bale); bale.daemon_threads = True
threading.Thread(target=bale.serve_forever, daemon=True).start()
BALE = f"http://127.0.0.1:{bale.server_address[1]}/"
cfg.write_text(cfg.read_text() + f'[bale]\ntoken = "1:x"\napi_base = "{BALE}"\n[bot]\nsite_prefix = "example"\nrequire_wallet = false\n')

hubdir = top / "hub"; hubdir.mkdir()
(hubdir / "token").write_text("1:x\n"); (hubdir / "token").chmod(0o600)
(hubdir / "hub.toml").write_text(f'db_path = "{hubdir}/hub.db"\nbale_token_file = "{hubdir}/token"\nbale_api_base = "{BALE}"\n[[sites]]\nid = "example"\nbase_url = "{BASE}"\n')
(hubdir / "hub.toml").chmod(0o600)
(lib / "hub" / "versions").mkdir(parents=True)
(top / "units").mkdir(exist_ok=True)
(top / "units" / "karb-hub.service").write_text("[Service]\nExecStart=/usr/local/lib/karb/hub/current --config x\n")
hubfake = f"""'restart karb-hub.service' | 'stop karb-hub.service')
  if [[ -f {top}/hub.pid ]]; then p=$(cat {top}/hub.pid); kill "$p" 2>/dev/null || true
    for _ in $(seq 300); do kill -0 "$p" 2>/dev/null || break; sleep 0.1; done; rm -f {top}/hub.pid; fi
  [[ $1 == stop ]] || {{ setsid {lib}/hub/current --config {hubdir}/hub.toml >>{top}/hub.log 2>&1 </dev/null 8>&- 9>&- & echo $! >{top}/hub.pid; }} ;;
'is-active karb-hub.service') if [[ -f {top}/hub.pid ]] && kill -0 "$(cat {top}/hub.pid)" 2>/dev/null; then echo active; else echo inactive; fi ;;
'show -p') echo 0 ;;
*) exit 0 ;;"""
fake.write_text(fake.read_text().replace("*) exit 0 ;;", hubfake).replace('8>&- &\n', '8>&- 9>&- &\n'))
runner = top / "systemd-run"
runner.write_text('#!/usr/bin/env bash\nwhile [[ ${1:-} == -* ]]; do [[ $1 == -p ]] && shift; shift; done\nexec "$@"\n'); runner.chmod(0o755)
CTL_ENV.update(SYSTEMD_RUN=str(runner), HUB_SETTLE="2")
atexit.register(lambda: subprocess.run([fake, "stop", "karb-hub.service"], env=CTL_ENV))

shutil.copy(bindir / f"karb-kb{BASE_N}", lib / "versions" / f"karb-v0.18.{BASE_N}"); (lib / "sites" / "site").symlink_to(lib / "versions" / f"karb-v0.18.{BASE_N}")
shutil.copy(bindir / f"karb-hub{BASE_N}", lib / "hub" / "versions" / f"karb-hub-v0.18.{BASE_N}"); (lib / "hub" / "current").symlink_to(lib / "hub" / "versions" / f"karb-hub-v0.18.{BASE_N}")
for a, inp in ((("migrate",), None), (("user", "add", "--username", "owner", "--role", "admin"), PW + "\n")):
    r = run(bindir / f"karb-kb{BASE_N}", *a, "--config", str(cfg), inp=inp); assert r.returncode == 0, r.stderr[-300:]
systemctl("start", "karb@site.service"); assert wait_up()
systemctl("restart", "karb-hub.service")

def hubq(sql):
    c = sqlite3.connect(f"file:{hubdir}/hub.db?mode=ro", uri=True)
    try: return c.execute(sql).fetchall()
    finally: c.close()
def schema(): return hubq("SELECT type, name, sql FROM sqlite_master ORDER BY name")
def migrations(): return hubq("SELECT version, description, checksum FROM _sqlx_migrations")
def tables(): return [t for t, in hubq("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%'")]
def content(): return {t: sorted(map(repr, hubq(f'SELECT * FROM "{t}"'))) for t in tables()}
n = [0]
def say(user, text):
    """One Bale message; returns what the hub sent back."""
    n[0] += 1; before = len(sent)
    updates.append({"update_id": n[0], "message": {"message_id": n[0], "chat": {"id": user, "type": "private"}, "from": {"id": user}, "text": text}})
    for _ in range(80):
        time.sleep(0.25)
        if len(sent) > before: break
    time.sleep(0.5)
    return sent[before:]
def code():
    cookie = login()
    s, _, b = http("POST", "/v1/bot/link-codes", js={}, cookie=cookie)
    assert s == 200, (s, b[:200])
    return json.loads(b)["code"]

def round_(who, user):
    reply = say(user, code())
    check(f"{who}: a person links through the hub", len(reply) == 1 and len(hubq("SELECT 1 FROM links WHERE revoked_at IS NULL") if "links" in tables() else [1]) >= 1, reply)
    listed = say(555, "/sites")
    check(f"{who}: the first person's link still answers", bool(listed) and any("example" in x for x in listed), listed)
    info(f"{who}: hub {(lib / 'hub' / 'current').resolve().name}, replies to /sites: {listed}")
    return reply, listed

a = round_(f"on .{BASE_N}", 555)
schema41, mig41 = schema(), migrations()
info(f"hub tables: {tables()}")
check("karb-ctl upgrade to .47", ctl("upgrade", "site", bindir / "karb-kb47", "v0.18.47") == 0)
check("karb-ctl hub-upgrade to .47", ctl("hub-upgrade", bindir / "karb-hub47", "v0.18.47") == 0)
b = round_("on .47", 556)
kept = content()
check(f"karb-ctl upgrade to the .{BASE_N} program", ctl("upgrade", "site", bindir / f"karb-kb{BASE_N}", f"v0.18.{BASE_N}") == 0)
check(f"karb-ctl hub-upgrade to the .{BASE_N} program", ctl("hub-upgrade", bindir / f"karb-hub{BASE_N}", f"v0.18.{BASE_N}") == 0)
if PLANT:
    subprocess.run([fake, "stop", "karb-hub.service"], env=CTL_ENV, check=True)
    c = sqlite3.connect(hubdir / "hub.db")
    t = next(t for t in tables() if "link" in t) if PLANT == "link" else next(t for t in tables() if t != "_sqlx_migrations" and "link" not in t and "conversation" not in t)
    c.execute(f'DELETE FROM "{t}" WHERE rowid = (SELECT max(rowid) FROM "{t}")'); c.commit(); c.close()
    info(f"PLANTED {PLANT}: one row of {t} deleted")
after = content()
check("back: every row the hub held after .47 is still there", all(set(v) <= set(after.get(t, [])) for t, v in kept.items() if t != "offset"), {t: len(set(v) - set(after.get(t, []))) for t, v in kept.items()})
systemctl("restart", "karb-hub.service")
c_ = round_(f"back on .{BASE_N}", 557)
check("the hub's schema and migrations are the same throughout", schema() == schema41 and migrations() == mig41, "")
say(556, "/sites")
check(f"back on .{BASE_N}: the person who linked on .47 is still linked", any("example" in x for x in sent[-1:]), sent[-1:])
info(f"update ids handled: {hubq('SELECT count(*) FROM updates') if 'updates' in tables() else '?'} of {n[0]}; hub log errors: {sum(('ERROR' in x) or ('WARN' in x) for x in (top / 'hub.log').read_text().splitlines())}")
print(f"TOTAL {counts}", flush=True)
sys.exit(1 if counts["FAIL"] else 0)
