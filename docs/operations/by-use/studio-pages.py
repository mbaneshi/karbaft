"""Asks two whole programs over HTTP: the studio. Made-up data; nothing leaves the machine.

  python3 -I studio-pages.py OLD_KARB NEW_KARB EMPTY_FOLDER

Previews with and without their tag, the same after edits, a new look, name and logo; pages that can't be drawn;
the starter for two trades; exports, one over the quota, one over the site's cap; four users' rights; the module
switched off; the files, the events and the stored pictures at the end. Pictures are compared by SHA-256.
It refuses two equal programs and prints every answer that differs. Leaves with 1 when one does.
"""
import hashlib, io, json, os, re, shutil, sqlite3, struct, subprocess, sys, time, urllib.error, urllib.request, zlib
from collections import Counter
OLD, NEW, W = [os.path.abspath(p) for p in sys.argv[1:4]]
sha = lambda b: hashlib.sha256(b).hexdigest()
A, B = (sha(open(p, "rb").read()) for p in (OLD, NEW))
print("SHA-256 old", A, "\nSHA-256 new", B)
if A == B: sys.exit("the two programs are the same")
direct = urllib.request.build_opener(urllib.request.ProxyHandler({}))

def png(w, h, rgb):
    raw = b"".join(b"\0" + bytes(rgb) * w for _ in range(h))
    part = lambda k, d: struct.pack(">I", len(d)) + k + d + struct.pack(">I", zlib.crc32(k + d))
    return b"\x89PNG\r\n\x1a\n" + part(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0)) + part(b"IDAT", zlib.compress(raw)) + part(b"IEND", b"")

