#!/usr/bin/env python3
"""The files service, by use: the same walk on two programs, every answer written down and compared.

    scripts/by-use <old> <new> --config=docs/operations/by-use/files/site.toml --features=leads,shop,studio,cad \\
        --dashboard=none -- python3 docs/operations/by-use/files/files.py

It needs Pillow. All data is invented. The walk runs once with the site in Persian and once in English. Ids,
keys, tokens and times are named in the order they are first seen; everything else must be the same to the byte.
Exit 0: no difference. The two logs stay beside RECORD.
"""
import base64, concurrent.futures, datetime, difflib, hashlib, hmac, http.client, http.server, io, itertools, json, os, re, shutil, socket, sqlite3, struct, subprocess, sys, threading, time, urllib.parse, zipfile
from pathlib import Path
from PIL import Image

ASKED = []  # what the assistant's model was sent


class Model(http.server.BaseHTTPRequestHandler):
    """Stands for the language model."""
    def do_POST(self):
        ASKED.append(self.rfile.read(int(self.headers["content-length"])).decode())
        out = json.dumps({"id": "x", "object": "chat.completion", "choices": [{"index": 0, "finish_reason": "stop", "message": {"role": "assistant", "content": "خواندم"}}],
                          "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}}).encode()
        self.send_response(200); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(out))); self.end_headers(); self.wfile.write(out)
    def log_message(self, *a): pass


def picture(kind, w=1600, h=900, mode="RGB", **k):
    """A made-up picture, the same bytes every time."""
    im = Image.new("RGB", (w, h))
    im.putdata([((x * 7) % 256, (y * 5) % 256, (x * y) % 256) for y in range(h) for x in range(w)])
    if mode != "RGB":
        im = im.convert(mode)
        if mode == "RGBA": im.putalpha(Image.linear_gradient("L").resize((w, h)))
    out = io.BytesIO(); im.save(out, kind, **k)
    return out.getvalue()


def office(files):
    out = io.BytesIO()
    with zipfile.ZipFile(out, "w") as z:
        for name, text in files.items(): z.writestr(zipfile.ZipInfo(name), text)
    return out.getvalue()


def pdf(text):
    body = f"BT /F1 24 Tf 72 700 Td ({text}) Tj ET".encode()
    objects = [b"<</Type/Catalog/Pages 2 0 R>>", b"<</Type/Pages/Kids[3 0 R]/Count 1>>", b"<</Type/Page/Parent 2 0 R/MediaBox[0 0 612 792]/Contents 4 0 R/Resources<</Font<</F1 5 0 R>>>>>>",
               b"<</Length %d>>stream\n%s\nendstream" % (len(body), body), b"<</Type/Font/Subtype/Type1/BaseFont/Helvetica>>"]
    out, at = b"%PDF-1.4\n", []
    for n, o in enumerate(objects, 1): at.append(len(out)); out += b"%d 0 obj\n%s\nendobj\n" % (n, o)
    x = len(out)
    return out + b"xref\n0 6\n0000000000 65535 f \n" + b"".join(b"%010d 00000 n \n" % a for a in at) + b"trailer<</Size 6/Root 1 0 R>>\nstartxref\n%d\n%%%%EOF" % x


DOCX = office({"[Content_Types].xml": '<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>',
               "_rels/.rels": '<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="r1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>',
               "word/document.xml": '<?xml version="1.0"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:r><w:t>قرارداد خیالی، بند یک</w:t></w:r></w:p></w:body></w:document>'})
PICTURES = {"photo.jpg": ("image/jpeg", picture("JPEG", quality=85)), "sharp.png": ("image/png", picture("PNG", 900, 700)), "clear.png": ("image/png", picture("PNG", 700, 500, "RGBA")),
            "small.png": ("image/png", picture("PNG", 40, 30)), "tall.webp": ("image/webp", picture("WEBP", 500, 1500, lossless=True)), "moving.gif": ("image/gif", picture("GIF", 300, 200, "P")),
            "grey.jpg": ("image/jpeg", picture("JPEG", 1300, 1300, "L"))}
