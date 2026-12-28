#!/usr/bin/env python3
"""Run inside a throwaway host: v0.18.35 -> new -> back with `karb-ctl upgrade` of the old program -> forward."""
import datetime, difflib, hashlib, json, os, re, shutil, sqlite3, subprocess, sys, time, urllib.parse
from pathlib import Path
from http.client import HTTPConnection
sys.path.insert(0, "/opt/drive"); import upgrade_owner as owner

SITE, HOST, PORT = "karbaft", "karbaft.rehearsal.test", 8100
F = "f." + "leads.appointments.shop.licenses.journeys.redirects.seo.aliases.content"
OLDL, NEWL = f"v0.18.35-{F}", f"v0.18.36-{F}"
DB = Path(f"/var/lib/private/karb/{SITE}/karb.db")
DATA = DB.parent
CFG = f"/etc/karb/{SITE}.toml"
PW = "Test-only-password-1"
cookie = None
os.umask(0o022)  # as under sudo on a host; docker exec is looser
problems = []

def say(*a): print(*a, flush=True)
def check(what, ok, detail=""):
    say(("PASS " if ok else "FAIL ") + what + ("" if ok else f"  [{str(detail)[:500]}]"))
    if not ok: problems.append(what)
    return ok
def sh(*cmd, inp=None, quiet=False):
    r = subprocess.run(cmd, capture_output=True, text=True, input=inp, timeout=900)
    if not quiet:
        say("$ " + " ".join(cmd).replace(F, "F"))
        for line in (r.stdout + r.stderr).strip().splitlines()[-14:]: say("    " + line.replace(F, "F")[:220])
        say(f"    -> exit {r.returncode}")
    return r.returncode, r.stdout + r.stderr

def http_(method, path, js=None, form=None, cookie=None, ip="198.51.100.7", raw=None, bearer=None):
    h = {"host": HOST, "x-forwarded-proto": "https", "x-forwarded-for": ip, "origin": f"https://{HOST}", "sec-fetch-site": "same-origin"}
    body = None
    if js is not None: body, h["content-type"] = json.dumps(js).encode(), "application/json"
    if form is not None: body, h["content-type"] = urllib.parse.urlencode(form).encode(), "application/x-www-form-urlencoded"
    if raw is not None: body, h["content-type"] = raw, "text/plain"
    if cookie: h["cookie"] = cookie
    if bearer: h["authorization"] = f"Bearer {bearer}"
    c = HTTPConnection("127.0.0.1", PORT, timeout=30)
    c.request(method, urllib.parse.quote(path, safe="/?&=%-._~#+,;:@!$'()*"), body, h)
    r = c.getresponse()
    return r.status, r.headers, r.read().decode("utf-8", "replace")
def http(method, path, js=None, form=None, cookie=None, ip=None, raw=None, bearer=None):
    return http_(method, path, js, form, cookie, ip or "198.51.100.7", raw, bearer)
def login():
    global cookie
    s, h, b = http("POST", "/v1/auth/login", js={"username": "owner", "password": PW})
    cookie = h.get_all("set-cookie")[0].split(";")[0] if s in (200, 204) else None
    return cookie
def ok(method, path, js=None, raw=None):
    s, _, b = http(method, path, js=js, cookie=cookie, raw=raw)
    if s not in (200, 201, 202, 204): raise SystemExit(f"drive: {method} {path} answered {s}: {b[:400]}")
    return json.loads(b) if b else None
def command(name, js): return ok("POST", f"/v1/commands/{name}", js)
def entities(kind):
    s, _, b = http("GET", f"/v1/entities/{kind}?limit=200", cookie=cookie)
    return json.loads(b)["items"] if s == 200 else None

def walk(node, type_):
    if isinstance(node, dict):
        if node.get("type") == type_ and node.get("id"): yield node["id"]
        for v in node.values(): yield from walk(v, type_)
    elif isinstance(node, list):
        for v in node: yield from walk(v, type_)
def find(type_):
    return next(((i["data"]["slug"], b) for i in entities("page") if i["data"].get("published") for b in walk(i["data"]["doc"], type_)), None)
