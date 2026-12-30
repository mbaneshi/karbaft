"""2026-12-30-v0.18.54-parts.py TREE OUT OLD NEW [PLANT]: PART=offers|ended|shop|pack|key, one behaviour kept across
a change of program. OLD is .53; with OLDV=35 (and KARB35) v0.18.35. FIRST=new starts on .54 and goes to the old
one. PLANT, by part: count | answer (offers), renew (ended), product (shop), double (pack), scope (key)."""
from pathlib import Path
import sys, os, datetime
plant_ = sys.argv[5] if len(sys.argv) > 5 else None
sys.argv = sys.argv[:5]
body = Path(__file__).with_name("2026-12-30-v0.18.54-common.py")
exec(compile(body.read_text(), str(body), "exec"))
O = os.environ.get("OLDV", "53")
PART = os.environ["PART"]
A, B = ("54", O) if os.environ.get("FIRST") == "new" else (O, "54")
REV = "v0.18.35" if O == "35" else "HEAD"
now = lambda: datetime.datetime.now(datetime.timezone.utc)
def records():
    out = {}
    for n, in q("SELECT name FROM sqlite_master WHERE type = 'table'"):
        if any(c[1] == "search_key" for c in q(f'PRAGMA table_info("{n}")')) or n in ("site_modules", "translation", "plan"):
            out[n] = q(f'SELECT count(*) FROM "{n}"')[0][0]
    return out
def table(kind):
    return next(n for n, in q("SELECT name FROM sqlite_master WHERE type = 'table'") if n.endswith("_" + kind))
def copy_row(t, where, data="data"):
    cols = [c[1] for c in q(f'PRAGMA table_info("{t}")')]
    picked = ", ".join("id || 1" if c == "id" else data if c == "data" else f'"{c}"' for c in cols)
    return write(f"""INSERT INTO "{t}" SELECT {picked} FROM "{t}" WHERE {where} LIMIT 1""")
LINK_OPENED = "json_extract(data, '$.kind') = 'link_opened'"
OTHER_SLUG = "json_set(data, '$.slug', 'copy')"
def stopped(fn):
    down(); got = fn(); systemctl("start", "karb@site.service"); assert wait_up(); return got
def fresh(pack):
    global cookie
    seed(pack, O, REV)
    if A != O:
        boot(O); down()   # made by the old program's pack, first run by the other
        switch(A, "first"); 
    else:
        boot(O); cookie = login()
    g["cookie"] = cookie
def go(v, label):
    switch(v, label); g["cookie"] = cookie
def make_offer():
    make = lambda kind, d: cmd(f"{kind}.create", {"data": d})["id"]
    biz = make("crm_business", {"name": "کسب‌وکار ساختگی", "category": "salon", "phone": "07100000001", "website": "https://s1.example"})
    deal = make("crm_opportunity", {"business": biz, "title": "سایت نمونه", "stage": "responded", "demo_url": "https://sample.example/preview"})
    s, _, b = req("POST", "/v1/commands/crm.offer.save", {"opportunity": deal, "what_we_do": "یک سایت خیالی", "included": "صفحهٔ نمونه", "price_rial": 1000000, "payment_terms": "نقدی", "valid_days": 14}, who=cookie)
    if s == 404: return None
    assert s == 200, (s, b)
    path = cmd("crm.offer.ready", {"id": b["id"]})["path"]
    link = cmd("crm.opportunity.attach_demo", {"opportunity": deal, "demo_url": "https://sample.example/preview"})["link_path"]
    return {"id": b["id"], "path": path, "deal": deal, "link": link}
def page(path, ip="198.51.100.31"): return http("GET", path, ip=ip)
def preview(offer): return http("GET", f"/v1/offers/{offer['id']}/preview", cookie=cookie, ip="198.51.100.32")
def opened(deal):
    return q(f"SELECT count(*) FROM \"{table('crm_activity')}\" WHERE json_extract(data, '$.opportunity') = ? AND json_extract(data, '$.kind') = 'link_opened'", (deal,))[0][0]
def open_link(offer, where):
    s, h, _ = page(offer["link"])
    check(f"{where}: the demo link leads to the demo", s == 302 and h.get("location") == "https://sample.example/preview", (s, h.get("location")))
def interested(offer):
    s, _, b = req("POST", "/v1/commands/crm.offer.list", {"opportunity": offer["deal"]}, who=cookie)
    return s == 200 and next(o for o in b["offers"] if o["id"] == offer["id"]).get("interested_at")

