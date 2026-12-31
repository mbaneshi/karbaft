#!/usr/bin/env python3
"""Access keys, MCP and the engine by code, by use: two programs, and each on the database the other wrote.

    cc -shared -fPIC -O2 -o /tmp/clock.so docs/operations/by-use/pause/clock.c -ldl
    CLOCK_SO=/tmp/clock.so scripts/by-use <old> <new> --features=mcp,leads,shop --dashboard=none \\
        -- python3 docs/operations/by-use/keys/keys.py

Four sites, each begun, stopped and started twice more: old old old, new new new, old new old, new old new. All
four have to write down the same, line by line: every answer, and every row of mcp_key and of the four key tables
with its types. All data is invented, nothing goes outside. Exit 0: no difference, and the rules hold on all four.
"""
import concurrent.futures, datetime, difflib, hashlib, json, os, re, sys, time
from pathlib import Path
HERE = Path(__file__).resolve().parent.parent
sys.path[:0] = [str(HERE / "files"), str(HERE / "pause")]
import pause
from files import owner

TABLES = ("mcp_key", "mcp_key_unpublished", "mcp_api_grant", "mcp_api_request", "mcp_api_idempotency")


class Chain(pause.Site):
    def __init__(self, name, programs):
        os.environ[f"{name}_URL"], os.environ[f"{name}_DATA"], os.environ[f"{name}_KARB"] = os.environ["OLD_URL"], os.environ["OLD_DATA"], programs[0]
        super().__init__(name, 9); self.programs, self.names, self.read = programs, {}, 0  # port 9: nobody is there
        self.answers, self.doors, self.whole = [], [], False
    def say(self, *words):
        """An object's keys in one order: which comes first says nothing."""
        line = " ".join(map(str, words)); head, brace, tail = line.partition(" | {")
        if brace:
            try: line = f"{head} | {json.dumps(json.loads('{' + tail), ensure_ascii=False, sort_keys=True)}"
            except ValueError: pass
        super().say(line)
    def mask(self, text):
        text = re.sub(r"written (\S+ +)?karb_mcp_[A-Za-z0-9_-]{43,}(x|,\S+)?", lambda m: f"written {m[1] or ''}<the key>{(m[2] or '')[:1]}", str(text)); text = re.sub(r"KARB_MCP_[A-Z0-9_-]+", "<UPPER>", text)
        text = re.sub(r"karb_mcp_[A-Za-z0-9_-]{20,}", lambda m: self.names.setdefault(m.group(0), f"<KEY{len(self.names)}>"), str(text))
        text = text if self.whole else text.replace(" | cache-control: no-store", "").replace(" ->  |", " |").replace("202 |  |", "202 |")  # who has it is asked by itself
        text = re.sub(r'"token": ?"[A-Za-z0-9_-]{43}"', '"token":"<LINK>"', text); text = re.sub(r"0\.18\.\d+-\d+-g[0-9a-f]+", "<VERSION>", text); text = re.sub(r"retry-after: \d+", "retry-after: <SOON>", text)
        return super().mask(text)
    def do(self, name, who=None, **js): return self.ask(name, "POST", f"/v1/commands/{name}", who=self.boss if who is None else who, js=js)
    def ask_with(self, key, what, method, path, js=None, body=None, **heads):
        h = [("authorization", f"Bearer {key}")] if key is not None else []; h += [(k.replace("_", "-"), v) for k, v in heads.items()]
        if js is not None: body = json.dumps(js).encode()
        status, out, got = self.ask(what, method, path, body or b"", kind="application/json" if body else None, heads=h)
        self.answers.append((self.karb, what, method, path.split("?")[0], status, got.get("cache-control"))); return status, out, got
    def bare(self, what, method, path, body=b"", **heads):
        """As a program sends it: nothing of a browser, only what is given here."""
        status, answer, out = self.raw(method, path, body, [(k.replace("_", "-"), v) for k, v in heads.items()]); got = dict(answer)
        self.count += 1; self.say(f"[{what}] {method} {path[:200]} -> {status} | " + " | ".join(f"{a}: {b}" for a, b in answer) + f" | {out.decode(errors='replace') if 'json' in got.get('content-type', '') else str(len(out)) + ' bytes'}")
        if "Bearer karb_mcp_" in str(heads.get("authorization")): self.answers.append((self.karb, what, method, path.split("?")[0], status, got.get("cache-control")))
        return status, out, got
    def mcp(self, key, method, params=None, id=1, what=None): return self.ask_with(key, what or method, "POST", "/v1/mcp", {"jsonrpc": "2.0", "id": id, "method": method, **({"params": params} if params is not None else {})})[1]
    def tool(self, key, name, **args): return self.mcp(key, "tools/call", {"name": name, "arguments": args}, what=f"call {name}")
    def api(self, key, name, js, **heads): return self.ask_with(key, f"by code {name}", "POST", f"/v1/api/commands/{name}", js, **heads)
    def look(self, what):
        for t in TABLES:
            cols = [c[1] for c in self.db(f"PRAGMA table_info({t})")]
            # The last use stands in the key's row or, from this batch on, in a note of its own: the later one counts.
            noted = t == "mcp_key" and self.db("SELECT 1 FROM sqlite_master WHERE name = 'mcp_key_used'")
            of = lambda c: "nullif(max(coalesce(last_used_at, ''), coalesce((SELECT at FROM mcp_key_used u WHERE u.key_id = mcp_key.id), '')), '')" if noted and c == "last_used_at" else c
            rows = self.db(f"SELECT {', '.join(f'typeof({of(c)}), quote({of(c)})' for c in cols)} FROM {t} ORDER BY rowid")
            self.say(f"[{what}] {t}: {len(rows)} rows of", *cols)
            for r in rows: self.say("   ", " | ".join(f"{a}:{b}" for a, b in zip(r[::2], r[1::2])))
        for t, c in (("mcp_key", "created_at"), ("mcp_key", "expires_at"), ("mcp_key", "coalesce(last_used_at, created_at)"), ("mcp_key", "coalesce(revoked_at, created_at)"), ("mcp_api_idempotency", "created_at")):
            self.say(f"[{what}] {t}.{c}: badly shaped", self.db(f"SELECT count(*) FROM {t} WHERE {c} NOT GLOB '20[0-9][0-9]-[0-9][0-9]-[0-9][0-9]T[0-9][0-9]:[0-9][0-9]:[0-9][0-9].[0-9][0-9][0-9]Z'"))
        for r in self.db("SELECT status, origin, command, input, summary, provenance FROM proposal ORDER BY rowid"): self.say(f"[{what}] proposal", r)
        for r in self.db("SELECT event, command, actor, actor_kind, cause, entity_type, entity_id, before, after, changed FROM event_log WHERE seq > ? AND (entity_type IN ('mcp_key', 'user', 'proposal') OR entity_type LIKE 'shop%') ORDER BY seq", self.read): self.say(f"[{what}] event", r)
        self.read = self.db("SELECT max(seq) FROM event_log")[0][0]


