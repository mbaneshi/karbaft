import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
OUT.mkdir(parents=True, exist_ok=True)
NOW = datetime.datetime.now(datetime.timezone.utc)
TODAY = (NOW + datetime.timedelta(hours=3, minutes=30)).date()
def day(n): return (TODAY + datetime.timedelta(days=n)).isoformat()
KINDS = ["channel_profile", "post"]
os.environ["NO_PROXY"] = os.environ["no_proxy"] = "127.0.0.1"
calls = []
class Bale(BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def answer(self, code, js):
        b = json.dumps(js).encode()
        try:
            self.send_response(code); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
        except OSError: pass
    def do_GET(self): self.answer(200, {"ok": True, "result": []})
    def do_POST(self):
        js = json.loads(self.rfile.read(int(self.headers["content-length"])) or b"{}")
        chat = str(js.get("chat_id"))
        if not self.path.endswith("/sendMessage"): return self.answer(200, {"ok": True, "result": []})
        calls.append((chat, js.get("text")))
        if chat == "0": return self.answer(400, {"ok": False, "error_code": 400, "description": "Bad Request: chat not found"})
        if chat == "down": return self.answer(500, {"ok": False})
        if chat == "slow": time.sleep(8)
        if chat == "hang": time.sleep(40)
        self.answer(200, {"ok": True, "result": {"message_id": 1}})
fake_bale = ThreadingHTTPServer(("127.0.0.1", 0), Bale)
fake_bale.daemon_threads = True
threading.Thread(target=fake_bale.serve_forever, daemon=True).start()
BALE = f'[bale]\ntoken = "1:x"\napi_base = "http://127.0.0.1:{fake_bale.server_address[1]}/"\n'
_config = config
def config(path, folder, port):
    _config(path, folder, port)
    path.write_text(path.read_text() + BALE)
config(cfg, data, PORT)
def req(method, path, js=None, form=None, ip="198.51.100.9", anon=False):
    s, h, b = http(method, path, js=js, form=form, cookie=None if anon else cookie, ip=ip)
    return s, h, b
def cmd(name, js):
    s, _, b = req("POST", f"/v1/commands/{name}", js)
    try: return s, json.loads(b)
    except ValueError: return s, b[:300]
def must(name, js):
    s, b = cmd(name, js)
    assert s in (200, 201, 202, 204), (name, s, b)
    return b
def make(kind, data): return must(f"{kind}.create", {"data": data})["id"]
def item(kind, id_):
    s, _, b = req("GET", f"/v1/entities/{kind}/{id_}")
    assert s == 200, (kind, s, b[:200])
    return json.loads(b)
def put(kind, id_, **changes):
    now = item(kind, id_)
    s, _, b = req("PUT", f"/v1/entities/{kind}/{id_}", js={"data": {**now["data"], **changes}, "version": now["version"]})
    return s, b[:300]

def post(slug, published=True, text="متن"):
    return make("post", {"slug": slug, "title": f"عنوان {slug}", "body": f"{text} {slug}", "published": published})

def handle(h):
    row = entities("channel_profile")[0]
    must("channel_profile.update", {"id": row["id"], "data": {"channel": "bale", "handle": h, "voice": "", "enabled": True}, "version": row["version"]})

def states():
    s, b = cmd("content.publication.list", {})
    assert s == 200, (s, b)
    return {(i["post_id"], i["channel"]): i["state"] for i in b["items"]}

def wait_state(post_id, want, limit=90, channel="bale"):
    for _ in range(limit * 2):
        got = states().get((post_id, channel))
        if got == want: return got
        time.sleep(0.5)
    return states().get((post_id, channel))

def base():
    ids = {}
    s, b = cmd("modules.set_enabled", {"module": "content", "enabled": True})
    assert s == 200, (s, b)
    make("channel_profile", {"channel": "bale", "handle": "777", "voice": "", "enabled": True})
    for k in "abcdehx": ids[k] = post(k)
    for k in "fgij": ids[k] = post(k, published=False)
    ids["miss_bale"] = must("content.plan.add", {"post_id": ids["h"], "channel": "bale", "day": day(0)})["id"]
    ids["miss_site"] = must("content.plan.add", {"post_id": ids["i"], "channel": "site", "day": day(0)})["id"]
    return ids

def scenario(ids, restart):
    said = []
    def say(what, value): said.append((what, value))
    def do(what, name, js): r = cmd(name, js); say(what, r); return r[1]
    version = lambda k: item("post", ids[k])["version"]
    # the plan: planned
    a = do("plan a on bale today", "content.plan.add", {"post_id": ids["a"], "channel": "bale", "day": day(0)})["id"]
    f = do("plan draft f on site tomorrow", "content.plan.add", {"post_id": ids["f"], "channel": "site", "day": day(1)})["id"]
    b = do("plan b on bale", "content.plan.add", {"post_id": ids["b"], "channel": "bale", "day": day(2)})["id"]
    c = do("plan c on bale, next week", "content.plan.add", {"post_id": ids["c"], "channel": "bale", "day": day(9)})["id"]
    do("plan g on site", "content.plan.add", {"post_id": ids["g"], "channel": "site", "day": day(0)})
    do("plan e on bale", "content.plan.add", {"post_id": ids["e"], "channel": "bale", "day": day(0)})
    for what, js in (("past day", {"post_id": ids["d"], "channel": "bale", "day": day(-1)}), ("no date", {"post_id": ids["d"], "channel": "bale", "day": "x"}),
                     ("30 February", {"post_id": ids["d"], "channel": "bale", "day": "2027-02-30"}), ("twice", {"post_id": ids["a"], "channel": "bale", "day": day(1)}),
                     ("published on site", {"post_id": ids["a"], "channel": "site", "day": day(1)}), ("no such post", {"post_id": "0190aaaa-0000-7000-8000-000000000000", "channel": "bale", "day": day(1)}),
                     ("no such channel", {"post_id": ids["d"], "channel": "x", "day": day(1)})):
        do(f"add refused: {what}", "content.plan.add", js)
    # moved, cancelled
    do("move a", "content.plan.move", {"id": a, "day": day(3)})
    do("move to a past day", "content.plan.move", {"id": a, "day": day(-1)})
    do("move, no such row", "content.plan.move", {"id": "0190aaaa-0000-7000-8000-000000000000", "day": day(1)})
    do("cancel c", "content.plan.cancel", {"id": c})
    do("cancel c again", "content.plan.cancel", {"id": c})
    do("week, this one", "content.plan.week", {})
    do("week, next", "content.plan.week", {"day": day(9)})
    do("week, a bad day", "content.plan.week", {"day": "x"})
    # sent
    do("send a", "content.post.send", {"post_id": ids["a"], "post_version": version("a")})
    say("a ends", wait_state(ids["a"], "sent"))
    do("send a again", "content.post.send", {"post_id": ids["a"], "post_version": version("a")})
    do("send draft", "content.post.send", {"post_id": ids["j"], "post_version": version("j")})
    do("send, old version", "content.post.send", {"post_id": ids["d"], "post_version": 99})
    do("send, empty text", "content.post.send", {"post_id": ids["d"], "post_version": version("d"), "text": "  "})
    do("send, too long", "content.post.send", {"post_id": ids["d"], "post_version": version("d"), "text": "a" * 4097})
    handle("0")
    do("send b, channel refuses", "content.post.send", {"post_id": ids["b"], "post_version": version("b")})
    say("b ends", wait_state(ids["b"], "refused"))
    handle("down")
    do("send x, no answer", "content.post.send", {"post_id": ids["x"], "post_version": version("x"), "text": "متن دیگر"})
    say("x ends", wait_state(ids["x"], "unclear"))
    do("send x, unclear, without again", "content.post.send", {"post_id": ids["x"], "post_version": version("x")})
    handle("777")
    do("send x again", "content.post.send", {"post_id": ids["x"], "post_version": version("x"), "again": True})
    say("x ends now", wait_state(ids["x"], "sent"))
    do("send b after the refusal", "content.post.send", {"post_id": ids["b"], "post_version": version("b")})
    say("b ends now", wait_state(ids["b"], "sent"))
    # a post taken back while it waits does not go
    handle("slow")
    do("send c (slow answer)", "content.post.send", {"post_id": ids["c"], "post_version": version("c")})
    say("c is on its way", wait_state(ids["c"], "sending"))
    do("send e, queued behind it", "content.post.send", {"post_id": ids["e"], "post_version": version("e")})
    say("e taken back", put("post", ids["e"], published=False)[0])
    say("c ends", wait_state(ids["c"], "sent"))
    say("e ends", wait_state(ids["e"], "refused"))
    # a send whose answer never comes: the program is stopped mid-send and the claim runs out
    handle("hang")
    do("send d (answer never comes)", "content.post.send", {"post_id": ids["d"], "post_version": version("d")})
    say("d is on its way", wait_state(ids["d"], "sending"))
    for _ in range(40):
        if any(chat == "hang" and text.endswith(" d") for chat, text in calls[-3:]): break
        time.sleep(0.5)
    restart()
    say("d after the restart", states().get((ids["d"], "bale")))
    say("d after the claim ran out", wait_state(ids["d"], "unclear", limit=200))
    handle("777")
    # published on the website: recorded from the log by the module's subscription
    say("publish draft f", put("post", ids["f"], published=True)[0])
    say("f recorded", wait_state(ids["f"], "published", channel="site"))
    say("edit published f", put("post", ids["f"], body="متن تازه")[0])
    say("take f back", put("post", ids["f"], published=False)[0])
    say("publish f again", put("post", ids["f"], published=True)[0])
    time.sleep(8)
    if PLANT == "answers" and NEW_SIDE:
        k = sqlite3.connect(data / "karb.db"); assert k.execute("UPDATE content_plan SET day = ? WHERE id = ?", (day(4), a)).rowcount == 1; k.commit(); k.close()
        info("PLANTED answers: a plan moved behind the program's back")
    do("week at the end", "content.plan.week", {})
    do("publications of x", "content.publication.list", {"post_id": ids["x"]})
    do("publications, all", "content.publication.list", {})
    say("bale was asked", sorted(calls)); calls.clear()
    return said

def reads():
    got = {}
    for k in KINDS:
        s, _, b = req("GET", f"/v1/entities/{k}?limit=200")
        got[k] = (s, json.loads(b)["items"] if s == 200 else b)
    for name, js in (("content.plan.week", {}), ("content.plan.week ", {"day": day(9)}), ("content.publication.list", {})):
        got[name + json.dumps(js)] = cmd(name.strip(), js)
    for path in ("/blog", "/blog/f", "/blog/a", "/blog/e", "/sitemap.xml", "/feed.xml"):
        s, h, b = req("GET", path, anon=True)
        got["GET " + path] = (s, h.get("location"), scrub(b))
    return got

def scrub(b): return re.sub(r'(nonce="|name="(?:token|qv|key|_csrf)" value=")[^"]*', r"\1X", b)

def settle(folder):
    """Waits until the background jobs have written nothing new for 45 seconds."""
    last, since = None, time.time()
    for _ in range(600):
        n = q("SELECT count(*) FROM event_log", db=folder / "karb.db")[0][0]
        if n != last: last, since = n, time.time()
        elif time.time() - since >= 45: return
        time.sleep(1)
    raise AssertionError("the jobs never settled")

def normaliser():
    seen_ = {}
    def one(kind, m): return seen_.setdefault((kind, m), f"<{kind}{sum(1 for k, _ in seen_ if k == kind) + 1}>")
    def norm(text):
        text = re.sub(r"[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[0-9a-f]{4}-[0-9a-f]{12}", lambda m: one("id", m[0]), text)
        text = re.sub(r"(?<![0-9a-zA-Z])[0-9a-f]{12,}(?![0-9a-zA-Z])", lambda m: one(f"hex{len(m[0])}", m[0]), text)
        text = re.sub(r"\d{4}-\d\d-\d\d[T ]\d\d:\d\d(:\d\d(\.\d+)?)?(Z|[+-]\d\d:\d\d)?", lambda m: "<time " + re.sub(r"\d", "d", m[0]) + ">", text)
        return text
    return norm

# seq: the order of the log; command rows are compared in that order anyway, and a background job writes at any moment
SKIP = {"event_log": {"hash", "prev_hash", "seq"}}
def rows(db):
    """table -> list of rows, each column as (name, type, normalised quoted value)."""
    c = sqlite3.connect(f"file:{db}?mode=ro", uri=True)
    norm, out_ = normaliser(), {}
    names = [r[0] for r in c.execute("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name")]
    for t in names:
        if not (t.startswith(("content_", "site_post")) or t in ("outbox", "event_log")): continue
        cols = [r[1] for r in c.execute(f'PRAGMA table_info("{t}")') if r[1] not in SKIP.get(t, ())]
        q_ = ", ".join(f'typeof("{x}"), quote("{x}")' for x in cols)
        raw = list(c.execute(f'SELECT {q_} FROM "{t}" ORDER BY rowid'))
        row_of = lambda r, n_: [(x, r[2 * i], n_(r[2 * i + 1])) for i, x in enumerate(cols)]
        if t != "event_log":
            out_[t] = [row_of(r, norm) for r in raw]
            continue
        # The log: what commands wrote, in order; what background jobs wrote comes at any moment
        # between them, so it is compared as a set, every id and time blanked.
        k_ = 2 * cols.index("actor_kind") + 1
        def blank(v):
            v = re.sub(r"(sub:[\w.]+:)\d+", r"\1N", v)
            v = re.sub(r":d\d+", ":dN", v)
            return re.sub(r"<(id|hex\d+)\d*>", r"<\1>", normaliser()(v))
        out_["event_log"] = [row_of(r, norm) for r in raw if r[k_] != "'system'"]
        out_["event_log (background jobs)"] = sorted((row_of(r, blank) for r in raw if r[k_] == "'system'"), key=repr)
    c.close()
    return out_

def serve(folder, binary, label):
    port = free_port()
    conf = top / f"{label}.toml"
    config(conf, folder, port)
    log = open(top / f"{label}.log", "a")
    p = subprocess.Popen([binary, "serve", "--config", str(conf)], stdout=log, stderr=log)
    at["url"] = f"http://127.0.0.1:{port}"
    assert wait_up(), (top / f"{label}.log").read_text()[-2000:]
    return p
def stop(p): p.terminate(); p.wait(30)

info(f"old {run(OLD, '--version').stdout.strip()}, new {run(NEW, '--version').stdout.strip()}, plant {PLANT or 'none'}")
shutil.copy(OLD, lib / "versions" / "karb-old-bin")
(lib / "sites" / "site").symlink_to(lib / "versions" / "karb-old-bin")
assert run(OLD, "migrate", "--config", str(cfg)).returncode == 0
assert run(OLD, "user", "add", "--username", "owner", "--role", "admin", "--config", str(cfg), inp=PW + "\n").returncode == 0
systemctl("start", "karb@site.service"); assert wait_up(); cookie = login()
ids = base()
settle(data)
systemctl("stop", "karb@site.service")
k = sqlite3.connect(data / "karb.db")
assert k.execute("UPDATE content_plan SET day = ? WHERE id IN (?, ?)", (day(-2), ids["miss_bale"], ids["miss_site"])).rowcount == 2
k.commit(); k.close()
folder_a = top / "folder-a"
shutil.copytree(data, folder_a)

print("== A. the input given to the OLD program", flush=True)
NEW_SIDE = False
running = [serve(folder_a, OLD, "a")]; cookie = login()
def restart_a():
    global cookie
    running[0].kill(); running[0].wait(30)
    running[0] = serve(folder_a, OLD, "a"); cookie = login()
said_a = scenario(ids, restart_a); settle(folder_a); read_a = reads(); stop(running[0])
rows_a = rows(folder_a / "karb.db")

print("== B. the same input given to the NEW program (after karb-ctl upgrade)", flush=True)
at["url"] = BASE
assert ctl("upgrade", "site", NEW, "new") == 0
systemctl("stop", "karb@site.service"); systemctl("start", "karb@site.service"); assert wait_up(); cookie = login()
NEW_SIDE = True
def restart_b():
    global cookie
    os.kill(int((top / "serve.pid").read_text()), 9); time.sleep(1); (top / "serve.pid").unlink()
    systemctl("start", "karb@site.service"); assert wait_up(); cookie = login()
said_b = scenario(ids, restart_b); settle(data); read_b = reads()
systemctl("stop", "karb@site.service")
if PLANT == "rows":
    k = sqlite3.connect(data / "karb.db")
    assert k.execute("UPDATE content_publication SET claimed_at = CAST(claimed_at AS BLOB) WHERE rowid = (SELECT min(rowid) FROM content_publication WHERE claimed_at IS NOT NULL)").rowcount == 1
    assert k.execute("UPDATE content_plan SET created_at = replace(created_at, 'Z', '+00:00') WHERE rowid = (SELECT max(rowid) FROM content_plan)").rowcount == 1
    k.commit(); k.close(); info("PLANTED rows: one time as blob, one time in another spelling")
rows_b = rows(data / "karb.db")

print("== back: karb-ctl upgrade with the old program; it reads what the new one wrote", flush=True)
if PLANT == "readback":
    k = sqlite3.connect(data / "karb.db")
    assert k.execute("DELETE FROM content_publication WHERE rowid = (SELECT max(rowid) FROM content_publication)").rowcount == 1
    k.commit(); k.close(); info("PLANTED readback: one publication row deleted")
assert ctl("upgrade", "site", OLD, "back") == 0
systemctl("stop", "karb@site.service"); systemctl("start", "karb@site.service"); assert wait_up(); cookie = login()
read_back = reads()
check("audit verify (old, on what the new program wrote)", audit(OLD)[0] == 0, audit(OLD))

print("== the comparisons", flush=True)
def diff_text(a, b):
    i = next((i for i, (x, y) in enumerate(zip(a, b)) if x != y), min(len(a), len(b)))
    return f"«{a[max(0, i - 80):i + 120]}» / «{b[max(0, i - 80):i + 120]}»"
# 1. answers
na, nb = normaliser(), normaliser()
a_txt = [(w, na(json.dumps(v, ensure_ascii=False))) for w, v in said_a]
b_txt = [(w, nb(json.dumps(v, ensure_ascii=False))) for w, v in said_b]
bad = [w for (w, x), (w2, y) in zip(a_txt, b_txt) if (w, x) != (w2, y)]
for (w, x), (w2, y) in zip(a_txt, b_txt):
    if (w, x) != (w2, y): info(f"  answer differs: {w}: {diff_text(x, y)}")
check(f"answers to the same input are the same ({len(a_txt)} steps)", not bad and len(a_txt) == len(b_txt), bad)
ra = {k: na(json.dumps(v, ensure_ascii=False)) for k, v in read_a.items() }
rb = {k: nb(json.dumps(v, ensure_ascii=False)) for k, v in read_b.items() }
bad = sorted(k for k in set(ra) | set(rb) if ra.get(k) != rb.get(k))
for k in bad: info(f"  read differs A/B: {k}: {diff_text(ra.get(k, ''), rb.get(k, ''))}")
check(f"records, views and public pages read the same after old-written and new-written ({len(ra)})", not bad, bad)
# 2. stored rows
total, bad = 0, []
for t in sorted(set(rows_a) | set(rows_b)):
    a_, b_ = rows_a.get(t, []), rows_b.get(t, [])
    total += max(len(a_), len(b_))
    info(f"table {t}: {len(a_)} rows (old writes) / {len(b_)} rows (new writes)")
    if len(a_) != len(b_): bad.append(f"{t}: {len(a_)} / {len(b_)} rows")
    for n, (x, y) in enumerate(zip(a_, b_)):
        for (col, tx, vx), (_, ty, vy) in zip(x, y):
            if (tx, vx) != (ty, vy): bad.append(f"{t} row {n + 1} column {col}: {tx}/{ty} {diff_text(vx, vy)}")
for line in bad[:30]: info("  stored differs: " + line)
check(f"stored rows are the same, column by column with types ({total} rows)", not bad, f"{len(bad)} differences")
# 3. the old program reads what the new one wrote
strip = lambda v: json.dumps(v, ensure_ascii=False, sort_keys=True)
bad = sorted(k for k in set(read_b) | set(read_back) if strip(read_b.get(k)) != strip(read_back.get(k)))
for k in bad: info(f"  old reads otherwise: {k}: {diff_text(strip(read_b.get(k)), strip(read_back.get(k)))}")
check(f"the old program reads what the new one wrote as the new one served it ({len(read_b)} reads)", not bad, bad)
import pickle
(OUT / "kept.pickle").write_bytes(pickle.dumps((said_a, said_b, read_a, read_b, read_back, rows_a, rows_b)))
info(f"checks: {counts}")
sys.exit(1 if counts["FAIL"] else 0)