SVG = b'<svg xmlns="http://www.w3.org/2000/svg" width="9" height="9"><script>alert(1)</script></svg>'
HTML = b"<!doctype html><script>alert(1)</script>"
PLAIN = {"note.txt": ("text/plain", "سلام\n".encode()), "page.html": ("text/html", HTML), "draw.svg": ("image/svg+xml", SVG), "sheet.csv": ("text/csv", b"a,b\n1,2\n"), "paper.pdf": ("application/pdf", pdf("A made-up contract")),
         "deal.docx": ("application/vnd.openxmlformats-officedocument.wordprocessingml.document", DOCX), "run.exe": ("application/x-msdownload", b"MZ\0\0"), "pack.zip": ("application/zip", office({"a": "b"})), "data.json": ("application/json", b"{}"),
         "code.js": ("text/javascript", b"alert(1)"), "no-type": (None, b"x"), "odd-type": ("not a type", b"x"), "long-type": ("a/" + "b" * 300, b"x"), "with-charset": ("text/plain; charset=utf-8", b"x"), "caps": ("IMAGE/PNG", PICTURES["small.png"][1]),
         "png-said-text": ("text/plain", PICTURES["small.png"][1]), "html-said-png": ("image/png", HTML), "svg-said-jpeg": ("image/jpeg", SVG), "cut.png": ("image/png", PICTURES["sharp.png"][1][:5000]), "gif-said-png": ("image/png", PICTURES["moving.gif"][1])}
NAMES = ["قرارداد نهایی.pdf", "می‌روم به خانه.txt", "عکس ۱۲۳.jpg", "كاف و ياء عربی.txt", "a\u202egnp.exe", "../../etc/passwd", "..\\..\\win.ini", "C:\\x\\y.txt", 'say "hi".txt', "line\r\nSet-Cookie: a=b.txt", "tab\there", "nul\0name", "😀.txt",
         "نام" * 200 + ".txt", "x" * 1000, "", " ", ".", "..", ".hidden", "CON", "a/b/c.txt", "semi;colon=1.txt", "percent%41.txt", "plus+space .txt", "'quote'.txt", "trailing.", "/", "UTF-8''x.txt", "\ufeffbom.txt"]