def path_of(slug): return "/" if slug == "home" else "/" + slug

taken = [int(time.time()) % 700]
def book():
    slug, block = find("booking"); taken[0] += 1; n = taken[0]
    services, providers = [i["id"] for i in entities("service")], [i["id"] for i in entities("provider")]
    for service in services[:4]:
        for provider in providers[:3]:
            for ahead in range(2, 30):
                day = (datetime.date.today() + datetime.timedelta(days=ahead)).isoformat()
                s, _, page = http("GET", f"{path_of(slug)}?s={service}&p={provider}&d={day}", ip="198.51.100.20")
                token = re.search(r'<button name="token" value="([^"]*)"', page) if s == 200 else None
                if not token: continue
                form = {"token": token.group(1), "name": f"مشتری {n}", "mobile": f"0912555{n:04d}", "s": service, "p": provider, "d": day, "website": ""}
                s, h, _ = http("POST", f"/b/{slug}/{block}/hold", form=form, ip=f"203.0.113.{100 + n % 150}")
                if s == 409: continue
                return s == 303 and "/done/" in (h.get("location") or ""), f"{s} {h.get('location')}"
    return False, "no free time"
def enquiry(n):
    slug, block = find("form")
    html_ = http("GET", path_of(slug), ip=f"203.0.113.{n}")[2]
    s, _, b = http("POST", f"/f/{slug}/{block}", form=owner.fill_form(html_, slug, block, n) or {}, ip=f"203.0.113.{n}")
    return s == 303, f"{s} {b[:200]}"
def seed_shop():
    cat = command("shop_category.create", {"data": {"name": "لوازم", "slug": "things", "position": 1, "attributes": [], "published": True}})
    command("shop_product.create", {"data": {"name": "قاب", "slug": "case", "code": "C1", "category": cat["id"], "price_rial": 2500000,
                                             "in_stock": True, "photos": [], "description": "", "attributes": [], "published": True}})
    command("shop_delivery_method.create", {"data": {"name": "پیک", "price_rial": 600000, "position": 1, "active": True}})
    settings = {"key": "site", "on_delivery": True, "card": True, "card_number": "6037 9975 9999 9993", "card_holder": "نمونه", "after_note": "تماس می‌گیریم."}
    rows = entities("shop_settings")
    if rows: ok("PUT", f"/v1/entities/shop_settings/{rows[0]['id']}", {"data": {**rows[0]["data"], **settings}, "version": rows[0]["version"]})
    else: ok("POST", "/v1/entities/shop_settings", {"data": settings})
def order(n):
    ip = f"203.0.113.{n}"
    s, h, b = http("GET", "/checkout?items=case%3A2", ip=ip)
    if s != 303: return False, f"/checkout {s}"
    where = h["location"]
    page_ = http("GET", where, ip=ip)[2]
    val = lambda k: (re.search(rf'name="{k}" value="([^"]*)"', page_) or [None, ""])[1].replace("&amp;", "&")
    form = {"website": "", "items": "case:2", "key": val("key"), "quoted": val("quoted"), "name": f"خریدار {n}", "mobile": f"0912000{n:04d}",
            "province": "فارس", "city": "شیراز", "address": "خیابان نمونه", "postal_code": "", "note": "", "delivery": val("delivery"), "payment_method": "card", "agree": "1"}
    s, h, _ = http("POST", where, form=form, ip=ip)
    return s == 303 and "/orders/" in (h.get("location") or ""), f"{s}"

def dump(db=DB):
    c = sqlite3.connect(f"file:{db}?mode=ro", uri=True)
    try:
        names = [r[0] for r in c.execute("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' AND (sql IS NULL OR sql NOT LIKE 'CREATE VIRTUAL%')")]
        return {n: {repr(r) for r in c.execute(f'SELECT * FROM "{n}"')} for n in names}
    finally: c.close()
def q(sql):
    c = sqlite3.connect(f"file:{DB}?mode=ro", uri=True)
    try: return c.execute(sql).fetchall()
    finally: c.close()
