import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
OUT.mkdir(parents=True, exist_ok=True)
os.environ["NO_PROXY"] = os.environ["no_proxy"] = "127.0.0.1"

# --- the stand-in Bale ----------------------------------------------------------------------------
hits, mode = [], {"v": "ok"}          # every sendMessage request that arrived: (mode, chat, text)
never = threading.Event()
class Bale(BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def answer(self, code, js):
        b = json.dumps(js).encode()
        self.send_response(code); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self.answer(200, {"ok": True, "result": []})
    def do_POST(self):
        js = json.loads(self.rfile.read(int(self.headers["content-length"])) or b"{}")
        if not self.path.endswith("/sendMessage"): return self.answer(200, {"ok": True, "result": []})
        hits.append((mode["v"], str(js.get("chat_id")), js.get("text")))
        if mode["v"] == "silent": never.wait(); return
        if mode["v"] == "down": return self.answer(500, {"ok": False})
        self.answer(200, {"ok": True, "result": {"message_id": 1}})
fake_bale = ThreadingHTTPServer(("127.0.0.1", 0), Bale)
fake_bale.daemon_threads = True
threading.Thread(target=fake_bale.serve_forever, daemon=True).start()
_config = config
def config(path, folder, port):
    _config(path, folder, port)
    path.write_text(path.read_text() + f'[bale]\ntoken = "1:x"\napi_base = "http://127.0.0.1:{fake_bale.server_address[1]}/"\n')
config(cfg, data, PORT)
# the site stays running between karb-ctl calls here, so it must not keep karb-ctl's lock open
assert "8>&- &\n" in fake.read_text()
fake.write_text(fake.read_text().replace("8>&- &\n", "8>&- 9>&- &\n"))

link = lib / "sites" / "site"
shutil.copy(OLD, lib / "versions" / "karb-old-bin")
link.symlink_to(lib / "versions" / "karb-old-bin")
def up():
    global cookie
    systemctl("start", "karb@site.service"); assert wait_up(); cookie = login(); assert cookie
def down(): systemctl("stop", "karb@site.service")
def hand(sql, args=()):
    k = sqlite3.connect(data / "karb.db", timeout=30); n = k.execute(sql, args).rowcount; k.commit(); k.close(); return n
def cmd(name, js):
    s, _, b = http("POST", f"/v1/commands/{name}", js, cookie=cookie, ip="198.51.100.9")
    assert s in (200, 201), (name, s, b[:400])
    return json.loads(b) if b else None
def settings(group, value):
    v = q('SELECT version FROM settings WHERE "group" = ?', (group,))
    cmd("settings.update", {"group": group, "version": v[0][0] if v else 0, "value": value})
def wait(what, ok, limit=240):
    end = time.time() + limit
    while time.time() < end:
        if ok(): return True
        time.sleep(0.5)
    raise AssertionError((what, q("SELECT channel, recipient, status, delivery, attempts, next_at, last_error FROM outbox")))
def form(n):
    s, _, page_ = http("GET", "/contact", ip=f"203.0.113.{100 + n}")
    assert s == 200
    f = owner.fill_form(page_, "contact", "contact", n)
    s, _, b = http("POST", "/f/contact/contact", form=f, ip=f"203.0.113.{100 + n}")
    assert s == 303, (s, b[:400])
COLS = "id, channel, recipient, body, status, attempts, last_error, created_at, sent_at, provider, provider_id, delivery"
def row(i): return q(f"SELECT {COLS} FROM outbox WHERE id = ?", (i,))[0]
def due_all():
    """Everything that can fall due is made to: every outbox row and every job."""
    hand("UPDATE outbox SET next_at = '2020-01-01T00:00:00.000Z'")
    hand("UPDATE job_state SET next_due_at = '2020-01-01T00:00:00.000Z'")
    hand("UPDATE job_once SET run_at = '2020-01-01T00:00:00.000Z' WHERE status = 'pending'")

import datetime, re, uuid
WORK = "cargo" not in str(OLD) and b"work_task" in Path(OLD).read_bytes() and not Path(OLD).name.startswith("karb-kb")
def tehran(): return datetime.datetime.now(datetime.timezone.utc) + datetime.timedelta(hours=3, minutes=30)
TODAY = tehran().date()
info(f"old {run(OLD, '--version').stdout.strip()}, new {run(NEW, '--version').stdout.strip()}, plant {PLANT or 'none'}, with tasks {WORK}")
assert run(OLD, "migrate", "--config", str(cfg)).returncode == 0
assert run(OLD, "user", "add", "--username", "owner", "--role", "admin", "--config", str(cfg), inp=PW + "\n").returncode == 0
# readers who hold some of the rights only (made-up roles, written before the programs run)
ROLES = {"readsleads": ["site:status", "lead:read"], "readsshop": ["site:status", "booking:read", "shop_request:read"], "readsnone": ["site:status"]}
for name, perms in ROLES.items():
    assert hand("INSERT INTO roles (id, name, perms) VALUES (?, ?, ?)", (str(uuid.uuid4()), name, json.dumps(perms))) == 1
    r = run(OLD, "user", "add", "--username", "u-" + name, "--role", name, "--config", str(cfg), inp=PW + "\n"); assert r.returncode == 0, r.stderr
roles = list(ROLES)
prices = top / "prices.toml"
prices.write_text("".join(f'[[units]]\ncapability = "feature:module:{m}"\nunit = "30d"\nrial_per_unit = 700\n\n' for m in ("shop", "journeys", "licenses", "appointments")))
up()
def make(kind, d): return cmd(f"{kind}.create", {"data": d})
MODS = ["leads", "shop", "appointments"] + (["work"] if WORK else [])
for m in MODS: cmd("modules.set_enabled", {"module": m, "enabled": True})
for i in range(3): make("lead", {"name": f"نمونه {i}", "phone": f"0912000{i:04d}", "page": "contact"})
for i in range(2): make("shop_request", {"name": f"خریدار {i}", "phone": f"0912111{i:04d}", "message": "آزمایش"})
v = {"sms_code": False, "min_notice_min": 0, "horizon_days": 120, "max_future_without_code": 50, "closed_weekdays": [], "owner_alert": "sms"}
s_, _, body_ = http("GET", "/v1/entities/booking_settings", cookie=cookie)
have = json.loads(body_)["items"]
if have: cmd("booking_settings.update", {"id": have[0]["id"], "data": {**have[0]["data"], **v}, "version": have[0]["version"]})
else: make("booking_settings", {"key": "site", **v})
loc = make("location", {"name": "مطب نمونه", "timezone": "Asia/Tehran"})["id"]
doc = make("provider", {"name": "دکتر نمونه", "location": loc})["id"]
svc = make("service", {"name": "ویزیت", "duration_min": 5, "location": loc, "sms_code": False})["id"]
make("provider_service", {"provider": doc, "service": svc})
for d in ("sat", "sun", "mon", "tue", "wed", "thu", "fri"):
    make("availability_rule", {"provider": doc, "weekday": d, "start": "00:00", "end": "23:55"})
free = cmd("appointment.find_slots", {"service": svc, "provider": doc, "staff": True, "day": TODAY.isoformat()})["slots"]
info(f"free starts today {len(free)}: {str(cmd('appointment.find_slots', {'service': svc, 'provider': doc, 'staff': True}))[:600]}")
assert len(free) >= 2
for i, slot in enumerate([free[3], free[6]]):
    cmd("appointment.book", {"service": svc, "provider": doc, "start": slot["start"], "name": f"بیمار {i}", "mobile": f"0912222{i:04d}", "idempotency_key": f"k{i}", "notify": False})
if WORK:
    for i, due in enumerate((TODAY, TODAY, TODAY - datetime.timedelta(days=1))):
        make("work_task", {"title": f"کار {i}", "due": due.isoformat()})
settings("notify", {"bale_chat_id": "555", "sms_phone": None})
down()
r = run(OLD, "wallet", "prices", "set", "--config", str(cfg), "--file", str(prices), "--off-modules", "sell")
info(f"prices set: exit {r.returncode} {(r.stderr or r.stdout)[-200:] if r.returncode else ''}")
assert r.returncode == 0
# two sold features the site holds, so that they are on and counted; journeys and licenses stay for sale
for m in ("shop", "appointments"):
    r = run(OLD, "entitlement", "grant", "--config", str(cfg), "--feature", f"module:{m}", "--note", "made-up")
    info(f"granted {m}: exit {r.returncode} {(r.stderr or '')[-200:] if r.returncode else ''}")
    assert r.returncode == 0
keep_dir = top / "seed"; shutil.copytree(data, keep_dir, symlinks=True)

def read(who="owner"):
    got = {}
    c = cookie
    if who != "owner":
        s, h, b = http("POST", "/v1/auth/login", js={"username": who, "password": PW}, ip="198.51.100.44")
        assert s in (200, 204), (who, s, b)
        c = dict((k.lower(), v) for k, v in h.items())["set-cookie"].split(";")[0]
    for path in ("/v1/brief", "/v1/onboarding", "/v1/modules"):
        s, _, b = http("GET", path, cookie=c, ip="198.51.100.9")
        js = json.loads(b) if s == 200 else b[:200]
        if path == "/v1/modules" and s == 200: js = sorted((m["id"], m.get("enabled"), json.dumps(m.get("setup"), sort_keys=True)) for m in js)
        got[path] = (s, js)
    return got
def all_reads():
    out_ = {who: read(who) for who in ["owner"] + ["u-" + r for r in roles]}
    cmd("modules.set_enabled", {"module": "shop", "enabled": False}); out_["owner, shop off"] = read()
    cmd("modules.set_enabled", {"module": "shop", "enabled": True})
    out_["refusals"] = [cmd_any("entitlement.purchase", {"feature": f"module:{m}", "unit": "30d", "amount_rial": 700}) for m in ("licenses", "journeys")]
    return out_
def cmd_any(name, js):
    s, _, b = http("POST", f"/v1/commands/{name}", js, cookie=cookie, ip="198.51.100.9")
    return s, re.sub(r'"(request_id|id)":"[^"]*"', "", b.decode() if isinstance(b, bytes) else str(b))
def message(program):
    """On a fresh copy of the seeded site: the morning brief as this program queues it and sends it to Bale."""
    shutil.rmtree(data); shutil.copytree(keep_dir, data, symlinks=True)
    shutil.copy(program, lib / "versions" / "karb-old-bin")
    up(); n0 = len(hits)
    settings("brief", {"enabled": True, "hour": tehran().hour, "quiet_line": False})
    hand("UPDATE job_state SET next_due_at = '2020-01-01T00:00:00.000Z' WHERE name = 'brief.send'")
    wait("brief", lambda: any("گزارش صبح" in h[2] for h in hits[n0:]), 60)
    down()
    return [h[2] for h in hits[n0:] if "گزارش صبح" in h[2]]

said = {"old": message(OLD), "new": message(NEW)}
info("the brief as sent: " + said["old"][0].replace("\n", " / "))
port_free = lambda t: re.sub(r"127\.0\.0\.1:\d+", "<site>", t)
check("the morning brief message is the same from the old and the new program", list(map(port_free, said["old"])) == list(map(port_free, said["new"])), said)
# one site carried across: the old program, the new one, the old one
shutil.rmtree(data); shutil.copytree(keep_dir, data, symlinks=True)
shutil.copy(OLD, lib / "versions" / "karb-old-bin")
up()
settings("brief", {"enabled": True, "hour": tehran().hour, "quiet_line": False})
old_ = all_reads()
info("dashboard brief: " + str([l["text"] for l in old_["owner"]["/v1/brief"][1]["lines"]]) + f" waiting {old_['owner']['/v1/brief'][1]['waiting']}")
ob = old_["owner"]["/v1/onboarding"][1]
info(f"checklist: {ob['done']} of {ob['total']}; modules saying what they lack: " + str([(m[0], m[2]) for m in old_["owner"]["/v1/modules"][1] if m[2] != "null"]))
info(f"readers: {list(old_)}; refusals {[r[0] for r in old_['refusals']]}")
info("lines per reader " + str({w: (old_[w]["/v1/brief"][0], len(old_[w]["/v1/brief"][1]["lines"]) if old_[w]["/v1/brief"][0] == 200 else None) for w in old_ if w != "refusals"}))
check("old: there is something to count in the brief", len(old_["owner"]["/v1/brief"][1]["lines"]) >= 3)
assert ctl("upgrade", "site", NEW, "new") == 0
if PLANT == "row":
    down(); assert hand("DELETE FROM leads_lead WHERE rowid = (SELECT max(rowid) FROM leads_lead)") == 1; info("PLANTED row: one request deleted")
    up()
else:
    down(); up()
new_ = all_reads()
assert ctl("upgrade", "site", OLD, "back") == 0
down()
if PLANT == "brief":
    assert hand("UPDATE shop_shop_request SET data = json_set(data, '$.status', 'done') WHERE rowid = (SELECT min(rowid) FROM shop_shop_request)") == 1
    info("PLANTED brief: one purchase request no longer new")
up()
back = all_reads()
def differ(a, b): return [(w, p, a[w][p] if isinstance(a[w], dict) else a[w], b[w][p] if isinstance(b[w], dict) else b[w]) for w in a for p in (a[w] if isinstance(a[w], dict) else [None]) if (a[w][p] != b[w][p] if p else a[w] != b[w])]
for name, got in (("after", new_), ("back", back)):
    d = differ(old_, got)
    check(f"{name}: brief, checklist, what modules lack and the refusals read as before, for every reader ({len(old_)})", not d, str(d[:3])[:900])
check("audit verify after the way back", audit(OLD)[0] == 0, audit(OLD))
down()
info(f"checks: {counts}")
sys.exit(1 if counts["FAIL"] else 0)