class Side:
    def __init__(self, name):
        self.name, self.url, self.data, self.karb = name, os.environ[f"{name}_URL"], Path(os.environ[f"{name}_DATA"]), os.environ[f"{name}_KARB"]
        self.host = self.url.split("//")[1]; self.log, self.seen, self.count = [], {}, 0

    # --- what is written down
    def mask(self, text):
        def name(kind):
            return lambda m: self.seen.setdefault(m.group(0), f"<{kind}{len(self.seen)}>")
        text = text.replace(self.host, "<HOST>").replace(str(self.data), "<DATA>")
        text = re.sub(r"(?<![0-9a-f]{4})[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}", name("ID"), text)
        text = re.sub(r"(?<=[?&]e=)\d+", "<UNTIL>", text)
        text = re.sub(r"(?<=[?&]s=)[0-9a-f]{64}", "<SIGNED>", text)
        text = re.sub(r"\b20\d\d-\d\d-\d\d[T ]\d\d:\d\d:\d\d(\.\d+)?(Z|\+00:00)?", "<TIME>", text)
        text = re.sub(r"\b[0-9a-f]{64}\b", name("HASH"), text)
        text = re.sub(r"(?<=/s/)[A-Za-z0-9_-]{16,}", name("LINK"), text)
        return re.sub(r"\b(?=[0-9a-f]*[a-f])(?=[0-9a-f]*\d)[0-9a-f]{32}\b", name("KEY"), text)
    def say(self, *words):
        self.log += self.mask(" ".join(map(str, words))).split("\n")

    # --- asking
    def raw(self, method, path, body=b"", heads=(), chunked=False):
        c = http.client.HTTPConnection(self.host, timeout=60)
        c.putrequest(method, path, skip_accept_encoding=True)
        for k, v in heads: c.putheader(k, v)
        if chunked: c.putheader("transfer-encoding", "chunked")
        elif body or method in ("POST", "PUT"): c.putheader("content-length", str(len(body)))
        c.endheaders()
        try:
            if chunked:
                for i in range(0, len(body), 65536): p = body[i:i + 65536]; c.send(b"%x\r\n%s\r\n" % (len(p), p))
                c.send(b"0\r\n\r\n")
            elif body: c.send(body)
        except (BrokenPipeError, ConnectionResetError): pass
        try:
            r = c.getresponse(); out = r.read()
        except (ConnectionResetError, http.client.HTTPException) as e: return 0, [("error", type(e).__name__)], b""
        finally: c.close()
        return r.status, sorted((k.lower(), v) for k, v in r.getheaders() if k.lower() not in ("date", "content-length", "connection")), out
    def ask(self, what, method, path, body=b"", who="", kind=None, js=None, **k):
        more = list(k.pop("heads", []))
        heads = ([] if any(h == "origin" for h, _ in more) else [("sec-fetch-site", "same-origin")]) + ([("cookie", who)] if who else []) + more
        if js is not None: body, kind = json.dumps(js).encode(), "application/json"
        if kind: heads.append(("content-type", kind))
        status, answer, out = self.raw(method, path, body, heads, **k)
        text = f"{len(out)} bytes {hashlib.sha256(out).hexdigest()[:20]}" if dict(answer).get("content-type", "").split(";")[0] not in ("application/json", "application/problem+json") else out.decode()
        if dict(answer).get("content-type", "").startswith("image/"):
            try: text += " picture %s %s" % (Image.open(io.BytesIO(out)).format, Image.open(io.BytesIO(out)).size)
            except Exception as e: text += " " + type(e).__name__
        self.count += 1
        self.say(f"[{what}] {method} {self.mask(path)[:400]} -> {status} | " + " | ".join(f"{a}: {b}" for a, b in answer if a != "set-cookie") + f" | {text}")
        try: return status, json.loads(out), dict(answer)
        except ValueError: return status, out, dict(answer)
    def put(self, what, name, kind, body, who, more="", **k):
        s, f, _ = self.ask(what, "POST", f"/v1/storage/small?filename={urllib.parse.quote(name, safe='')}{more}", body, who, kind, **k)
        return f["id"] if s == 201 else None
    def fetch(self, what, url, method="GET", heads=()):
        if not url: return self.say(f"[{what}] there is no address")
        u = urllib.parse.urlsplit(url)
        return self.ask(what, method, u.path + (f"?{u.query}" if u.query else ""), heads=heads)
    def link(self, id, who):
        s, d, _ = self.ask("link", "GET", f"/v1/storage/files/{id}/download", who=who)
        return d["url"] if s == 200 else None
    def look(self, id, who):
        """A file from every side."""
        url = self.link(id, who)
        if url:
            self.fetch("taken", url); self.fetch("taken, HEAD", url, "HEAD"); self.fetch("taken, a part", url, heads=[("range", "bytes=0-3")])
        for w in ("", "?w=320", "?w=0", "?w=99999", "?w=x"):
            s, _, h = self.ask("preview", "GET", f"/v1/storage/files/{id}/preview{w}", who=who)
            if s == 302: self.fetch("preview taken", h["location"])
        for w in ("", "?w=320", "?w=640", "?w=5000"):
            s, _, h = self.ask("media", "GET", f"/media/{id}{w}")
            if s == 302: self.fetch("media taken", h["location"])

    # --- the folder and the database, from outside
    def db(self, sql, *args):
        c = sqlite3.connect(self.data / "karb.db", timeout=20)
        with c: rows = c.execute(sql, args).fetchall()
        c.close(); return rows
    def kept(self, what, data=None):
        data = data or self.data
        root = data / "storage"
        files = sorted((hashlib.sha256(p.read_bytes()).hexdigest()[:20], p.stat().st_size, len(p.relative_to(root).parts)) for p in root.rglob("*") if p.is_file() and p.name not in ("signing.key", "key"))
        self.say(f"[{what}] on disk: {len(files)} files", files)
        c = sqlite3.connect(f"file:{data / 'karb.db'}?mode=ro", uri=True)
        for table, order in (("storage_object", "created_at, id"), ("storage_quota", "subject_id"), ("storage_share", "created_at, id"), ("storage_variant", "object_id, name")):
            for row in c.execute(f"SELECT * FROM {table} ORDER BY {order}"): self.say(f"[{what}] {table}", row)
        events = [str(row) for row in c.execute("SELECT event, command, actor_kind, entity_type, entity_id, before, after FROM event_log WHERE entity_type LIKE 'storage%' OR event LIKE 'storage%' OR event LIKE 'end_user%' ORDER BY seq")]
        # Of calls made at once the order is nobody's promise: alike neighbours are written in one order.
        alike = lambda e: re.sub(r"[0-9a-f]{8}-[0-9a-f-]{27}", "", e)
        for _, group in itertools.groupby(events, alike):
            for e in sorted(self.mask(e) for e in group): self.say(f"[{what}] event", e)
        c.close()