def files():
    return {str(p.relative_to(DATA)): hashlib.sha256(p.read_bytes()).hexdigest()[:12]
            for d in ("storage", "themes", "engine", "apps") for p in sorted((DATA / d).rglob("*")) if p.is_file()}
KINDS = ("page", "appointment", "booking", "lead", "service", "provider", "shop_order", "shop_product", "post", "faq_item")
def pages():
    out = {}
    paths = ["/", "/checkout?items=case%3A2"] + ["/" + i["data"]["slug"] for i in entities("page") if i["data"].get("published") and i["data"]["slug"] != "home"]
    for p in paths:
        s, _, b = http("GET", p, ip="198.51.100.9")
        text = re.sub(r"<(script|style)\b.*?</\1>", " ", b, flags=re.S)
        text = re.sub(r"<[^>]+>", " ", text)
        out[p] = (s, " ".join(text.split()))
    return out
def snapshot():
    return {"db": dump(), "files": files(), "pages": pages(),
            "records": {k: {i["id"]: json.dumps(i["data"], sort_keys=True, ensure_ascii=False) for i in (entities(k) or [])} for k in KINDS},
            "settings": http("GET", "/v1/settings/site", cookie=cookie)[2]}
def compare(name, a, b):
    """Everything in a must still be in b."""
    gone = {t: len(a["db"][t] - b["db"].get(t, set())) for t in a["db"] if a["db"][t] - b["db"].get(t, set())}
    new = {t: len(b["db"][t] - a["db"].get(t, set())) for t in b["db"] if b["db"][t] - a["db"].get(t, set())}
    say(f"INFO {name}: rows that are no longer the same, per table: {gone or 'none'}; new or changed: {new or 'none'}")
    fewer = {t: (len(a["db"][t]), len(b["db"].get(t, set()))) for t in a["db"] if len(b["db"].get(t, set())) < len(a["db"][t])}
    check(f"{name}: no table has fewer rows", not fewer, fewer)
    check(f"{name}: every file is there, byte for byte ({len(a['files'])})", all(b["files"].get(k) == v for k, v in a["files"].items()), set(a["files"].items()) - set(b["files"].items()))
    for k in KINDS:
        miss = [i for i, v in a["records"][k].items() if b["records"][k].get(i) != v]
        if a["records"][k]: check(f"{name}: the owner reads the same {k} records ({len(a['records'][k])})", not miss, [(a["records"][k][i][:150], str(b["records"][k].get(i))[:150]) for i in miss[:2]])
    check(f"{name}: the site settings read the same", a["settings"] == b["settings"], (a["settings"][:200], b["settings"][:200]))
    st = [(p, a["pages"][p][0], b["pages"].get(p, (None,))[0]) for p in a["pages"] if b["pages"].get(p, (None,))[0] != a["pages"][p][0]]
    check(f"{name}: every page answers as before ({len(a['pages'])})", not st, st)
    words = []
    for p, (s, t) in a["pages"].items():
        u = b["pages"].get(p, (0, ""))[1]
        if re.sub(r"\S*\d\S*", "#", t) != re.sub(r"\S*\d\S*", "#", u): words.append(p)
    for p in words:
        x, y = a["pages"][p][1].split(), b["pages"][p][1].split()
        for op, i1, i2, j1, j2 in difflib.SequenceMatcher(None, x, y, False).get_opcodes():
            if op != "equal" and not (op == "replace" and all(any(c.isdigit() for c in w) for w in x[i1:i2] + y[j1:j2])):
                say(f"INFO {name} {p}: {op}: «{' '.join(x[i1:i2])[:120]}» -> «{' '.join(y[j1:j2])[:120]}»")
    check(f"{name}: every page says the same words", not words, words)

def site_stopped(fn):
    sh("systemctl", "stop", f"karb@{SITE}.service", quiet=True); fn(); sh("systemctl", "start", f"karb@{SITE}.service", quiet=True); up()
def up():
    for _ in range(240):
        r = subprocess.run(["curl", "-s", "-o", "/dev/null", "-m", "3", "-w", "%{http_code}", f"http://127.0.0.1:{PORT}/readyz"], capture_output=True, text=True)
        if r.stdout == "200": return True
        time.sleep(0.25)
    say(f"INFO readyz last answered {r.stdout}")
    return False
