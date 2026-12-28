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

info(f"old {run(OLD, '--version').stdout.strip()}, new {run(NEW, '--version').stdout.strip()}, plant {PLANT or 'none'}")
assert run(OLD, "migrate", "--config", str(cfg)).returncode == 0
assert run(OLD, "user", "add", "--username", "owner", "--role", "admin", "--config", str(cfg), inp=PW + "\n").returncode == 0
up()
def make(kind, d): return cmd(f"{kind}.create", {"data": d})
cmd("modules.set_enabled", {"module": "leads", "enabled": True})
make("page", {"slug": "home", "title": "خانه", "published": True, "doc": {"sections": [{"blocks": [{"id": "t", "type": "text", "props": {"markdown": "متن"}}]}]}})
make("page", {"slug": "contact", "title": "تماس", "published": True, "doc": {"sections": [{"blocks": [{"id": "contact", "type": "form", "props": {"title": "فرم", "target": "lead", "submit_label": "بفرست"}}]}]}})
settings("notify", {"bale_chat_id": "555", "sms_phone": None})

print("== 1. the old program, Bale answering", flush=True)
form(1); wait("first sent", lambda: q("SELECT count(*) FROM outbox WHERE status = 'sent'") == [(1,)])

print("== 2. the new program (karb-ctl upgrade), Bale never answering", flush=True)
assert ctl("upgrade", "site", NEW, "new") == 0
up()
mode["v"] = "silent"
before = {r[0] for r in q("SELECT id FROM outbox")}
for n in (2, 3): form(n)
settings("brief", {"enabled": True, "hour": (datetime.datetime.now(datetime.timezone.utc) + datetime.timedelta(hours=3, minutes=30)).hour, "quiet_line": False})
hand("UPDATE job_state SET next_due_at = '2020-01-01T00:00:00.000Z' WHERE name = 'brief.send'")
def fresh(): return q(f"SELECT {COLS} FROM outbox WHERE id NOT IN ({','.join('?' * len(before))})", tuple(before))
wait("all unanswered", lambda: len(fresh()) >= 3 and any("گزارش صبح" in r[3] for r in fresh()) and all(r[4] == "failed" and r[11] == "unknown" for r in fresh()))
unknown = sorted(r[0] for r in fresh())
brief = [r for r in fresh() if "گزارش صبح" in r[3]]
info(f"unanswered rows: {len(unknown)} (of them the morning brief: {len(brief)}); errors {sorted({r[6] for r in fresh()})}")
check("new: each unanswered message is stored failed, delivery unknown, one attempt", all(row(i)[4] == "failed" and row(i)[11] == "unknown" and row(i)[5] == 1 for i in unknown), [row(i)[4:7] for i in unknown])
def silent_hits(): return [h for h in hits if h[0] == "silent"]
check("new: the stand-in was asked once for each", len(silent_hits()) == len(unknown) and sorted(h[2] for h in silent_hits()) == sorted(row(i)[3] for i in unknown), (len(silent_hits()), len(unknown)))
down(); due_all(); up(); time.sleep(40)
check("new: with every row and job made due, and a restart, none is asked again", len(silent_hits()) == len(unknown), len(silent_hits()))
# a row that is only waiting for its next try, to show the old program does send what is due
mode["v"] = "down"; form(4)
wait("control waits", lambda: q("SELECT count(*) FROM outbox WHERE status = 'pending' AND attempts = 1") == [(1,)])
control = q("SELECT id, body FROM outbox WHERE status = 'pending'")[0]
kept = {i: row(i) for i in unknown}

print("== 3. back (karb-ctl upgrade with the old program)", flush=True)
assert ctl("upgrade", "site", OLD, "back") == 0
down()
mode["v"] = "ok"
if PLANT == "queued":
    assert hand("UPDATE outbox SET status = 'pending', delivery = NULL, attempts = 1 WHERE id = ?", (unknown[0],)) == 1
    info("PLANTED queued: one unanswered row put back in the queue")
if PLANT == "delivery":
    assert hand("UPDATE outbox SET delivery = NULL WHERE id = ?", (unknown[0],)) == 1
    info("PLANTED delivery: one unanswered row's delivery emptied")
n0 = len(hits)
due_all(); up(); time.sleep(45)
down(); due_all(); up(); time.sleep(30)
after = [h for h in hits[n0:]]
check("back: the old program sends the message that was waiting, once", [h[2] for h in after].count(control[1]) == 1 and row(control[0])[4] == "sent", ([h[2] == control[1] for h in after], row(control[0])[4]))
check("back: it sends none of the unanswered ones by itself, with every row and job made due twice", [h for h in after if h[2] != control[1]] == [], [h[2][:60] for h in after if h[2] != control[1]])
check("back: each unanswered row is as the new program left it, delivery unknown included", all(row(i) == kept[i] for i in unknown), [(kept[i][4], kept[i][11], row(i)[4], row(i)[11]) for i in unknown if row(i) != kept[i]])
s, _, b = http("GET", "/v1/outbox/failures", cookie=cookie, ip="198.51.100.9")
listed = {f["id"]: f for f in json.loads(b)["items"]}
check("back: the old program lists each of them among the failed sends, offering a resend by hand", s == 200 and all(i in listed and listed[i]["retryable"] for i in unknown), (s, b[:600]))
if not PLANT:
    n1 = len(hits)
    cmd("outbox.retry", {"id": unknown[0]})
    wait("resent by hand", lambda: row(unknown[0])[4] == "sent", 60)
    time.sleep(12)
    check("back: resent by hand, it goes out once", [h[2] for h in hits[n1:]] == [kept[unknown[0]][3]], len(hits[n1:]))
check("audit verify after the way back", audit(OLD)[0] == 0, audit(OLD))
down()
info(f"checks: {counts}")
sys.exit(1 if counts["FAIL"] else 0)