def owner(s, name, role):
    subprocess.run([s.karb, "user", "add", "--config", s.data.parent / f"{s.data.name}.toml", "--username", name, "--role", role], input=f"invented-{name}-pass\n", text=True, check=True, capture_output=True)
    status, heads, _ = s.raw("POST", "/v1/auth/login", json.dumps({"username": name, "password": f"invented-{name}-pass"}).encode(), [("content-type", "application/json")])
    assert status == 204, status
    return dict(heads)["set-cookie"].split(";")[0]


def customer(s, n):
    """A customer signed in: the code of an SMS cannot be read, so the session is written as the sign-in writes it."""
    id, token, now = f"01900000-0000-7000-8000-{n:012d}", f"{n:064x}", datetime.datetime.now(datetime.UTC)
    at = lambda d: (now + datetime.timedelta(days=d)).strftime("%Y-%m-%dT%H:%M:%S.000Z")
    s.db("INSERT INTO end_user (id, phone, created_at, last_seen_at) VALUES (?, ?, ?, ?)", id, f"0912000{n:04d}", at(0), at(0))
    s.db("INSERT INTO end_user_session (token_hash, end_user_id, created_at, expires_at) VALUES (?, ?, ?, ?)", hashlib.sha256(token.encode()).hexdigest(), id, at(0), at(9))
    return id, f"karb_member={token}"