def state(label):
    link = os.readlink(f"/usr/local/lib/karb/sites/{SITE}").rsplit("/", 1)[1].replace(F, "F")
    hub = os.readlink("/usr/local/lib/karb/hub/current").rsplit("/", 1)[1]
    active = sh("systemctl", "is-active", f"karb@{SITE}.service", quiet=True)[1].strip()
    hubactive = sh("systemctl", "is-active", "karb-hub.service", quiet=True)[1].strip()
    prev = Path(f"/usr/local/lib/karb/sites/{SITE}.previous")
    was = [x.rsplit("/", 1)[1].replace(F, "F") for x in prev.read_text().split()] if prev.exists() else None
    say(f"INFO {label}: program {link} ({active}), hub {hub} ({hubactive}), rollback would use {was}")

def old_changes(name):
    """The old program reads AND changes what the new one wrote."""
    o = max(entities("shop_order"), key=lambda i: i["data"].get("number", 0))
    s, _, b = http("POST", "/v1/commands/shop_order.set_state", js={"id": o["id"], "state": "confirmed", "seen_state": o["data"]["state"], "seen_payment": o["data"]["payment_state"]}, cookie=cookie)
    check(f"{name}: the order placed on the new program can be confirmed", s == 200, (s, b))
    for slug in ("after", "contact"):
        it = next((i for i in entities("page") if i["data"]["slug"] == slug), None)
        if it:
            it["data"]["title"] += " +"
            s, _, b = http("PUT", f"/v1/entities/page/{it['id']}", js={"data": it["data"], "version": it["version"]}, cookie=cookie)
            check(f"{name}: page {slug}, changed on the new program, can be edited", s == 200, (s, b))
    st = json.loads(http("GET", "/v1/settings/site", cookie=cookie)[2])
    s, _, b = http("PUT", "/v1/settings/site", js={"value": dict(st["value"], tagline=st["value"].get("tagline", "") + " ."), "version": st["version"]}, cookie=cookie)
    check(f"{name}: the setting can be changed", s in (200, 204), (s, b))
    for kind in ("booking", "appointment"):
        rows = entities(kind)
        if rows:
            say(f"INFO {name}: {kind} list reads ({len(rows)})")
    text = {"id": "words", "type": "text", "props": {"markdown": "{{props.title}}"}}
    piece = {"type": "lib_x", "version": 1, "label": "تکه", "hint": "یک متن.", "description": "One line of text.", "region": "page", "slots": [], "fixtures": [{"title": "متن"}],
             "schema": {"type": "object", "additionalProperties": False, "x-order": ["title"], "required": ["title"], "properties": {"title": {"type": "string", "maxLength": 160, "x-label": "عنوان"}}},
             "variants": [{"id": "card", "label": "کارت", "body": {"id": "box", "type": "box", "props": {}, "children": [text,
                 {"id": "more", "type": "text", "props": {"markdown": "افزودهٔ نسخهٔ دو"}}, {"id": "third", "type": "text", "props": {"markdown": "افزودهٔ نسخهٔ سه"}}]}}]}
    s, _, b = http("POST", "/v1/commands/composition.save", js={"piece": piece, "base_version": 2}, cookie=cookie)
    s2, _, b2 = http("POST", "/v1/compositions/lib_x/adopt", js={"to": 3}, cookie=cookie)
    s3 = http("POST", f"/v1/changesets/{json.loads(b2)['id']}/approve", cookie=cookie)[0] if s2 in (200, 201, 202) else None
    check(f"{name}: the piece saved on the new program can be changed and the change approved", s == 200 and s3 == 200 and "افزودهٔ نسخهٔ سه" in http("GET", "/piece")[2], (s, b[:150], s2, b2[:150], s3))
    s, _, b = http("GET", "/v1/outbox/failures", cookie=cookie)
    check(f"{name}: the message-failures list reads", s == 200, (s, b))
    say(f"INFO {name}: failures list: {b[:600]}")
    s, _, b = http("POST", "/v1/commands/outbox.retry", js={"id": "0196f000-0000-7000-8000-00000000f001"}, cookie=cookie)
    say(f"INFO {name}: retrying the emptied failed message answers {s} {b[:200]}")
    ok_, why = book(); check(f"{name}: a visitor books", ok_, why)
    ok_, why = enquiry(41); check(f"{name}: a visitor sends the form", ok_, why)
    ok_, why = order(61); check(f"{name}: a visitor orders", ok_, why)
    rc, out = sh("karb-ctl", "exec", SITE, "--", "audit", "verify", "--config", CFG, quiet=True)
    check(f"{name}: audit verify", rc == 0, out[-300:])