if PART == "offers":
    fresh("showcase"); modules_on("leads", "crm")
    offer = make_offer()
    if offer is None:
        skip(f"offers: no offer command on .{A}")
    else:
        where = f"made on .{A}"
        s, _, b = preview(offer); check(f"{where}: its preview reads", s == 200 and "یک سایت خیالی" in b, s)
        go(B, "to the other")
        s, _, b = page(offer["path"]); check(f"{where}: its page opens on .{B}", s == 200 and "یک سایت خیالی" in b, s)
        s, _, b = preview(offer); check(f"{where}: its preview reads on .{B}", s == 200 and "یک سایت خیالی" in b, s)
        open_link(offer, f".{B}"); check(f".{B}: opened count is 1", opened(offer["deal"]) == 1, opened(offer["deal"]))
        s, h, _ = http("POST", offer["path"], form={"website": ""}, ip="198.51.100.31")
        time.sleep(13)
        check(f"{where}: answered on .{B}", s == 303 and interested(offer), s)
        if plant_ == "answer": info(f"PLANTED rows: {stopped(lambda: write('UPDATE crm_offer SET interested_at = NULL WHERE id = ?', (offer['id'],)))}")
        go(A, "back")
        if plant_ == "count":
            info(f"PLANTED rows: {stopped(lambda: copy_row(table('crm_activity'), LINK_OPENED))}")
        check(f".{A}: the answer is still there", interested(offer))
        open_link(offer, f".{A}")
        check(f".{A}: a second open soon after is not counted again, the count stays 1", opened(offer["deal"]) == 1, opened(offer["deal"]))
        s, _, b = preview(offer); check(f".{A}: the preview still reads", s == 200, s)
        for bad in ("999999", "0"):
            info(f"a wrong number's preview: .{A} {page(f'/v1/offers/{bad}/preview')[0]} signed out, {http('GET', f'/v1/offers/{bad}/preview', cookie=cookie)[0]} signed in")
        chain("end", (A, B))
elif PART == "ended":
    fresh("showcase"); modules_on("leads", "crm")
    offer = make_offer()
    if offer is None:
        skip(f"ended: no offer command on .{A}")
    else:
        down()
        prices = top / "prices.toml"; prices.write_text('[[units]]\ncapability = "feature:module:crm"\nunit = "30d"\nrial_per_unit = 700\n')
        rc, said = cli(A, "wallet", "prices", "set", "--file", str(prices), "--off-modules", "sell")
        check("a price list that sells the module is set", rc == 0, said[-200:])
        until = (now() + datetime.timedelta(seconds=25)).strftime("%Y-%m-%dT%H:%M:%SZ")
        rc, said = cli(A, "entitlement", "grant", "--feature", "module:crm", "--until", until, "--note", "آزمایشی")
        check("the module is granted for a few seconds", rc == 0, said[-200:])
        time.sleep(30); systemctl("start", "karb@site.service"); assert wait_up()   # started after the end, so the gate has read it
        def seen(v):
            s, _, b = preview(offer); p, _, pb = page(offer["path"]); l, h, _ = page(offer["link"])
            s2, _, b2 = req("POST", "/v1/commands/crm.offer.list", {"opportunity": offer["deal"]}, who=cookie)
            got = {"preview": (s, "یک سایت خیالی" in b), "visitor page": (p, "یک سایت خیالی" in pb), "demo link": l, "list command": (s2, str(b2.get("code")) if isinstance(b2, dict) else "")}
            s3, _, b3 = req("POST", "/v1/commands/crm.offer.preview", {"id": offer["id"]}, who=cookie)
            got["own text"] = (s3, "یک سایت خیالی" in json.dumps(b3, ensure_ascii=False))
            info(f"subscription ended, on .{v}: {got}")
            if v == "54": check(".54: with the subscription ended the owner still reads the text of the offer, by the command", got["own text"] == (200, True), got["own text"])
            return got
        first = seen(A)
        check(f".{A}: the module is refused as ended", "subscription.ended" in first["list command"][1], first["list command"])
        go(B, "to the other"); other = seen(B)
        check(f".{B}: still refused as ended, and the visitor's page and demo link answer as on .{A}",
              "subscription.ended" in other["list command"][1] and other["visitor page"] == first["visitor page"] and other["demo link"] == first["demo link"], (first, other))
        go(A, "back")
        if plant_ == "renew":
            down(); rc, said = cli(A, "entitlement", "grant", "--feature", "module:crm", "--note", "کاشته"); info(f"PLANTED: the module granted again ({rc})")
            systemctl("start", "karb@site.service"); assert wait_up()
        again = seen(A)
        check(f".{A} again: answers as before", again == first, (first, again))
        chain("end", (A, B))