def product(cat, name, slug, published=True, price=1000): return {"data": {"name": name, "slug": slug, "code": slug.upper(), "category": cat, "price_rial": price, "in_stock": True, "photos": [], "description": "توضیح ساختگی", "attributes": [], "published": published}}
def proposed(r): return ((r.get("result") or {}).get("structuredContent") or {}).get("proposal_id") if isinstance(r, dict) else None


def begin(s):
    say = lambda t: s.say(f"##### {t}")
    s.start(); s.boss, s.mate, s.third, s.fourth, s.writer = (owner(s, n, r) for n, r in (("owner", "admin"), ("mate", "admin"), ("third", "admin"), ("fourth", "admin"), ("writer", "writer")))
    who = {u: i for u, i in s.db("SELECT username, id FROM users")}
    for m in ("shop", "mcp"): s.do("modules.set_enabled", module=m, enabled=True)
    cat = s.do("shop_category.create", data={"name": "نوشیدنی", "slug": "drinks", "position": 1, "attributes": [], "published": True})[1]["id"]
    s.tea, s.draft = s.do("shop_product.create", **product(cat, "چای", "tea"))[1]["id"], s.do("shop_product.create", **product(cat, "قهوه", "coffee", False))[1]["id"]; s.cat = cat

    say("keys made, and refused")
    new = lambda who=None, **js: s.do("mcp.key.create", who, **js)[1].get("key")
    K = s.K = {"all": new(label="دستیار رومیزی"), "types": new(label="فقط کالا", types=["shop_product", "shop_product"]), "drafts": new(label="  با پیش‌نویس  ", unpublished=True),
         "api": new(label="حسابداری", api=["shop_product.update", "shop_product.create", "shop_product.find", "shop_product.create", "shop_category.read"]), "api drafts": new(label="انبار", api=["shop_product.find", "shop_product.read", "shop_product.create"], unpublished=True), "other api": new(label="دیگری", api=["shop_product.create"])}
    for bad in ({"label": ""}, {"label": " "}, {"label": "ا" * 61}, {}, {"label": "x", "types": []}, {"label": "x", "types": ["Bad Name"]}, {"label": "x", "types": ["t"] * 51}, {"label": "x", "api": []}, {"label": "x", "api": ["nodot"]}, {"label": "x", "api": ["shop_product.find"], "types": ["shop_product"]}, {"label": "x", "api": ["lead.find"]}, {"label": "x", "extra": 1}): new(**bad)
    new(s.writer, label="نویسنده"); new("", label="هیچ‌کس"); s.do("mcp.key.list"); s.do("mcp.key.list", s.mate); s.do("mcp.key.list", s.writer); s.do("mcp.key.list", extra=1)
    for p in ("/v1/mcp/types", "/v1/api/names"):
        for w in (s.boss, s.writer, ""): s.ask("the screen", "GET", p, who=w)
    s.look("keys made")

    say("MCP: hello, the list, the reads")
    for n, k in {**K, "no key": None, "a wrong one": "karb_mcp_" + "x" * 43, "not ours": "other", "empty": ""}.items():
        s.say(f"--- {n}"); s.mcp(k, "initialize", {"protocolVersion": "2025-03-26"}); s.mcp(k, "tools/list")
        for a in ({}, {"rows": "all"}, {"rows": "public"}, {"q": "چای"}): s.tool(k, "shop_product__find", **a)
        for a in ({"id": s.tea}, {"id": s.draft}, {"id": "nobody"}, {}): s.tool(k, "shop_product__read", **a)
        s.tool(k, "shop_category__find"); s.tool(k, "settings__update", x=1)
    for v in ({"protocolVersion": "1999"}, {}, None): s.mcp(K["all"], "initialize", v)
    s.mcp(K["all"], "ping"); s.mcp(K["all"], "resources/list"); s.mcp(K["all"], "tools/call", {"arguments": {}}); s.mcp(K["all"], "tools/call", {"name": "shop_product__find", "arguments": [1]}); s.mcp(K["all"], "ping", id="text")
    for raw in (b"{", b"[]", b'[{"jsonrpc":"2.0","id":1,"method":"ping"}]', b"{}", b'{"method":"notifications/initialized"}', b'{"id":1,"result":{}}'): s.ask_with(K["all"], raw.decode(), "POST", "/v1/mcp", body=raw)
    s.ask_with(K["all"], "get", "GET", "/v1/mcp"); s.ask("a session is no key", "POST", "/v1/mcp", who=s.boss, js={"jsonrpc": "2.0", "id": 1, "method": "ping"}); s.ask_with(K["all"], "a key is no session", "POST", "/v1/commands/mcp.key.list", {}); s.ask_with(K["all"], "a key is no session", "GET", "/v1/inbox")

    say("MCP: a change proposed, approved, refused")
    decide = s.decide = lambda id, yes: s.do("proposal.decide", id=id, approve=yes)
    a = proposed(s.tool(K["all"], "shop_product__create", **product(cat, "شربت", "sherbet"))); s.tool(K["all"], "shop_product__create", **product(cat, "شربت", "sherbet"))
    b = proposed(s.tool(K["types"], "shop_product__create", **product(cat, "دوغ", "doogh"))); c = proposed(s.tool(K["all"], "shop_product__update", id=s.tea, version=1, data={"price_rial": 2000}))
    for k, args in (("all", {"id": s.tea, "version": 9, "data": {"price_rial": 1}}), ("all", {"id": s.draft, "version": 1, "data": {"price_rial": 1}}), ("drafts", {"id": s.draft, "version": 1, "data": {"price_rial": 3000}}), ("all", {"id": s.tea, "version": 1, "data": {"price_rial": -1}}), ("all", {"id": s.tea, "data": {}}), ("all", {"id": "nobody", "version": 1, "data": {"price_rial": 1}})): s.tool(K[k], "shop_product__update", **args)
    s.tool(K["all"], "shop_product__create", data={}); s.tool(K["types"], "shop_category__create", data={"name": "x"}); s.tool(K["api"], "shop_product__create", **product(cat, "x", "x"))
    s.ask("the inbox", "GET", "/v1/inbox", who=s.boss); decide(a, True); decide(a, True); decide(a, False); decide(b, False); decide(c, True); decide("nobody", True); s.tool(K["all"], "shop_product__find"); s.tool(K["all"], "shop_product__create", **product(cat, "دوغ", "doogh")); s.look("proposed")

    say("by code")
    for n, k in {**K, "no key": None}.items():
        s.say(f"--- {n}"); s.ask_with(k, "what it may", "GET", "/v1/api/openapi.json")
        for name, js in (("shop_product.find", {}), ("shop_product.find", {"rows": "all"}), ("shop_product.read", {"id": s.draft}), ("shop_category.read", {"id": cat}), ("shop_category.create", {}), ("settings.update", {}), ("nothing", {})): s.api(k, name, js)
    s.ask_with(K["api"], "a list", "POST", "/v1/api/commands/shop_product.find", [1]); s.ask_with(K["api"], "broken", "POST", "/v1/api/commands/shop_product.find", body=b"{")
    say("the same request twice with one key")
    first, same = product(cat, "آب", "water"), lambda k="api", idem="سفارش-1".encode().hex(), js=None: s.api(K[k], "shop_product.create", js or product(cat, "آب", "water"), idempotency_key=idem)[1].get("proposal_id")
    w = [same(), same(), same()]; s.say("one proposal:", len(set(w)) == 1); same(js=product(cat, "آبِ دیگر", "water-2")); v = same("other api"); same(idem=" "); same(idem="k" * 200); same(idem="k" * 201); same(idem="refused", js={"data": {}}); same(idem="refused", js=product(cat, "پس از رد", "after")); s.first_repeat = w[0]
    for k, id in (("api", w[0]), ("other api", w[0]), ("other api", v), ("api", "nobody"), ("api", a)): s.ask_with(K[k], "where it stands", "GET", f"/v1/api/proposals/{id}")
    decide(w[0], True); s.ask_with(K["api"], "where it stands", "GET", f"/v1/api/proposals/{w[0]}"); s.say("asked again after it was approved, the same:", same() == w[0]); decide(v, False); s.ask_with(K["other api"], "where it stands", "GET", f"/v1/api/proposals/{v}"); same("other api")
    s.api(K["api"], "shop_product.update", {"id": s.tea, "version": 2, "data": {"price_rial": 2500}}); s.api(K["api"], "shop_product.update", {"id": s.tea, "version": 2, "data": {"price_rial": 2500}})
    body = json.dumps(product(cat, "هم‌زمان", "together")).encode(); n = s.db("SELECT count(*) FROM proposal")[0][0]
    with concurrent.futures.ThreadPoolExecutor(8) as pool: got = set(pool.map(lambda _: s.raw("POST", "/v1/api/commands/shop_product.create", body, [("authorization", f"Bearer {K['api drafts']}"), ("content-type", "application/json"), ("idempotency-key", "together")])[0], range(8)))
    s.say("eight at once: taken or 'not finished':", got <= {202, 409} and 202 in got, "proposals:", s.db("SELECT count(*) FROM proposal")[0][0] - n); s.look("by code")

    say("limits"); [s.api(K["other api"], "shop_product.create", product(cat, f"پر {i}", f"full-{i}")) for i in range(11)]
    s.on(61); s.say("130 in a minute:", (lambda g: [(x, g.count(x)) for x in sorted(set(g))])([s.raw("POST", "/v1/mcp", b'{"jsonrpc":"2.0","id":1,"method":"ping"}', [("authorization", f"Bearer {K['drafts']}"), ("content-type", "application/json")])[0] for _ in range(130)]))
    s.mcp(K["drafts"], "ping"); s.ask_with(K["drafts"], "by code too", "GET", "/v1/api/openapi.json"); s.mcp(K["all"], "ping", what="another key"); s.on(61); s.mcp(K["drafts"], "ping", what="a minute later")
    ten = [new(s.third, label=f"کلید {i}") for i in range(11)]; s.say("eleventh refused:", ten[10] is None and all(ten[:10]))

    say("revoked, switched off, a new password, a new link, another role")
    ids = [k["id"] for k in s.do("mcp.key.list", s.third)[1]["keys"]]; s.do("mcp.key.revoke", s.third, id=ids[0]); s.do("mcp.key.revoke", s.third, id=ids[0]); s.do("mcp.key.revoke", s.boss, id=ids[1]); s.do("mcp.key.revoke", s.third, id="nobody"); s.mcp(ten[9], "ping", what="revoked"); s.ask_with(ten[9], "revoked", "GET", "/v1/api/openapi.json"); s.mcp(ten[8], "ping", what="not revoked"); new(s.third, label="جای آن")
    m = [new(s.mate, label="همکار"), new(s.mate, label="همکار، کد", api=["shop_product.find"])]; s.mcp(m[0], "ping", what="before")
    s.do("users.set_active", id=who["mate"], active=False); s.mcp(m[0], "ping", what="switched off"); s.ask_with(m[1], "switched off", "GET", "/v1/api/openapi.json"); revoked = lambda u: not s.db("SELECT 1 FROM mcp_key WHERE user_id = ? AND revoked_at IS NULL", who[u]); s.say("its keys revoked:", s.wait(lambda: revoked("mate"), 25)); s.do("users.set_active", id=who["mate"], active=True); s.mcp(m[0], "ping", what="on again")
    f = new(s.fourth, label="چهارم"); s.do("users.set_role", id=who["fourth"], role="writer"); s.mcp(f, "tools/list", what="now a writer"); s.do("users.sign_in_link", id=who["fourth"]) ; s.say("revoked by the link:", s.wait(lambda: revoked("fourth"), 25)); s.mcp(f, "ping", what="after the link")
    s.ask("a new password", "POST", "/v1/auth/password", who=s.third, js={"current": "invented-third-pass", "new": "invented-third-new"}); s.say("revoked by the password:", s.wait(lambda: revoked("third"), 25)); s.mcp(ten[8], "ping", what="after the password")
    s.do("modules.set_enabled", module="mcp", enabled=False); s.mcp(K["all"], "ping", what="module off"); s.ask_with(K["api"], "module off", "GET", "/v1/api/openapi.json"); s.do("mcp.key.list"); s.do("modules.set_enabled", module="mcp", enabled=True); s.mcp(K["all"], "ping", what="on"); s.look("ended")