def inject_old_messages():
    """Two finished messages ten days old, as time would leave them; the NEW program empties the recipient at its next start."""
    c = sqlite3.connect(DB)
    then = (datetime.datetime.now(datetime.timezone.utc) - datetime.timedelta(days=10))
    ex = c.execute("SELECT created_at FROM outbox LIMIT 1").fetchone()
    stamp = then.strftime("%Y-%m-%dT%H:%M:%S.") + "000Z"
    for i, status in (("0196f000-0000-7000-8000-00000000f001", "failed"), ("0196f000-0000-7000-8000-00000000f002", "sent")):
        c.execute("INSERT INTO outbox (id, channel, recipient, body, status, attempts, next_at, last_error, created_at, sent_at) VALUES (?,?,?,?,?,?,?,?,?,?)",
                  (i, "sms", "09120000123", "", status, 1, stamp, "invalid recipient 09120000123" if status == "failed" else None, stamp, stamp if status == "sent" else None))
    c.commit(); c.close()
    say(f"INFO an existing outbox stamp looks like {ex}; inserted ones like {stamp}")

def upgrade_with_old():
    return sh("karb-ctl", "upgrade", SITE, "/opt/bin/karb-old", OLDL)[0]

# =====================================================================================================
phase = sys.argv[1]
if phase == "setup":
    rc, _ = sh("karb-ctl", "provision", SITE, "/opt/bin/karb-old", OLDL)
    check("v0.18.35 site is provisioned", rc == 0)
    state("setup")
    rc, _ = sh("karb-ctl", "exec", SITE, "--", "user", "add", "--username", "owner", "--role", "admin", "--config", CFG, inp=PW + "\n")
    check("owner made", rc == 0)
    rc, _ = sh("karb-ctl", "exec", SITE, "--", "pack", "apply", "--config", CFG, "--pack", "/opt/packs/salon", "--demo")
    check("salon pack with demo data", rc == 0)
    check("site signs the owner in", login() is not None)
    for m in ("shop", "seo", "redirects", "aliases", "journeys", "licenses", "content", "leads", "appointments"):
        s, _, b = http("POST", "/v1/commands/modules.set_enabled", js={"module": m, "enabled": True}, cookie=cookie)
        say(f"INFO module {m}: {s} {'' if s == 200 else b[:120]}")
    say("INFO modules on: " + ", ".join(r[0] for r in q("SELECT module FROM site_modules WHERE enabled = 1 ORDER BY 1")))
    seed_shop()
    for what, (ok_, why) in (("a booking", book()), ("an enquiry", enquiry(5)), ("an order", order(10))): check(f"old: {what}", ok_, why)
    command("page.create", {"data": {"slug": "after", "title": "صفحهٔ آزمایشی", "published": True, "doc": {"sections": [{"blocks": [{"id": "hero", "type": "hero", "props": {"title": "نسخهٔ یک"}}]}]}}})
    ok("POST", "/v1/storage/small?filename=before.txt&kind=file", raw=b"invented file from before the update")
    sh("systemctl", "restart", f"karb@{SITE}.service", quiet=True); check("old: the site is up after a restart", up())