elif PART == "shop":
    fresh("mobile-shop")
    def steps():
        s, _, b = req("GET", "/v1/onboarding", who=cookie)
        return (s, {x["key"]: (x["done"], x["href"]) for x in b["steps"]} if s == 200 else {})
    def shop_steps(): return {k: v for k, v in steps()[1].items() if k in ("first_product", "delivery")}
    n_products = len(must("GET", "/v1/entities/shop_product?limit=100", who=cookie)["items"])
    if steps()[0] != 200: skip(f"shop: no setup checklist on .{A}")
    else:
        first = shop_steps(); info(f".{A}: {n_products} sample products; shop steps {first}")
        check(f".{A}: with only the sample products, the first own product is still open", n_products > 0 and first.get("first_product", (True,))[0] is False, first)
        def pay(on):
            rows = must("GET", "/v1/entities/shop_settings", who=cookie)["items"]
            v = {"on_delivery": on, "card": on, "card_number": "6037 9975 9999 9993", "card_holder": "نمونه"}
            if rows: must("PUT", f"/v1/entities/shop_settings/{rows[0]['id']}", {"data": {**rows[0]["data"], **v}, "version": rows[0]["version"]}, cookie)
            else: cmd("shop_settings.create", {"data": {"key": "site", **v}})
        pay(False)
        cat = must("GET", "/v1/entities/shop_category?limit=1", who=cookie)["items"][0]["id"]
        cmd("shop_product.create", {"data": {"name": "کالای خودم", "slug": "mine", "code": "M1", "category": cat, "price_rial": 1000, "in_stock": True, "photos": [], "description": "", "attributes": [], "published": True}})
        half = shop_steps()
        check(f".{A}: half done: the product step done, delivery open", half.get("first_product", (False,))[0] and not half.get("delivery", (True,))[0], half)
        go(B, "to the other")
        if plant_ == "product":
            sql = """DELETE FROM "%s" WHERE json_extract(data, '$.slug') = 'mine'""" % table("shop_product")
            info(f"PLANTED rows: {stopped(lambda: write(sql))}")
        check(f".{B}: the half-done list reads the same", shop_steps() == half, (half, shop_steps()))
        cmd("modules.set_enabled", {"module": "shop", "enabled": False})
        off = shop_steps(); info(f".{B}, shop switched off: shop steps {off}")
        go(A, "back with the shop off")
        info(f".{A}, shop switched off: shop steps {shop_steps()}")
        go(B, "over again")
        cmd("modules.set_enabled", {"module": "shop", "enabled": True})
        check(f".{B}: switched on again, the list is as it was", shop_steps() == half, (half, shop_steps()))
        pay(True)
        full = shop_steps()
        check(f".{B}: finished: both steps done", full.get("first_product", (False,))[0] and full.get("delivery", (False,))[0], full)
        go(A, "back finished")
        check(f".{A}: the finished list reads the same", {k: v[0] for k, v in shop_steps().items()} == {k: v[0] for k, v in full.items()}, (full, shop_steps()))
        chain("end", (A, B))
elif PART == "pack":
    PACKS = ["showcase", "mobile-shop", "salon"]
    pack = os.environ.get("PACK", "showcase")
    fresh(pack)
    folder = top / "old-tag" / "packs" / pack
    first = records()
    for turn, v in enumerate((B, A, B)):
        go(v, f"apply {turn + 1}")
        down(); rc, said = cli(v, "pack", "apply", "--pack", str(folder), "--demo")
        systemctl("start", "karb@site.service"); assert wait_up()
        check(f"{pack} applied again on .{v} ends 0", rc == 0, said.replace(str(top), "<folder>")[-300:])
        if plant_ == "double" and turn == 1:
            info(f"PLANTED rows: {stopped(lambda: copy_row(table('page'), '1', OTHER_SLUG))}")
        after = records()
        diff = {t: (first[t], after.get(t)) for t in first if first[t] != after.get(t)}
        check(f"after applying on .{v}: {sum(first.values())} records in {len(first)} tables, nothing doubled", not diff, diff)
    chain("end", (A, B))
elif PART == "key":
    fresh("showcase"); modules_on("mcp", "faq")
    keys = {"mcp": cmd("mcp.key.create", {"label": "کلید دستیار"})["key"], "api": cmd("mcp.key.create", {"label": "کلید برنامه", "api": ["faq_item.create"]})["key"]}
    def read():
        a = req("GET", "/v1/api/openapi.json", bearer=keys["api"]); n = req("GET", "/v1/api/names", who=cookie)
        t = req("POST", "/v1/mcp", {"jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": {}}, bearer=keys["mcp"])
        for got in (a, n, t): assert got[0] == 200, (got[0], str(got[2])[:200])
        doc = a[2]; doc.get("info", {}).pop("version", None)
        return {"openapi": doc, "names": n[2], "tools": t[2]["result"]["tools"]}
    first = read()
    info(f"key made on .{A}: {len(first['openapi'].get('paths', {}))} paths, {len(first['tools'])} tools")
    go(B, "to the other")
    if plant_ == "scope":
        info(f"PLANTED rows: {stopped(lambda: write('UPDATE mcp_api_grant SET name = ? WHERE name = ?', ('post.create', 'faq_item.create')))}")
    other = read()
    for k in first:
        check(f"the key made on .{A} reads the same {k} on .{B}", other[k] == first[k], sorted(set(json.dumps(first[k], sort_keys=True).split(',')) ^ set(json.dumps(other[k], sort_keys=True).split(',')))[:6])
    go(A, "back")
    check(f"and the same again on .{A}", read() == first)
    chain("end", (A, B))
end()