def walk(s, lang, n):
    say = lambda t: s.say(f"##### {lang}: {t}")
    command = lambda name, js: s.ask(name, "POST", f"/v1/commands/{name}", who=boss, js=js)
    global boss
    if n == 0:
        s.boss, s.writer = owner(s, "owner", "admin"), owner(s, "writer", "writer")
    boss, writer = s.boss, s.writer
    v = s.db("SELECT version FROM settings WHERE \"group\" = 'languages'")
    command("settings.update", {"group": "languages", "version": v[0][0] if v else 0, "value": {"base": lang, "enabled": []}})
    if n == 0: command("modules.set_enabled", {"module": "cad", "enabled": True})
    (one, a), (two, b) = customer(s, 10 * n + 1), customer(s, 10 * n + 2)

    say("types, as a file and as media")
    for kind in ("file", "media"):
        for name, (ct, body) in {**PICTURES, **PLAIN}.items():
            id = s.put(f"{kind} {name}", name, ct, body, boss, f"&kind={kind}")
            if id: s.look(id, boss)
    say("names")
    for name in NAMES:
        id = s.put(f"name {name[:20]!a}", name, "text/plain", b"x", boss)
        if id: s.fetch("named", s.link(id, boss))
    s.ask("no name", "POST", "/v1/storage/small", b"x", boss, "text/plain"); s.ask("odd kind", "POST", "/v1/storage/small?filename=a&kind=x", b"x", boss, "text/plain")
    say("sizes")
    for size in (0, 1, 65535, 65536, 65537, 1048575, 1048576, 1048577, 3000000):
        for chunked in (False, True):
            id = s.put(f"{size} bytes, chunked {chunked}", "s.bin", "application/octet-stream", bytes(size), boss, chunked=chunked)
            if id: s.fetch("size", s.link(id, boss)); s.ask("gone", "DELETE", f"/v1/storage/files/{id}", who=boss)

    say("in parts")
    big = bytes(range(256)) * 25000
    def begin(size=len(big), name="بزرگ.bin", ct="application/octet-stream", **more):
        st, p, _ = s.ask("begin", "POST", "/v1/storage/uploads", who=boss, js={"filename": name, "content_type": ct, "size_bytes": size, **more})
        return {**p, "id": p["file"]["id"]} if st == 201 else {"id": "none", "parts": []}
    def parts(plan, body=big):
        out, size = [], plan.get("part_size", 0)
        for i, p in enumerate(plan["parts"]):
            u = urllib.parse.urlsplit(p["url"]); st, _, h = s.ask("part", "PUT", f"{u.path}?{u.query}", body[i * size:(i + 1) * size])
            out.append({"part_number": p.get("part_number", i + 1), "etag": h.get("etag", "")})
        return out
    finish = lambda plan, p: s.ask("finish", "POST", f"/v1/storage/uploads/{plan['id']}/complete", who=boss, js={"parts": p})
    plan = begin(); done = parts(plan); finish(plan, done); s.look(plan["id"], boss); finish(plan, done)
    u = urllib.parse.urlsplit(plan["parts"][0]["url"]); s.ask("a part after the end", "PUT", f"{u.path}?{u.query}", b"late")
    for what in ("reversed", "one missing", "wrong tag", "none"):
        plan = begin(); p = parts(plan)
        finish(plan, {"reversed": p[::-1], "one missing": p[:1], "wrong tag": [{**p[0], "etag": '"0"'}, *p[1:]], "none": []}[what])
        s.ask("give up", "DELETE", f"/v1/storage/uploads/{plan['id']}", who=boss); s.ask("give up again", "DELETE", f"/v1/storage/uploads/{plan['id']}", who=boss); finish(plan, p)
    plan = begin(len(big) - 5); finish(plan, parts(plan)); plan = begin(len(big) + 5); finish(plan, parts(plan))
    for size in (0, 1, 12000000, 12000001, -1): begin(size)
    begin(9, "../x", "text/html", expires_in_hours=1); begin(9, expires_in_hours=0); begin(9, expires_in_hours=999999); begin(9, kind="media"); begin(9, ct="image/png", kind="media"); begin(9, subject_id="bad subject!"); begin(9, nonsense=1)
    for q in ("", "?k=x&u=y&n=1&e=9999999999&s=00"): s.ask("a part made up", "PUT", f"/blob/part{q}", b"x")
    with_words = PICTURES["photo.jpg"][1]; plan = begin(len(with_words), "عکس.jpg", "image/jpeg", kind="media"); finish(plan, parts(plan, with_words)); s.look(plan["id"], boss)
    plan = begin(len(HTML), "نه عکس.jpg", "image/jpeg", kind="media"); finish(plan, parts(plan, HTML))

    say("links")
    id = s.put("to share", "هدیه.txt", "text/plain", b"gift", boss)
    share = lambda f, **js: s.ask("share", "POST", f"/v1/storage/files/{f}/shares", who=boss, js=js)[1]
    for hours in (0, 1, 720, 721, -1): share(id, expires_in_hours=hours)
    share(id, expires_in_hours=1, max_downloads=0)
    l = share(id, expires_in_hours=1, max_downloads=2); path = urllib.parse.urlsplit(l["url"]).path
    for i in range(3):
        st, _, h = s.ask(f"shared {i}", "GET", path)
        if st == 302: s.fetch("shared taken", h["location"])
    l = share(id, expires_in_hours=1, max_downloads=3); at_once = urllib.parse.urlsplit(l["url"]).path
    with concurrent.futures.ThreadPoolExecutor(12) as pool: got = sorted(pool.map(lambda i: s.raw("GET", at_once)[0], range(12)))
    s.say(f"twelve at once on a link for three: {got}")
    s.ask("shared, HEAD", "HEAD", path); s.ask("shared, changed", "GET", path[:-1] + ("a" if path[-1] != "a" else "b")); s.ask("shared, short", "GET", "/s/x")
    l = share(id, expires_in_hours=1); path = urllib.parse.urlsplit(l["url"]).path; s.ask("shared", "GET", path)
    s.db("UPDATE storage_share SET expires_at = '2020-01-01T00:00:00.000Z' WHERE id = ?", l["share"]["id"]); s.ask("shared, expired", "GET", path)
    l = share(id, expires_in_hours=1); path = urllib.parse.urlsplit(l["url"]).path
    for i in range(2): s.ask("taken back", "DELETE", f"/v1/storage/shares/{l['share']['id']}", who=boss)
    s.ask("shared, taken back", "GET", path); s.ask("the links", "GET", f"/v1/storage/files/{id}/shares", who=boss)
    say("the signed address, changed and expired")
    url = s.link(id, boss); u = urllib.parse.urlsplit(url); q = dict(urllib.parse.parse_qsl(u.query, keep_blank_values=True))
    for k in q:
        for new in (q[k] + "0", ""): s.fetch(f"changed {k}", f"{u.path}?{urllib.parse.urlencode({**q, k: new})}")
        s.fetch(f"without {k}", f"{u.path}?{urllib.parse.urlencode({x: y for x, y in q.items() if x != k})}")
    secret = bytes.fromhex((s.data / "storage/signing.key").read_text().strip())
    def signed(**new):
        p = {**q, **new}; m = hmac.new(secret, digestmod=hashlib.sha256)
        for x in ("get", p["k"], p["f"], p["t"], p["d"], p["e"]): x = x.encode(); m.update(struct.pack(">Q", len(x)) + x)
        return f"{u.path}?{urllib.parse.urlencode({**p, 's': m.hexdigest()})}"
    now = int(time.time())
    for what, new in (("signed anew", {}), ("a minute left", {"e": str(now + 60)}), ("expired a second ago", {"e": str(now - 1)}), ("long expired", {"e": "1"}), ("no time", {"e": "x"}), ("inline html", {"t": "text/html", "d": "i"}), ("inline picture", {"t": "image/png", "d": "i"}), ("another key", {"k": "../../karb.db"}), ("a name with a break", {"f": "a\r\nb: c"})): s.fetch(what, signed(**new))
    for m in ("POST", "PUT", "DELETE"): s.ask(m, m, f"{u.path}?{u.query}")

    say("whose it is")
    mine, theirs = s.put("one's", "مدرک من.pdf", "application/pdf", PLAIN["paper.pdf"][1], a), s.put("two's", "مدرک دیگری.jpg", "image/jpeg", PICTURES["photo.jpg"][1], b)
    chat = s.put("the owner's chat", "گفتگو.txt", "text/plain", b"talk", boss, "&subject=chat"); s.put("for a customer", "برای او.txt", "text/plain", b"for", boss, f"&subject={one}"); s.put("one as another", "x.txt", "text/plain", b"x", a, f"&subject={two}")
    for who, name in ((a, "one"), (b, "two"), ("", "nobody"), ("karb_member=made-up", "made up"), (writer, "writer"), (boss, "owner")):
        for f in (mine, theirs, chat, id):
            for m, p in (("GET", "/download"), ("GET", "/preview"), ("GET", "/shares")): s.ask(f"{name}", m, f"/v1/storage/files/{f}{p}", who=who)
        for p in ("", "?kind=media", "?kind=x", f"?subject={two}", "?limit=2", "?limit=0", "?before=x"): s.ask(f"{name} lists", "GET", f"/v1/storage/files{p}", who=who)
        s.ask(f"{name}'s room", "GET", "/v1/storage/quota", who=who); s.ask(f"{name} asks two's room", "GET", f"/v1/storage/quota?subject={two}", who=who)
        s.ask(f"{name} begins", "POST", "/v1/storage/uploads", who=who, js={"filename": "a", "content_type": "text/plain", "size_bytes": 9}); s.ask(f"{name} shares", "POST", f"/v1/storage/files/{mine}/shares", who=who, js={"expires_in_hours": 1})
        s.ask(f"{name} sets room", "PUT", "/v1/storage/quota", who=who, js={"subject_id": two, "max_bytes": 5000000}); s.put(f"{name}, media", "m.png", "image/png", PICTURES["small.png"][1], who, "&kind=media"); s.put(f"{name}, empty", "e", "text/plain", b"", who)
    for f in (theirs, id, chat): s.ask("one deletes another's", "DELETE", f"/v1/storage/files/{f}", who=a)
    s.ask("as a customer", "GET", "/v1/storage/files", who=f"{boss}; {a}", heads=[("x-karb-as", "member")]); s.ask("both cookies", "GET", "/v1/storage/files?limit=1", who=f"{boss}; {a}"); s.ask("from another site", "DELETE", f"/v1/storage/files/{mine}", who="", heads=[("cookie", a), ("origin", "https://evil.example")])

    say("no more room")
    s.ask("room set", "PUT", "/v1/storage/quota", who=boss, js={"subject_id": two, "max_bytes": 1500000})
    for size in (900000, 900000, 10, 10**6): s.put(f"two puts {size}", "پر.bin", "application/octet-stream", bytes(size), b); s.ask("room", "GET", "/v1/storage/quota", who=b)
    for m in (0, -1, 2**60): s.ask("room set", "PUT", "/v1/storage/quota", who=boss, js={"subject_id": two, "max_bytes": m})
    s.ask("room set", "PUT", "/v1/storage/quota", who=boss, js={"subject_id": "team", "max_bytes": 2000000})
    with concurrent.futures.ThreadPoolExecutor(8) as pool:
        got = sorted(pool.map(lambda i: s.raw("POST", "/v1/storage/small?filename=t&subject=team", bytes(300000), [("cookie", boss), ("content-type", "text/plain")])[0], range(16)))
    s.say(f"sixteen at once into room for six: {got}"); s.ask("the team's room", "GET", "/v1/storage/quota?subject=team", who=boss)

    say("a document and a picture for the assistant")
    if n == 0:
        for c in ("engine.assistant.set", "engine.documents.set", "ai.pictures.set"): command(c, {"on": True})
    texts = {"متن.txt": "متن خیالی برای خواندن\n".encode(), "قرارداد.docx": DOCX, "paper.pdf": PLAIN["paper.pdf"][1], "run.exe": b"MZ\0\0", "empty.txt": b"", "broken.docx": b"PK\3\4nothing", "long.txt": ("سطر خیالی\n" * 20000).encode()}
    ids = {k: s.put(k, k, "application/octet-stream", v, boss) for k, v in texts.items()}
    pics = [s.put(k, k, *PICTURES[k], boss) for k in ("photo.jpg", "clear.png", "small.png")]
    def chat_with(what, **js):
        ASKED.clear(); s.ask(what, "POST", "/v1/agent/chat", who=js.pop("who", boss), js={"text": "بخوان", **js})
        for x in ASKED:
            x = re.sub(r"data:image/[a-z]+;base64,[A-Za-z0-9+/=]+", lambda m: "<picture %s>" % hashlib.sha256(m.group(0).encode()).hexdigest()[:20], x)
            s.say(f"[{what}] the model was sent {len(json.loads(x)['messages'])} messages:", json.dumps(json.loads(x)["messages"][-1], ensure_ascii=False)[:3000])
    for k, f in ids.items(): chat_with(f"reads {k}", document=f)
    chat_with("reads a customer's", document=mine); chat_with("reads its own chat's", document=chat); chat_with("reads nothing", document="nope"); chat_with("the writer reads", document=ids["متن.txt"], who=writer)
    for p in ([pics[0]], pics[:2], pics, [ids["متن.txt"]], [theirs]): chat_with(f"sees {len(p)}", attachments=p)

    say("the whole site is full")
    held = []
    for i in range(20):
        st, p, _ = s.ask("a place taken", "POST", "/v1/storage/uploads", who=boss, js={"filename": "جا", "content_type": "text/plain", "size_bytes": 12000000, "subject_id": f"team-{i}"})
        if st != 201: break
        held.append(p["file"]["id"])
    s.put("when full", "x", "text/plain", b"x", boss); s.put("when full, two", "x", "text/plain", b"x", b)
    for h in held: s.ask("a place given back", "DELETE", f"/v1/storage/uploads/{h}", who=boss)
    say("deleted")
    f = s.put("to delete", "پاک.jpg", *PICTURES["photo.jpg"], boss, "&kind=media"); url = s.link(f, boss); l = share(f, expires_in_hours=1); _, _, h = s.ask("media", "GET", f"/media/{f}?w=640")
    for i in range(2): s.ask("delete", "DELETE", f"/v1/storage/files/{f}", who=boss)
    s.fetch("the old address", url); s.ask("the old link", "GET", urllib.parse.urlsplit(l["url"]).path); s.look(f, boss); s.fetch("the old picture", h.get("location", "/none")); s.ask("its links", "GET", f"/v1/storage/files/{f}/shares", who=boss); share(f, expires_in_hours=1); chat_with("reads a deleted one", document=f)

    say("an account erased with its files")
    s.kept("before"); s.ask("erase, not confirmed", "POST", "/u/account/erase", b"confirm=no", a, "application/x-www-form-urlencoded"); s.ask("still there", "GET", "/v1/storage/files", who=a)
    url = s.link(mine, a); s.ask("erase", "POST", "/u/account/erase", b"confirm=yes", a, "application/x-www-form-urlencoded")
    s.ask("after it", "GET", "/v1/storage/files", who=a); s.fetch("the old address", url); s.ask("the owner looks", "GET", f"/v1/storage/files?subject={one}", who=boss); s.ask("two's are there", "GET", "/v1/storage/files", who=b)
    s.kept("after")
    if n == 0:  # room for the second language
        for (f,) in s.db("SELECT id FROM storage_object WHERE state = 'ready' AND subject_id IN ('site', 'team')"): s.raw("DELETE", f"/v1/storage/files/{f}", heads=[("cookie", boss)])