elif phase == "upgrade":
    login(); before = snapshot()
    Path("/tmp/karb-release").mkdir(exist_ok=True)
    for src, dst in (("karb-new", "karb-v0.18.36"), ("karb-hub-new", "karb-hub-v0.18.36")): shutil.copy(f"/opt/bin/{src}", f"/tmp/karb-release/{dst}")
    Path("/tmp/karb-release/SHA256SUMS").write_text("".join(f"{hashlib.sha256(Path('/tmp/karb-release/' + n).read_bytes()).hexdigest()}  {n}\n" for n in ("karb-v0.18.36", "karb-hub-v0.18.36")))
    sh("bash", "-c", "chown -R bm:bm /tmp/karb-release; chmod 755 /tmp/karb-release; chmod 644 /tmp/karb-release/*")
    time.sleep(1)
    rc, _ = sh("/usr/local/sbin/karbaft-ops", "upgrade", "v0.18.36")
    if not check("karbaft-ops upgrade to the stand-in (backup, switch, hub, smoke)", rc == 0): sys.exit(1)
    state("upgraded"); login()
    compare("up", before, snapshot())

elif phase == "work":
    login()
    ok_, why = enquiry(20); check("new: an enquiry", ok_, why)
    ok_, why = book(); check("new: a booking", ok_, why)
    ok_, why = order(30); check("new: an order", ok_, why)
    text = {"id": "words", "type": "text", "props": {"markdown": "{{props.title}}"}}
    piece = {"type": "lib_x", "version": 1, "label": "تکه", "hint": "یک متن.", "description": "One line of text.", "region": "page", "slots": [], "fixtures": [{"title": "متن"}],
             "schema": {"type": "object", "additionalProperties": False, "x-order": ["title"], "required": ["title"], "properties": {"title": {"type": "string", "maxLength": 160, "x-label": "عنوان"}}},
             "variants": [{"id": "card", "label": "کارت", "body": {"id": "box", "type": "box", "props": {}, "children": [text]}}]}
    command("composition.save", {"piece": piece, "base_version": 0})
    command("page.create", {"data": {"slug": "piece", "title": "تکه", "published": True, "doc": {"sections": [{"blocks": [{"id": "row1", "type": "lib_x", "version": 1, "props": {"title": "متن تکه"}}]}]}}})
    piece["variants"][0]["body"]["children"].append({"id": "more", "type": "text", "props": {"markdown": "افزودهٔ نسخهٔ دو"}})
    command("composition.save", {"piece": piece, "base_version": 1})
    cs = ok("POST", "/v1/compositions/lib_x/adopt", {"to": 2})["id"]
    s, _, b = http("POST", f"/v1/changesets/{cs}/approve", cookie=cookie)
    check("new: a change to a page is filed and approved", s == 200 and "افزودهٔ نسخهٔ دو" in http("GET", "/piece")[2], (s, b[:200]))
    it = next(i for i in entities("page") if i["data"]["slug"] == "after")
    it["data"]["doc"]["sections"][0]["blocks"][0]["props"]["title"] = "نسخهٔ دو، روی برنامهٔ تازه"
    ok("PUT", f"/v1/entities/page/{it['id']}", {"data": it["data"], "version": it["version"]})
    st = json.loads(http("GET", "/v1/settings/site", cookie=cookie)[2])
    ok("PUT", "/v1/settings/site", {"value": dict(st["value"], tagline="شعار تازه (ساختگی)"), "version": st["version"]})
    ok("POST", "/v1/storage/small?filename=after.txt&kind=file", raw=b"invented file from after the update")
    site_stopped(inject_old_messages)
    time.sleep(8)
    rows = q("SELECT status, recipient, last_error FROM outbox WHERE id LIKE '0196f000%' ORDER BY id")
    check("new: the program itself emptied the recipient of the two old finished messages", len(rows) == 2 and all(r[1] == "" for r in rows), rows)
    say(f"INFO the two rows as the new program left them: {rows}")
    say("INFO rows by table after the day's work: " + str({t: len(v) for t, v in dump().items() if t in ("lead", "appointments_appointment", "appointments_occupancy", "shop_shop_order", "outbox", "site_page", "events", "event")}))
    login(); Path("/root/day.json").write_text("x")
    import pickle; pickle.dump(snapshot(), open("/root/day.pickle", "wb"))