class Site:
    running = []
    def __init__(self, side, karb, port, cap=None):
        self.d = f"{W}/{side}"; shutil.rmtree(self.d, ignore_errors=True); os.makedirs(self.d + "/data")
        self.url = f"http://127.0.0.1:{port}"; self.out = []; self.ids = {}; self.side = side
        extra = f"[storage]\nsite_cap_bytes = {cap}\n" if cap else ""
        open(self.d + "/c.toml", "w").write(f'data_dir = "{self.d}/data"\nbind = "127.0.0.1:{port}"\nbase_url = "{self.url}"\n{extra}')
        self.karb = karb; self.k("migrate"); self.db = self.d + "/data/karb.db"
        self.p = subprocess.Popen([karb, "serve", "--config", self.d + "/c.toml"], stdout=open(self.d + "/log", "w"), stderr=subprocess.STDOUT); Site.running.append(self.p)
        for _ in range(240):
            try:
                if direct.open(self.url + "/healthz", timeout=5).status == 200: break
            except OSError: time.sleep(0.25)
        else: sys.exit(f"{side} does not answer, see {self.d}/log")
        self.sql("INSERT INTO roles (id, name, perms) VALUES ('r1','reader','[\"studio_composition:read\"]'),('r2','editor','[\"studio_composition:read\",\"studio_composition:write\"]'),('r3','maker','[\"studio_composition:write\",\"storage:write\"]'),('r4','other','[\"faq_item:read\"]')")
        for u, r in (("owner", "admin"), ("reader", "reader"), ("editor", "editor"), ("maker", "maker"), ("other", "other")):
            self.k("user", "add", "--username", u, "--role", r, i=f"{u}-password-1\n")
        self.ck = {"": None}
        for u in ("owner", "reader", "editor", "maker", "other"):
            s, h, _ = self.raw("POST", "/v1/auth/login", {"username": u, "password": f"{u}-password-1"}); assert s == 204, (u, s)
            self.ck[u] = h["Set-Cookie"].split(";")[0]
    def k(self, *a, i=""): subprocess.run([self.karb, *a, "--config", self.d + "/c.toml"], input=i, text=True, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
    def sql(self, q, *a):
        c = sqlite3.connect(self.db, timeout=30); r = c.execute(q, a).fetchall(); c.commit(); c.close(); return r
    def raw(self, m, p, b=None, u="", h=None, ct="application/json"):
        h = dict(h or {}); h["Origin"] = self.url
        if self.ck.get(u) if hasattr(self, "ck") else None: h["Cookie"] = self.ck[u]
        if b is not None: h["Content-Type"] = ct; b = b if isinstance(b, bytes) else json.dumps(b).encode()
        try: x = direct.open(urllib.request.Request(self.url + p, b, h, method=m), timeout=120)
        except urllib.error.HTTPError as e: x = e
        return x.status if hasattr(x, "status") else x.code, x.headers, x.read()
    def level(self, t):
        for v in re.findall(r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}", t): self.ids.setdefault(v, f"<{len(self.ids)}>")
        for v, n in self.ids.items(): t = t.replace(v, n)
        t = t.replace(self.url, "<site>"); t = re.sub(r"carousel-[0-9a-z]{8}-", "carousel-<id>-", t)
        t = re.sub(r"&e=\d+&s=[0-9a-f]+", "&<signed>", t); return re.sub(r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(\.\d+)?Z?", "<time>", t)
    def ask(self, what, m, p, b=None, u="owner", h=None, ct="application/json"):
        s, hd, body = self.raw(m, p, b, u, h, ct); kind = hd.get("Content-Type", "")
        said = f"picture {len(body)} {sha(body)}" if kind.startswith("image/") else body.decode("utf-8", "replace")
        keep = {k: hd[k] for k in ("Content-Type", "ETag", "Cache-Control", "X-Content-Type-Options", "Retry-After", "Content-Disposition") if hd.get(k)}
        self.out.append(self.level(f"{what} [{u or 'nobody'}] {s} {keep} {said}"))
        try: return s, hd, json.loads(body)
        except ValueError: return s, hd, None

T = lambda n, text, **p: {"op": "add_item", "track": "title", "item": {"id": n, "at": {"page": p.pop("page")}, "content": {"type": "text", "text": text}, "props": {"role": "title", "color": "#ffffff", **p}}}
P = lambda n, layout, slots, props={}: {"op": "add_item", "track": "title", "item": {"id": f"p{n}", "at": {"page": n}, "content": {"type": "template", "template": f"tip@1/{layout}", "slots": slots}, "props": props}}

def play(s):
    def make(title, ops, size=(1080, 1350)):
        doc = {"format": 1, "kind": "paged", "canvas": {"width": size[0], "height": size[1]}, "tracks": [{"id": "title", "kind": "visual", "items": []}]}
        i = s.ask("create", "POST", "/v1/entities/studio_composition", {"data": {"title": title, "document": doc}})[2]["id"]
        s.ask("change", "POST", "/v1/commands/studio_composition.change", {"id": i, "base": 1, "ops": ops}); return i
    base = "/v1/studio/compositions/"
    look = lambda i, n, **k: s.ask(f"preview {n}", "GET", f"{base}{i}/pages/{n}/preview", **k)
    plain = make("معرفی کلینیک", [T("t0", "کلینیک تابان", page=0, background="#0f766e"), T("t1", "سه گام ساده ۱۲۳", page=1, background="#1d4ed8"), T("t2", "Same day, today", page=2, background="#7c2d12")])
    tip = make("نکته", [P(0, "cover", {"title": "سه نکتهٔ کوتاه"}, {"ground": "primary"}), P(1, "body", {"title": "یک", "body": "متن"}), P(2, "closing", {"title": "سر بزنید"})])
    story = make("استوری", [P(0, "cover", {"title": "خبر امروز"}), P(1, "closing", {"title": "تماس بگیرید"})], (1080, 1920))
    empty = make("خالی", [])
    def round_(tags):
        for i, n in [(plain, 3), (tip, 3), (story, 2), (empty, 1)]:
            for p in range(n + 1):
                st, h, _ = look(i, p)
                if st == 200: tags[i, p] = h["ETag"]
        for (i, p), t in list(tags.items()):
            look(i, p, h={"If-None-Match": t}); look(i, p, h={"If-None-Match": f'"x", {t}'}); look(i, p, h={"If-None-Match": f"W/{t}"})
    tags = {}; round_(tags)
    s.ask("change", "POST", "/v1/commands/studio_composition.change", {"id": plain, "base": 2, "ops": [{"op": "set_content", "id": "t1", "content": {"type": "text", "text": "گام تازه"}}]}); round_(tags)
    def setting(g, **c):
        v = s.raw("GET", f"/v1/settings/{g}", u="owner")[2]; v = json.loads(v); v["value"].update(c)
        s.ask(f"setting {g}", "PUT", f"/v1/settings/{g}", {"value": v["value"], "version": v["version"]})
    setting("theme", preset="custom", primary="#7c2d12", accent="#166534", type_pair="lalezar-vazirmatn"); round_(tags)
    setting("site", name="فروشگاه چای"); round_(tags)
    f = s.ask("logo", "POST", "/v1/storage/small?kind=media&filename=logo.png", png(64, 64, (200, 10, 10)), ct="image/png")[2]
    if f and f.get("id"): setting("site", logo_file=f["id"]); round_(tags)
    else: s.out.append("NO LOGO"); print("no logo:", s.out[-2][:300])
    for bad, why in [({"type": "text", "text": "نوبت‌دهی آنلاین برای همه " * 70}, "too long"), ({"type": "text", "text": ""}, "empty")]:
        i = make(why, [T("t0", "خوب", page=0), T("t1", "بد", page=1)]); s.ask("change", "POST", "/v1/commands/studio_composition.change", {"id": i, "base": 2, "ops": [{"op": "set_content", "id": "t1", "content": bad}]})
        for p in (0, 1, 2): look(i, p)
        s.ask(f"export {why}", "POST", f"{base}{i}/export")
    broken = make("شکسته", [T("t0", "خوب", page=0)]); s.sql("UPDATE studio_studio_composition SET data = json_set(data, '$.document', json('{\"format\":9}')) WHERE id = ?", broken); look(broken, 0); s.ask("export broken", "POST", f"{base}{broken}/export")
    for i in (plain, tip, story, empty): s.ask("export", "POST", f"{base}{i}/export")
    s.ask("export again", "POST", f"{base}{tip}/export")
    for u in ("", "reader", "editor", "maker", "other"):
        look(plain, 0, u=u); look("nobody", 0, u=u); s.ask("export", "POST", f"{base}{plain}/export", u=u); s.ask("starter", "GET", "/v1/studio/templates/tip/starter", u=u)
    for q in ("", "?story=true", "?story=false", "?story=x"): s.ask(f"starter{q}", "GET", "/v1/studio/templates/tip/starter" + q)
    for pack in ("no-such", "salon", "dental"):
        s.sql("INSERT INTO pack_seed (pack_id, key, entity_type, entity_id) VALUES (?, 'k', 't', 'i')", pack); st = s.ask(f"starter {pack}", "GET", "/v1/studio/templates/tip/starter?story=true")[2]
        i = s.ask("create", "POST", "/v1/entities/studio_composition", {"data": {"title": pack, "document": st["document"]}})[2]["id"]
        for p in range(6): look(i, p)
        s.ask("export", "POST", f"{base}{i}/export")
    for p in ("abc", "-1", "99999999999"): look(plain, p)
    # A picture as it is stored, and an export that finds no room half way.
    for (fid,) in s.sql("SELECT id FROM storage_object WHERE state != 'deleted' ORDER BY rowid"): url = s.ask("stored", "GET", f"/v1/storage/files/{fid}/download")[2]["url"]; s.ask("stored bytes", "GET", url.replace(s.url, ""))
    used = s.sql("SELECT COALESCE(SUM(size_bytes),0) FROM storage_object WHERE state != 'deleted'")[0][0]; first = s.sql("SELECT size_bytes FROM storage_object WHERE filename LIKE 'carousel-%-01.png' ORDER BY rowid LIMIT 1")[0][0]
    for room in (0, first + 10, first * 2):
        s.ask(f"quota +{room}", "PUT", "/v1/storage/quota", {"subject_id": "site", "max_bytes": used + room}); s.ask("export, no room", "POST", f"{base}{plain}/export")
    s.sql("UPDATE site_modules SET enabled = 0 WHERE module = 'studio'") if s.sql("SELECT 1 FROM pragma_table_info('site_modules') WHERE name='module'") else s.sql("UPDATE site_modules SET enabled = 0 WHERE id = 'studio'")
    s.p.terminate(); s.p.wait(30); s.p = subprocess.Popen([s.karb, "serve", "--config", s.d + "/c.toml"], stdout=open(s.d + "/log2", "w"), stderr=subprocess.STDOUT); Site.running.append(s.p)
    for _ in range(240):
        try: direct.open(s.url + "/healthz", timeout=5); break
        except OSError: time.sleep(0.25)
    for u in ("owner", "reader", "other", ""): look(plain, 0, u=u); s.ask("export off", "POST", f"{base}{plain}/export", u=u); s.ask("starter off", "GET", "/v1/studio/templates/tip/starter", u=u)
    end(s)

def end(s):
    for r in s.sql("SELECT filename, content_type, size_bytes, state, kind FROM storage_object ORDER BY rowid"): s.out.append(s.level(f"file {r}"))
    for r in s.sql("SELECT event, entity_type, entity_id, before, after FROM event_log WHERE event NOT LIKE 'user%' ORDER BY seq"): s.out.append(s.level(f"event {r}"))

def small(s):
    """A site with a cap of its own: an export that goes over it."""
    doc = {"format": 1, "kind": "paged", "canvas": {"width": 1080, "height": 1350}, "tracks": [{"id": "title", "kind": "visual", "items": []}]}
    i = s.ask("create", "POST", "/v1/entities/studio_composition", {"data": {"title": "سقف", "document": doc}})[2]["id"]
    s.ask("change", "POST", "/v1/commands/studio_composition.change", {"id": i, "base": 1, "ops": [T(f"t{n}", f"برگ {n}", page=n, background="#0f766e") for n in range(5)]})
    for _ in range(4): s.ask("export near the cap", "POST", f"/v1/studio/compositions/{i}/export")
    end(s)

bad = 0
for name, game, cap in (("site", play, None), ("cap", small, 330000)):
    runs = []
    for n, (side, karb) in enumerate((("old", OLD), ("new", NEW))):
        s = None
        try: s = Site(f"{name}-{side}", karb, 18481 + n, cap); game(s)
        finally:
            for p in Site.running: p.terminate(); p.wait(30)
            Site.running.clear()
        open(f"{W}/{name}-{side}.txt", "w").write("\n".join(s.out)); runs.append(s.out)
    a, b = runs; d = [(x, y) for x, y in zip(a, b) if x != y]; bad += len(d) + abs(len(a) - len(b))
    print(f"{name}: {len(a)} answers and rows, {len(b)} on the new side, differ {len(d)}"); print("  came:", dict(Counter((re.sub(r" .*", "", x) + " " + (re.search(r"\] (\d+)", x) or [0, ""])[1]) for x in b).most_common(24)))
    for x, y in d[:8]: print("  OLD", x[:400], "\n  NEW", y[:400])
sys.exit(1 if bad else 0)