def restored(s):
    """The backup and a copy of the files, started as a site of its own with some things overdue: the sweep of a start."""
    keep = [s.put(f"kept {i}", f"ماندنی {i}.txt", "text/plain", b"keep %d" % i, s.boss) for i in range(4)]
    s.ask("half an upload", "POST", "/v1/storage/uploads", who=s.boss, js={"filename": "نیمه", "content_type": "text/plain", "size_bytes": 9})
    top = Path(os.environ["RECORD"]).parent; folder = top / f"restored-{s.data.name}"; folder.mkdir()
    subprocess.run([s.karb, "backup", "--config", top / f"{s.data.name}.toml", "--dir", top / f"backup-{s.data.name}"], check=True, capture_output=True)
    s.ask("deleted after the backup", "DELETE", f"/v1/storage/files/{keep[0]}", who=s.boss)
    shutil.copy(next((top / f"backup-{s.data.name}").glob("karb-*.db")), folder / "karb.db"); shutil.copytree(s.data / "storage", folder / "storage")
    c = sqlite3.connect(folder / "karb.db")
    with c:
        c.execute("UPDATE storage_object SET expires_at = '2020-01-01T00:00:00.000Z' WHERE id = ?", (keep[1],))
        c.execute("UPDATE storage_object SET created_at = '2020-01-01T00:00:00.000Z' WHERE state = 'uploading'"); c.execute("UPDATE storage_object SET deleted_at = '2020-01-01T00:00:00.000Z' WHERE state = 'deleted'")
    c.close()
    with socket.socket() as free: free.bind(("127.0.0.1", 0)); port = free.getsockname()[1]
    text = (top / f"{s.data.name}.toml").read_text().replace(str(s.data), str(folder)).replace(s.host, f"127.0.0.1:{port}"); (top / f"restored-{s.data.name}.toml").write_text(text)
    log = open(top / f"restored-{s.data.name}.log", "w"); p = subprocess.Popen([s.karb, "serve", "--config", top / f"restored-{s.data.name}.toml"], stdout=log, stderr=log)
    try:
        was, s.host = s.host, f"127.0.0.1:{port}"
        for _ in range(100):
            try:
                if s.raw("GET", "/healthz")[0] == 200: break
            except OSError: time.sleep(.2)
        time.sleep(3)
        for f in keep: s.look(f, s.boss)
        s.ask("the list", "GET", "/v1/storage/files?limit=200", who=s.boss)
    finally: p.terminate(); p.wait(30); s.host = was
    s.kept("restored and swept", folder)
    s.say("the sweep said:", re.findall(r"storage sweep.*", re.sub(r"\x1b\[[0-9;]*m", "", (top / f"restored-{s.data.name}.log").read_text())))


def main():
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 18555), Model); threading.Thread(target=server.serve_forever, daemon=True).start()
    top, logs, counts = Path(os.environ["RECORD"]).parent, [], []
    for name in ("OLD", "NEW"):
        s = Side(name)
        try:
            for n, lang in enumerate(("fa", "en")): walk(s, lang, n)
            restored(s)
        finally: (top / f"files-{name.lower()}.log").write_text("\n".join(s.log) + "\n")
        logs.append(s.log); counts.append(s.count)
    differ = [x for x in difflib.unified_diff(*logs, "old", "new", lineterm="", n=0) if not x.startswith(("---", "+++", "@@"))]
    print(f"{counts[0]} and {counts[1]} requests, {len(logs[0])} and {len(logs[1])} lines, {len(differ)} lines differ")
    for x in differ[:60]: print(x[:600])
    with open(os.environ["RECORD"], "a") as f: f.write(f"{counts[0]} and {counts[1]} requests, {len(logs[0])} and {len(logs[1])} lines written down, **{len(differ)} differ**.\n")
    return 1 if differ else 0


if __name__ == "__main__":
    sys.exit(main())