elif phase == "back":
    import pickle; day = pickle.load(open("/root/day.pickle", "rb"))
    state("before the way back")
    check("back: karb-ctl upgrade with the old program", upgrade_with_old() == 0)
    check("back: karb-ctl hub-upgrade", sh("karb-ctl", "hub-upgrade", "/opt/bin/karb-hub-old", "v0.18.35")[0] == 0)
    check("back: karb-ctl smoke v0.18.35", sh("karb-ctl", "smoke", SITE, "v0.18.35")[0] == 0)
    state("back")
    check("back: the owner signs in", login() is not None)
    after = snapshot()
    compare("back", day, after)
    old_changes("back")
    pickle.dump(snapshot(), open("/root/back.pickle", "wb"))

elif phase == "forward":
    import pickle; back = pickle.load(open("/root/back.pickle", "rb"))
    check("forward: karb-ctl upgrade with the new program", sh("karb-ctl", "upgrade", SITE, "/opt/bin/karb-new", NEWL)[0] == 0)
    check("forward: karb-ctl hub-upgrade", sh("karb-ctl", "hub-upgrade", "/opt/bin/karb-hub-new", "v0.18.36")[0] == 0)
    check("forward: karb-ctl smoke v0.18.36", sh("karb-ctl", "smoke", SITE, "v0.18.36")[0] == 0)
    state("forward"); check("forward: the owner signs in", login() is not None)
    compare("forward", back, snapshot())
    ok_, why = book(); check("forward: a visitor books", ok_, why)
    check("forward: audit verify", sh("karb-ctl", "exec", SITE, "--", "audit", "verify", "--config", CFG)[0] == 0)

elif phase == "oldfails":
    login(); day = snapshot()
    line = 'currency = "IRR"\n'
    Path(CFG).write_text(Path(CFG).read_text() + line)
    say("INFO the old program is made to fail: a `currency` line in the site's config, which v0.18.35 refuses")
    t = time.monotonic()
    rc = upgrade_with_old()
    say(f"INFO oldfails: karb-ctl upgrade took {time.monotonic() - t:.0f} s, all of it with the site not serving")
    check("oldfails: karb-ctl upgrade reports failure", rc != 0)
    state("oldfails")
    check("oldfails: the site answers", up())
    check("oldfails: the owner signs in", login() is not None)
    compare("oldfails", day, snapshot())
    Path(CFG).write_text(Path(CFG).read_text().replace(line, ""))

elif phase == "newshapes":
    login()
    def text(i, words, **style): return {"id": i, "type": "text", "props": {"markdown": words}, "style": style}
    grid = {"id": "grid1", "type": "grid", "props": {}, "style": {"columns": "3"}, "children": [text("a1", "الف", span="2"), text("b1", "ب", span_rows="2"), text("c1", "پ", stay="on")]}
    s, _, b = http("POST", "/v1/commands/page.create", js={"data": {"slug": "shapes", "title": "سبک‌ها", "published": True, "doc": {"sections": [{"blocks": [grid]}]}}}, cookie=cookie)
    say(f"INFO newshapes: the new program answers {s} to a page using span, span_rows, stay {'' if s == 200 else b[:200]}")
    if s == 200:
        check("newshapes: back to the old program", upgrade_with_old() == 0); state("newshapes"); login()
        st, _, html_ = http("GET", "/shapes")
        say(f"INFO newshapes, old program: /shapes answers {st}; words shown: {all(w in html_ for w in ('الف','ب','پ'))}; styles drawn: {[m for m in ('grid-column:span 2','grid-row:span 2','position:sticky') if m in html_]}")
        it = next(i for i in entities("page") if i["data"]["slug"] == "shapes")
        s2, _, b2 = http("PUT", f"/v1/entities/page/{it['id']}", js={"data": it["data"], "version": it["version"]}, cookie=cookie)
        say(f"INFO newshapes, old program: saving that page as it is answers {s2} {'' if s2 == 200 else b2[:300]}")

say(f"== {phase}: {len(problems)} failed" + (": " + " | ".join(problems) if problems else ""))