def doors(s):
    """Who comes in where. Its lines are kept apart: what the change means to alter is looked at by hand."""
    say, K, log = lambda t: s.say(f"##### {t}"), s.K, s.log
    s.log, s.whole = s.doors, True; s.on(61)
    for n, perms in (("keys-only", ["mcp:manage"]), ("retry-only", ["outbox:retry"]), ("nothing", ["none:none"])): s.db("INSERT INTO roles (id, name, perms) VALUES (?, ?, ?)", f"01900000-0000-7000-8000-0000000000{len(n):02d}", n, json.dumps(perms))
    for i in range(3): s.db("INSERT INTO outbox (id, channel, recipient, body, status, attempts, next_at, created_at, last_error, delivery) VALUES (?, 'bale', '4412', 'متن ساختگی', 'failed', 1, '2026-12-31T00:00:00.000Z', '2026-12-31T00:00:00.000Z', 'no answer', ?)", f"01900000-0000-7000-8000-00000000090{i}", "unknown" if i else None)
    staff = {r: owner(s, f"staff-{r}", r) for (r,) in s.db("SELECT name FROM roles ORDER BY name")}; s.say("kinds of staff:", *staff); everyone = {**staff, "nobody": "", "a made-up session": "karb_session=x"}
    SCREEN, INBOX = ("/v1/mcp/types", "/v1/api/names"), ("/v1/inbox", "/v1/outbox/failures")
    say("the screen's two reads and the inbox's two, for each kind of staff")
    for n, w in everyone.items():
        for p in SCREEN + INBOX: s.ask(n, "GET", p, who=w)
    for q in ("limit=1", "limit=0", "limit=201", "limit=-1", "limit=x", "limit=", "limit=1&limit=2", "limit=%ff", "x=1", "x=%ff", "%"):
        for p in SCREEN + INBOX: s.ask(f"asked with {q}", "GET", f"{p}?{q}", who=s.boss)
    for m in ("HEAD", "POST", "PUT", "DELETE", "OPTIONS"):
        for p in SCREEN + INBOX + ("/v1/mcp", "/v1/api/openapi.json", "/v1/api/commands/shop_product.find", "/v1/api/proposals/x"): s.ask(f"{m}", m, p, who=s.boss); s.ask_with(K["api"], f"{m} with a key", m, p)
    ping, find = b'{"jsonrpc":"2.0","id":1,"method":"ping"}', "/v1/api/commands/shop_product.find"
    KEYED = (("POST", "/v1/mcp", ping), ("GET", "/v1/api/openapi.json", b""), ("POST", find, b"{}"), ("GET", f"/v1/api/proposals/{s.first_repeat}", b""))
    say("a key where only staff may go")
    for n in ("all", "api", "api drafts"):
        s.on(61)
        for p in SCREEN + INBOX + ("/v1/auth/me", "/v1/commands", "/v1/entities/shop_product", "/v1/offers/1/preview", "/v1/plans", "/v1/wallet"): s.bare(f"{n}: a key alone", "GET", p, authorization=f"Bearer {K[n]}")
        for c, js in (("mcp.key.create", {"label": "x"}), ("mcp.key.list", {}), ("proposal.decide", {"id": s.first_repeat, "approve": True}), ("shop_product.find", {}), ("settings.update", {})): s.bare(f"{n}: a key alone", "POST", f"/v1/commands/{c}", json.dumps(js).encode(), authorization=f"Bearer {K[n]}", content_type="application/json")
    say("staff and a customer where only a key may go")
    from files import customer
    _, member = customer(s, 1)
    for n, w in {**everyone, "a customer": member}.items():
        for m, p, b in KEYED: s.ask(n, m, p, b, w, "application/json" if b else None)
    say("a session and a key together"); s.on(61)
    for n, w in (("the owner's", s.boss), ("the writer's", s.writer), ("a made-up", "karb_session=x")):
        for m, p, b in KEYED + tuple(("GET", p, b"") for p in SCREEN + INBOX):
            for k in ("api", "wrong"): s.bare(f"{n} session and a {'good' if k == 'api' else 'wrong'} key", m, p, b, cookie=w, authorization=f"Bearer {K.get(k, 'karb_mcp_' + 'x' * 43)}", content_type="application/json", sec_fetch_site="same-origin")
    say("how a key is written"); s.on(61); good = K["api"]
    for a in (f"Bearer {good}", f"Bearer  {good} ", f"bearer {good}", f"BEARER {good}", f"Basic {good}", good, "Bearer", "Bearer ", f"Bearer {good}x", f"Bearer {good[:-1]}", f"Bearer {good.upper()[:20]}", "Bearer ü", f"Bearer {good},{good}"):
        for m, p, b in KEYED: s.bare(f"written {a}", m, p, b, authorization=a.encode("latin-1"), content_type="application/json")
    say("from a program, from a page of ours, from another site"); s.on(61)
    for n, h in (("a program", {}), ("our page", {"sec_fetch_site": "same-origin"}), ("another site", {"sec_fetch_site": "cross-site", "origin": "https://evil.example"}), ("another site, no fetch header", {"origin": "https://evil.example"}), ("our origin", {"origin": "http://by-use.localhost"})):
        for m, p, b in KEYED: s.bare(n, m, p, b, authorization=f"Bearer {good}", content_type="application/json", **h)
        s.bare(f"{n}, the inbox", "GET", "/v1/inbox", cookie=s.boss, **h)
    say("the body"); s.on(61); big = json.dumps({"jsonrpc": "2.0", "id": 1, "method": "ping", "x": "a" * 2_200_000}).encode()
    for t in ("application/json", "application/json; charset=utf-8", "APPLICATION/JSON", "application/vnd.x+json", "text/plain", "text/json", "", None):
        for p, b in (("/v1/mcp", ping), (find, b"{}"), (find, b"{"), ("/v1/mcp", b"")): s.bare(f"type {t}", "POST", p, b, authorization=f"Bearer {good}", **({"content_type": t} if t is not None else {}))
    for p in ("/v1/mcp", find, "/v1/api/commands/nothing"): s.bare("2.2 MB", "POST", p, big, authorization=f"Bearer {good}", content_type="application/json"); s.bare("2.2 MB, no key", "POST", p, big, content_type="application/json")
    for h in ("سفارش".encode(), b"\xff", b"a b", b"\t"): s.bare("an Idempotency-Key of odd bytes", "POST", "/v1/api/commands/shop_product.create", json.dumps(product(s.cat, "x", "odd")).encode(), authorization=f"Bearer {K['other api']}", content_type="application/json", idempotency_key=h)
    for p in ("/v1/api/openapi.json?x=%ff", "/v1/mcp?x=%ff", "/v1/api/proposals/%ff", "/v1/api/commands/%ff", "/v1/api/commands/a%2Fb", "/v1/mcp/", "/v1/api", "/v1/api/nothing"): s.bare("an odd address", "POST" if "mcp" in p or "commands" in p else "GET", p, ping if "mcp" in p or "commands" in p else b"", authorization=f"Bearer {good}", content_type="application/json")
    say("a part switched off"); s.on(61)
    offers = (("GET", "/v1/offers/1/preview", b""), ("GET", "/d/0123456789ab", b""))
    for module, asked in (("mcp", KEYED + tuple(("GET", p, b"") for p in SCREEN)), ("crm", offers)):
        for on in (False, True):
            s.do("modules.set_enabled", module=module, enabled=on); s.on(61)
            for n, w in {"the owner": s.boss, "the writer": s.writer, "keys only": staff["keys-only"], "nobody": "", "a customer": member}.items():
                for m, p, b in asked: s.ask(f"{module} {'on' if on else 'off'}: {n}", m, p, b, w, "application/json" if b else None)
            for k in (good, "karb_mcp_" + "x" * 43):
                for m, p, b in asked: s.bare(f"{module} {'on' if on else 'off'}: a {'good' if k == good else 'wrong'} key", m, p, b, authorization=f"Bearer {k}", content_type="application/json")
    s.do("modules.set_enabled", module="notices", enabled=False)
    say("the limit"); s.on(61)
    for i in range(122): s.raw("GET", "/v1/api/openapi.json", heads=[("authorization", f"Bearer {good}")])
    for m, p, b in KEYED: s.bare("over the limit", m, p, b, authorization=f"Bearer {good}", content_type="application/json")
    s.on(61); s.log, s.whole = log, False


