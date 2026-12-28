import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
OUT.mkdir(parents=True, exist_ok=True)
os.environ["NO_PROXY"] = os.environ["no_proxy"] = "127.0.0.1"

# --- the stand-in Bale ----------------------------------------------------------------------------
sent, updates, mode = [], [], {"down": 500}
class Bale(BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def answer(self, code, js):
        b = json.dumps(js).encode()
        self.send_response(code); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        u = urllib.parse.urlparse(self.path)
        if not u.path.endswith("/getUpdates"): return self.answer(200, {"ok": True, "result": []})
        offset = int(urllib.parse.parse_qs(u.query).get("offset", ["0"])[0])
        self.answer(200, {"ok": True, "result": [x for x in updates if x["update_id"] >= offset]})
    def do_POST(self):
        js = json.loads(self.rfile.read(int(self.headers["content-length"])) or b"{}")
        chat = str(js.get("chat_id"))
        if not self.path.endswith("/sendMessage"): return self.answer(200, {"ok": True, "result": []})
        if chat == "0": return self.answer(400, {"ok": False, "error_code": 400, "description": "Bad Request: chat not found"})
        if chat == "down" and mode["down"] != 200: return self.answer(500, {"ok": False})
        sent.append((chat, js.get("text")))
        self.answer(200, {"ok": True, "result": {"message_id": 1}})
fake_bale = ThreadingHTTPServer(("127.0.0.1", 0), Bale)
fake_bale.daemon_threads = True
threading.Thread(target=fake_bale.serve_forever, daemon=True).start()
_config = config
def config(path, folder, port):
    _config(path, folder, port)
    path.write_text(path.read_text() + f'[bale]\ntoken = "1:x"\napi_base = "http://127.0.0.1:{fake_bale.server_address[1]}/"\n')
config(cfg, data, PORT)

# --- the site, copies of it, the programs ----------------------------------------------------------
link = lib / "sites" / "site"
BIN = {"old": lib / "versions" / "karb-old-bin", "new": lib / "versions" / "karb-new-bin"}
shutil.copy(OLD, BIN["old"]); shutil.copy(NEW, BIN["new"])
SOURCE = {"old": OLD, "new": NEW}
def point(p):
    if link.is_symlink(): link.unlink()
    link.symlink_to(BIN[p])
def up():
    global cookie
    systemctl("start", "karb@site.service"); assert wait_up(); cookie = login(); assert cookie
def down(): systemctl("stop", "karb@site.service")
def keep(name):
    shutil.rmtree(top / name, True); shutil.copytree(data, top / name, symlinks=True)
def restore(name):
    shutil.rmtree(data); shutil.copytree(top / name, data, symlinks=True)
def hand(sql, args=()):
    k = sqlite3.connect(data / "karb.db"); n = k.execute(sql, args).rowcount; k.commit(); k.close(); return n
def cmd(name, js):
    s, _, b = http("POST", f"/v1/commands/{name}", js, cookie=cookie, ip="198.51.100.9")
    assert s in (200, 201), (name, s, b[:400])
    return json.loads(b) if b else None
def wait(what, query, want, limit=60):
    end = time.time() + limit
    while time.time() < end:
        got = q(query)
        if got == want: return
        time.sleep(0.2)
    raise AssertionError((what, got, want))
def closed_all(): wait("open sessions closed", "SELECT count(*) FROM visit_session WHERE closed = 0", [(0,)])

# --- the rows --------------------------------------------------------------------------------------
VISITS = ["pageview_daily", "visit_session", "visit_daily", "visit_daily_page", "visit_daily_source", "visit_daily_dim",
          "visit_daily_place", "visit_daily_click", "visit_daily_flow"]
NOTICES = ["outbox", "notify_link_codes", "settings", "event_log"]
TABLES = VISITS + NOTICES
TIMES = {"visit_session": {"started_at", "last_at"}, "outbox": {"next_at", "created_at", "sent_at"},
         "notify_link_codes": {"expires_at", "used_at"}, "settings": {"updated_at"}, "event_log": {"at"}}
IDS = {"visit_session": {"id", "key"}, "outbox": {"id"}, "notify_link_codes": {"code"}, "event_log": {"id", "prev_hash", "hash", "entity_id"}}
UUID = re.compile(r"'[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}'")
since = {"seq": 0}
def rows(table, db=None, masked=True):
    """Every row as ((column, type, quoted value), ...). Masked: a time keeps its shape (digits become 9), a random id
    keeps its length (hex digits become x); nothing else is changed."""
    c = sqlite3.connect(f"file:{db or data / 'karb.db'}?mode=ro", uri=True)
    cols = [r[1] for r in c.execute(f'PRAGMA table_info("{table}")')]
    where = f" WHERE seq > {since['seq']}" if table == "event_log" else ""
    order = " ORDER BY seq" if table == "event_log" else ""
    got = []
    for r in c.execute(f'SELECT {", ".join(f"typeof({chr(34)}{x}{chr(34)}), quote({chr(34)}{x}{chr(34)})" for x in cols)} FROM "{table}"{where}{order}'):
        row = []
        for i, x in enumerate(cols):
            t, v = r[2 * i], r[2 * i + 1]
            if masked and t != "null":
                if x in TIMES.get(table, ()): v = re.sub(r"\d", "9", v)
                elif x in IDS.get(table, ()):
                    # an event's entity_id is masked only where it is a random uuid
                    if x != "entity_id" or UUID.fullmatch(v): v = re.sub(r"[0-9a-f]", "x", v)
                elif table == "event_log" and x in ("before", "after"):
                    v = re.sub(r'("(?:expires_at|run_at)":")([^"]*)', lambda m: m[1] + re.sub(r"\d", "9", m[2]), v)
            row.append((x, t, v))
        got.append(tuple(row))
    c.close()
    return got if table == "event_log" else sorted(got)
def dump_(db=None, masked=True): return {t: rows(t, db, masked) for t in TABLES}
def difference(a, b, table):
    x, y = a[table], b[table]
    if x == y: return None
    return (len(x), len(y), [r for r in x if r not in y][:1], [r for r in y if r not in x][:1])
def compare(what, a, b, tables=TABLES):
    for t in tables:
        d = difference(a, b, t)
        check(f"{what}: {t}, {len(a[t])} row(s), column by column with types", d is None, d)

# --- visitors --------------------------------------------------------------------------------------
UA_DESK = "Mozilla/5.0 (X11; Linux x86_64; rv:128.0) Gecko/20100101 Firefox/128.0"
UA_PHONE = "Mozilla/5.0 (Linux; Android 14; Mobile) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/125.0 Mobile Safari/537.36"
def hit(path, ip, ua=UA_DESK, headers=(), body=None, site="same-origin"):
    h = {"sec-fetch-site": site, "user-agent": ua, "x-forwarded-for": ip, **dict(headers)}
    if body is not None: h["content-type"] = "text/plain"
    try:
        with opener.open(urllib.request.Request(BASE + path, data=body, method="GET" if body is None else "POST", headers=h), timeout=30) as r:
            r.read(); return r.status
    except urllib.error.HTTPError as e: return e.code
BEACON = json.dumps({"p": "/contact", "s": 12, "f": 1, "w": 390, "c": [["b", "send"], ["l", "/contact/?x=1"], ["t", "call"]]}).encode()
def yesterday():
    return ((datetime.datetime.now(datetime.timezone.utc) + datetime.timedelta(hours=3, minutes=30)).date() - datetime.timedelta(days=1)).isoformat()
def visits(step):
    got = {}
    down()
    # A session of yesterday that nobody closed, put there by hand (the clock of this machine is not moved).
    y = yesterday()
    assert hand("INSERT INTO visit_session (id, key, day, started_at, last_at, entry_path, exit_path, paths, views, seconds, device) "
                "VALUES ('0123456789abcdef0123456789abcdef', 'fedcba9876543210fedcba9876543210', ?, ?, ?, '/', '/contact', '[\"/\",\"/contact\"]', 2, 40, 'desktop')",
                (y, f"{y}T10:00:00.000Z", f"{y}T10:00:40.000Z")) == 1
    up(); closed_all()
    check(f"{step}: yesterday's session left open is closed into yesterday's totals",
          q("SELECT day, sessions, bounces, session_seconds FROM visit_daily") == [(y, 1, 0, 40)], q("SELECT * FROM visit_daily"))
    statuses = [hit("/", "5.160.1.1", headers=[("referer", "https://www.google.com/")]),
                hit("/contact", "5.160.1.1", headers=[("referer", BASE + "/")]),
                hit("/a/e", "5.160.1.1", body=BEACON),
                hit("/", "203.0.113.50", ua=UA_PHONE),
                hit("/", "203.0.113.51", headers=[("dnt", "1")])]
    check(f"{step}: two page views and a click beacon of one visitor, a one-page visitor, one who asks not to be followed", statuses == [200, 200, 204, 200, 200], statuses)
    down(); got["open"] = dump_(); up(); closed_all(); down(); got["closed"] = dump_(); up()
    statuses = [hit("/nothing-here", "203.0.113.60"), hit("/", "203.0.113.61", ua="Googlebot/2.1 (+http://www.google.com/bot.html)"),
                hit("/robots.txt", "203.0.113.62"), hit("/a/e", "203.0.113.63", body=BEACON, site="cross-site"),
                hit("/a/e", "203.0.113.64", ua="Googlebot/2.1", body=BEACON), hit("/dashboard", "203.0.113.65")]
    check(f"{step}: a missing page, a search robot, robots.txt, another site's beacon, a robot's beacon, the dashboard", statuses == [404, 200, 200, 403, 204, 404], statuses)
    down(); got["ignored"] = dump_(); up()
    for t in VISITS:
        d = difference(got["closed"], got["ignored"], t)
        check(f"{step}: those addresses add nothing to {t}", d is None, d)
    return got

# --- notices ---------------------------------------------------------------------------------------
def notify(value):
    v = q("SELECT version FROM settings WHERE \"group\" = 'notify'")
    cmd("settings.update", {"group": "notify", "version": v[0][0] if v else 0, "value": value})
def form(n):
    s, _, page_ = http("GET", "/contact", ip=f"203.0.113.{100 + n}")
    assert s == 200
    f = owner.fill_form(page_, "contact", "contact", n)
    assert f, page_[-800:]
    followed = "SELECT count(*) FROM event_log WHERE event = 'job_once.scheduled'"
    before = q(followed)[0][0]
    s, _, b = http("POST", "/f/contact/contact", form=f, ip=f"203.0.113.{100 + n}")
    assert s == 303, (s, b[:400])
    # the lead's follow-up job is scheduled by a scan that runs every few seconds; wait for it, so the log's order is the same in every run
    wait("follow-up", followed, [(before + 1,)])
def notices(step):
    phone = "09120000001"
    notify({"bale_chat_id": None, "sms_phone": phone})
    code = cmd("notify.link_code", {})["code"]
    wrong = "111111" if code != "111111" else "222222"
    msg = lambda n, text: {"update_id": n, "message": {"message_id": n, "chat": {"id": 555, "type": "private"}, "from": {"id": 555}, "text": text}}
    updates[:] = [msg(1, wrong), msg(2, code)]
    wait("link message sent", "SELECT status FROM outbox WHERE recipient = '555'", [("sent",)])
    updates[:] = []
    linked = q("SELECT json_extract(value, '$.bale_chat_id') FROM settings WHERE \"group\" = 'notify'")
    cause = q("SELECT event, actor_kind, cause FROM event_log WHERE cause = 'notify:link' ORDER BY seq")
    info(f"{step}: events with the link's cause: {cause}")
    check(f"{step}: the code sent to the stand-in links chat 555, one wrong code counted, the events carry the cause notify:link",
          linked == [("555",)] and q("SELECT misses, used_at IS NOT NULL FROM notify_link_codes") == [(1, 1)] and len(cause) >= 1, (linked, cause))
    form(1)
    wait("sent", "SELECT count(*) FROM outbox WHERE recipient = '555' AND status = 'sent'", [(2,)])
    notify({"bale_chat_id": "0", "sms_phone": None}); form(2)
    wait("failed", "SELECT status FROM outbox WHERE recipient = '0'", [("failed",)])
    notify({"bale_chat_id": "down", "sms_phone": None}); form(3)
    wait("retry", "SELECT status, attempts FROM outbox WHERE recipient = 'down'", [("pending", 1)])
    check(f"{step}: two sent, one waiting for SMS (no SMS provider), one failed for good, one waiting to be tried again",
          q("SELECT channel, recipient, status, attempts FROM outbox ORDER BY channel, recipient, status") ==
          [("bale", "0", "failed", 1), ("bale", "555", "sent", 1), ("bale", "555", "sent", 1), ("bale", "down", "pending", 1), ("sms", phone, "pending", 0)],
          q("SELECT channel, recipient, status, attempts FROM outbox ORDER BY channel, recipient, status"))
    wait_s = q("SELECT (julianday(next_at) - julianday(created_at)) * 86400 FROM outbox WHERE recipient = 'down'")[0][0]
    check(f"{step}: the retry is set about half a minute ahead", 25 <= wait_s <= 90, wait_s)

# --- the reports -----------------------------------------------------------------------------------
REPORTS = ["/v1/analytics", "/v1/bazdid/overview", "/v1/bazdid/pages", "/v1/bazdid/sources", "/v1/bazdid/devices",
           "/v1/bazdid/places", "/v1/bazdid/clicks", "/v1/bazdid/paths", "/v1/settings/notify", "/v1/outbox/failures", "/v1/entities/lead"]
def reads():
    got = {}
    today = datetime.date.fromisoformat(yesterday()) + datetime.timedelta(days=1)
    for p in REPORTS:
        if p.startswith("/v1/bazdid/"): p = f"{p}?from={yesterday()}&to={today.isoformat()}"
        s, _, b = http("GET", p, cookie=cookie, ip="198.51.100.9")
        got[p.split("?")[0]] = (s, json.loads(b) if s == 200 else b[:200])
    # v0.18.49 adds "unknown" to each failed send. None of these failures is an unanswered one: the added
    # field must be false, and is taken out so that everything else is still compared whole.
    s, js = got["/v1/outbox/failures"]
    if s == 200:
        said = [f.pop("unknown") for f in js["items"] if "unknown" in f]
        if said: check("the added field of the failed sends is false on a send that was answered", not any(said), said)
    return got

# --- the run ---------------------------------------------------------------------------------------
info(f"old {run(OLD, '--version').stdout.strip()}, new {run(NEW, '--version').stdout.strip()}")
point("old")
assert run(OLD, "migrate", "--config", str(cfg)).returncode == 0
assert run(OLD, "user", "add", "--username", "owner", "--role", "admin", "--config", str(cfg), inp=PW + "\n").returncode == 0
up()
def make(kind, d): return cmd(f"{kind}.create", {"data": d})
for m in ("leads",): cmd("modules.set_enabled", {"module": m, "enabled": True})
make("page", {"slug": "home", "title": "خانه", "published": True, "doc": {"sections": [{"blocks": [{"id": "t", "type": "text", "props": {"markdown": "متن"}}]}]}})
make("page", {"slug": "contact", "title": "تماس", "published": True, "doc": {"sections": [{"blocks": [{"id": "contact", "type": "form", "props": {"title": "فرم", "target": "lead", "submit_label": "بفرست"}}]}]}})
down()
since["seq"] = q("SELECT max(seq) FROM event_log")[0][0]
keep("seed")

made = {}
for p in ("old", "new"):
    print(f"== the same actions with the {p} program on a copy of the site", flush=True)
    restore("seed"); point(p); mode["down"] = 500; up()
    made[p] = visits(p)
    notices(p)
    down()
    made[p]["end"] = dump_()
    assert hand("UPDATE outbox SET next_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now', '+1 day') WHERE recipient = 'down' AND status = 'pending'") == 1
    keep(f"after-{p}")
    check(f"{p}: audit verify", audit(SOURCE[p])[0] == 0, audit(SOURCE[p]))

print("== the old program's rows against the new program's rows (times and random ids masked by name)", flush=True)
info("masked times " + str({k: sorted(v) for k, v in TIMES.items()}) + ", random ids " + str({k: sorted(v) for k, v in IDS.items()}) + ", expires_at and run_at inside event before/after")
for moment, words, tables in (("open", "a page view and a click, sessions still open", VISITS), ("closed", "after the sessions are closed", VISITS),
                              ("ignored", "after the addresses that are not counted", VISITS), ("end", "after the notices", TABLES)):
    compare(words, made["old"][moment], made["new"][moment], tables)

# one planted difference per table: a copy of the new program's database, one change, and the comparison must say so
PLANTS = {"pageview_daily": "UPDATE pageview_daily SET views = views + 1 WHERE path = '/contact'",
          "visit_session": "UPDATE visit_session SET seconds = seconds + 1 WHERE seconds = 40",
          "visit_daily": "UPDATE visit_daily SET bounces = bounces + 1",
          "visit_daily_page": "UPDATE visit_daily_page SET exits = exits + 1 WHERE path = '/contact'",
          "visit_daily_source": "UPDATE visit_daily_source SET kind = 'x' WHERE host = 'www.google.com'",
          "visit_daily_dim": "UPDATE visit_daily_dim SET views = views + 1 WHERE dim = 'screen'",
          "visit_daily_place": "UPDATE visit_daily_place SET visitors = visitors + 1 WHERE country = 'IR'",
          "visit_daily_click": "DELETE FROM visit_daily_click WHERE target = 'send'",
          "visit_daily_flow": "UPDATE visit_daily_flow SET sessions = CAST(sessions AS REAL) + 0.5",
          "outbox": "UPDATE outbox SET attempts = attempts + 1 WHERE status = 'failed'",
          "notify_link_codes": "UPDATE notify_link_codes SET misses = 0",
          "settings": "UPDATE settings SET version = version + 1 WHERE \"group\" = 'notify'",
          "event_log": "UPDATE event_log SET cause = 'planted' WHERE cause = 'notify:link'"}
for t, sql in PLANTS.items():
    copy = top / "planted.db"
    for f in (copy, Path(str(copy) + "-wal"), Path(str(copy) + "-shm")): f.unlink(missing_ok=True)
    a = sqlite3.connect(top / "after-new" / "karb.db"); b = sqlite3.connect(copy); a.backup(b); a.close()
    b.execute("DROP TRIGGER IF EXISTS event_log_no_update"); n = b.execute(sql).rowcount; b.commit(); b.close()
    planted = dict(made["new"]["end"]); planted[t] = rows(t, copy)
    # the plant is put on the end state; the hand-set retry time is a masked column
    d = difference(made["old"]["end"], planted, t)
    check(f"plant in {t} ({n} row(s): {sql.split(' WHERE')[0]}) is seen", n >= 1 and d is not None, (n, d))

# the same stopped site, restarted by its own program or carried to the other one by karb-ctl upgrade
def carried(frm, to, tag):
    what = {"old": "update", "new": "way back"}[frm]
    print(f"== {what}: the {frm} program's rows, restarted by the {frm} program and by the {to} one after karb-ctl upgrade", flush=True)
    restore(f"after-{frm}"); point(frm); mode["down"] = 500; up(); closed_all(); same_reads = reads(); down(); stayed = dump_(masked=False)
    restore(f"after-{frm}"); point(frm)
    assert ctl("upgrade", "site", SOURCE[to], tag) == 0
    down(); up(); closed_all(); got = reads(); down(); moved = dump_(masked=False)
    compare(f"{what}: rows exactly (nothing masked)", stayed, moved)
    for p in REPORTS:
        check(f"{what}: GET {p} reads the same", same_reads[p] == got[p] and got[p][0] == 200, (same_reads[p], got[p]))
    if frm == "old":
        planted = dict(moved); planted["visit_daily"] = [r for r in moved["visit_daily"]][1:]
        check("plant: a day's totals row taken out of the carried rows is seen", difference(stayed, planted, "visit_daily") is not None)
    mode["down"] = 200
    assert hand("UPDATE outbox SET next_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') WHERE recipient = 'down' AND status = 'pending'") == 1
    before = len(sent)
    up()
    wait("waiting notice", "SELECT status, attempts FROM outbox WHERE recipient = 'down'", [("sent", 2)])
    check(f"{what}: the notice the {frm} program left waiting is sent once by the {to} one",
          [c for c, _ in sent[before:]] == ["down"] and q("SELECT status FROM outbox WHERE channel = 'sms'") == [("pending",)], sent[before:])
    check(f"{what}: audit verify", audit(SOURCE[to])[0] == 0, audit(SOURCE[to]))
    down()
carried("old", "new", "up")
carried("new", "old", "back")
info(f"checks: {counts}")
sys.exit(1 if counts["FAIL"] else 0)