def again(s, n):
    """On what the program before it wrote."""
    s.say(f"##### started again, {n}"); s.on(61); s.karb = s.programs[n]; s.start(); K = s.K; s.do("mcp.key.list")
    for k in K: s.mcp(K[k], "tools/list", what=f"{k}, the list"); s.tool(K[k], "shop_product__find", rows="all"); s.api(K[k], "shop_product.find", {}); s.ask_with(K[k], "what it may", "GET", "/v1/api/openapi.json")
    for k in list(K):
        if k.startswith("made in"): s.api(K[k], "shop_product.read", {"id": s.draft})
    s.say("the repeat of long ago is still that one:", s.api(K["api"], "shop_product.create", product(s.cat, "آب", "water"), idempotency_key="سفارش-1".encode().hex())[1].get("proposal_id") == s.first_repeat); s.ask_with(K["api"], "where it stands", "GET", f"/v1/api/proposals/{s.first_repeat}")
    K[f"made in {n}"] = s.do("mcp.key.create", label=f"ساختهٔ {n}", api=["shop_product.create", "shop_product.read", "shop_product.find"], unpublished=True)[1]["key"]; id = s.api(K[f"made in {n}"], "shop_product.create", product(s.cat, f"کالای {n}", f"thing-{n}"), idempotency_key=f"run-{n}")[1]["proposal_id"]; s.decide(id, True)
    for (p,) in s.db("SELECT id FROM proposal WHERE status = 'pending' ORDER BY rowid LIMIT 3"): s.decide(p, n == 1)
    s.do("mcp.key.revoke", id=s.db("SELECT id FROM mcp_key WHERE label = 'فقط کالا'")[0][0]); s.mcp(K["types"], "ping", what="revoked"); s.look(f"again {n}")


def end(s):
    say = lambda t: s.say(f"##### {t}"); K = s.K
    idem = "سفارش-1".encode().hex(); left = lambda: s.db("SELECT count(*) FROM mcp_api_idempotency")[0][0]
    say("a day later the repeats are forgotten"); s.on(25 * 3600); s.say("swept:", s.wait(lambda: left() == 0, 75)); s.look("a day later"); s.say("a new one now:", s.api(K["api"], "shop_product.create", product(s.cat, "آب", "water-3"), idempotency_key=idem)[1].get("proposal_id") != s.first_repeat)
    say("nobody decides"); id = s.api(K["api"], "shop_product.create", product(s.cat, "بی‌جواب", "unanswered"))[1]["proposal_id"]; s.on(40 * 86400); s.wait(lambda: s.db("SELECT status FROM proposal WHERE id = ?", id)[0][0] == "expired", 75); s.ask_with(K["api"], "where it stands", "GET", f"/v1/api/proposals/{id}"); s.mcp(K["all"], "ping", what="day 41")
    say("ninety days"); s.on(48.9 * 86400); s.mcp(K["all"], "ping", what="day 89"); s.on(1.5 * 86400)
    for k in K: s.mcp(K[k], "ping", what=f"{k}, expired"); s.ask_with(K[k], f"{k}, expired", "GET", "/v1/api/openapi.json")
    st, h, _ = s.raw("POST", "/v1/auth/login", b'{"username":"owner","password":"invented-owner-pass"}', [("content-type", "application/json")]); s.boss = dict(h)["set-cookie"].split(";")[0]
    s.do("mcp.key.list"); s.mcp(s.do("mcp.key.create", label="تازه")[1]["key"], "ping"); s.look("the end")
    db = s.db; rule = lambda what, ok: s.rules.append((what, ok))
    rule("no key stands in a table, only its hash", not [1 for t in TABLES for r in db(f"SELECT * FROM {t}") for v in r if "karb_mcp_" in str(v)] and all(db("SELECT 1 FROM mcp_key WHERE token_hash = ?", hashlib.sha256(k.encode()).hexdigest()) for k in K.values()))
    rule("no key stands in an event or in the program's log", not db("SELECT 1 FROM event_log WHERE coalesce(before, '') || coalesce(after, '') LIKE '%karb_mcp_%'") and "karb_mcp_" not in (s.top / f"{s.data.name}.log").read_text())
    rule("each change by an agent waited for the owner", not db("SELECT 1 FROM event_log WHERE actor_kind = 'agent' AND entity_type LIKE 'shop%' AND event LIKE '%created' AND cause NOT LIKE '%:%'"))
    rule("a key's rows name a key that is there", not db("SELECT key_id FROM mcp_key_unpublished UNION SELECT key_id FROM mcp_api_grant UNION SELECT key_id FROM mcp_api_request UNION SELECT key_id FROM mcp_api_idempotency EXCEPT SELECT id FROM mcp_key"))
    s.schema = [(n, re.sub(r"\s+", "", q or "")) for n, q in db("SELECT name, sql FROM sqlite_master WHERE name LIKE 'mcp%' OR tbl_name LIKE 'mcp%' ORDER BY name")]; s.columns = [db(f"PRAGMA table_info({t})") for t in TABLES]; s.schema = [x for x in s.schema if "mcp_key_used" not in x[0]]; s.noted = db("SELECT count(*) FROM mcp_key_used")[0][0] if db("SELECT 1 FROM sqlite_master WHERE name = 'mcp_key_used'") else None


def run(s):
    try: begin(s); doors(s); again(s, 1); again(s, 2); end(s)
    finally: s.stop()


def main():
    o, n = os.environ["OLD_KARB"], os.environ["NEW_KARB"]
    chains = {"OOO": [o, o, o], "NNN": [n, n, n], "ONO": [o, n, o], "NON": [n, o, n]}; sites = [Chain(k, v) for k, v in chains.items()]
    try:
        with concurrent.futures.ThreadPoolExecutor(4) as pool: list(pool.map(run, sites))
    finally: [(s.top / f"keys-{s.id}.log").write_text("\n".join(s.log) + "\n") for s in sites]
    said, bad, first = [], 0, sites[0]
    for s in sites:
        differ = [x for x in difflib.unified_diff(first.log, s.log, "old old old", s.id, lineterm="", n=0) if not x.startswith(("---", "+++", "@@"))]
        # A program from before the note does not know of it: the list it gives may say "never" of a key used under the other.
        use = lambda log: [re.sub(r'"last_used_at": (null|"<TIME>")', '"last_used_at": ?', x) for x in log]
        only_use = bool(differ) and len(set(s.programs)) > 1 and use(first.log) == use(s.log); bad += 0 if only_use else len(differ)
        said.append(f"{s.id}: {s.count} requests, {len(s.log)} lines written down, {len(differ)} differ from old alone{" (only in what the list says of the last use)" if only_use else ""}; columns the same: {s.columns == first.columns}, text of the schema the same but for white space: {s.schema == first.schema}; last uses noted beside: {s.noted}; " + "; ".join(f"{'holds' if ok else 'DOES NOT HOLD'}: {w}" for w, ok in s.rules)); bad += sum(not ok for _, ok in s.rules) + (s.columns != first.columns) + (s.schema != first.schema)
        print(said[-1]); [print("   ", x[:360]) for x in differ[:24]]
    old, new = sites[0], sites[1]; (old.top / "doors-old.log").write_text("\n".join(old.doors) + "\n"); (old.top / "doors-new.log").write_text("\n".join(new.doors) + "\n")
    tidy = lambda d: [x.replace(" | cache-control: no-store", "") for x in d]
    beside = [x for x in difflib.unified_diff(tidy(old.doors), tidy(new.doors), "old", "new", lineterm="", n=0) if not x.startswith(("---", "+++", "@@"))]
    said.append(f"The doors: {len(old.doors)} and {len(new.doors)} lines, {len(beside)} differ but for no-store; the same between the two sites of each program: {old.doors == sites[2].doors}, {new.doors == sites[3].doors}")
    for name, program in (("old", o), ("new", n)):
        got = [a for s in sites for a in s.answers if a[0] == program]; without = sorted({(m, p if not p.startswith("/v1/api/proposals") else "/v1/api/proposals/…", st) for _, _, m, p, st, c in got if c != "no-store"})
        said.append(f"Answers to a key on the {name} program: {len(got)}, without no-store {sum(a[5] != 'no-store' for a in got)}, of the kinds {without}")
    meant = ("limit=x]", "limit=]", "limit=1&limit=2]", "limit=%ff]", "[an odd address]", "[crm off: the owner]", "[crm off: the writer]", "[crm off: keys only]")
    other = [x for x in beside if not any(m in x for m in meant)]; given = [a for s in sites for a in s.answers if a[0] == n and 200 <= a[4] < 300]
    bad += len(other) + sum(a[5] != "no-store" for a in given); said.append(f"The doors, beyond what is meant to change: {len(other)}. Of {len(given)} answers given to a key by the new program {sum(a[5] == 'no-store' for a in given)} have no-store.")
    print("\n".join(said[-4:])); [print("   ", x[:330]) for x in beside]
    with open(os.environ["RECORD"], "a") as f: f.write("\n".join(said) + "\n")
    return 1 if bad else 0


if __name__ == "__main__": sys.exit(main())
