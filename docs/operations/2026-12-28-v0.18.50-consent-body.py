import csv, html, io, pickle
OUT.mkdir(parents=True, exist_ok=True)
os.environ["NO_PROXY"] = os.environ["no_proxy"] = "127.0.0.1"
SECOND = "en" if SITE == "fa" else "fa"
TEXT_OF = {"fa": 0, "ar": 1, "en": 2, "pt": 2}   # the order of the three sentences in the shop's wording
ip = [20]
def address():
    ip[0] += 1
    return f"203.0.113.{ip[0]}"
def get(path):
    s, h, b = http("GET", path, ip=address())
    return s, h, b
def must(name, js):
    s, _, b = http("POST", f"/v1/commands/{name}", js, cookie=cookie, ip="198.51.100.9")
    assert s in (200, 201), (name, s, b)
    return json.loads(b) if b else None
def make(kind, data): return must(f"{kind}.create", {"data": data})["id"]

def seed():
    must("settings.update", {"group": "languages", "version": 0, "value": {"base": SITE, "enabled": [SECOND]}})
    for m in ("shop", "leads"): must("modules.set_enabled", {"module": m, "enabled": True})
    cat = make("shop_category", {"name": "لوازم", "slug": "things", "position": 1, "attributes": [], "published": True})
    make("shop_product", {"name": "قاب نمونه", "slug": "case", "code": "C1", "category": cat, "price_rial": 2500000, "in_stock": True,
                          "photos": [], "description": "", "attributes": [], "published": True})
    make("shop_delivery_method", {"name": "پیک", "price_rial": 600000, "position": 1, "active": True})
    make("shop_settings", {"key": "site", "on_delivery": True, "card": True, "card_number": "6037 9975 9999 9993",
                           "card_holder": "نمونه", "after_note": "تماس"})
    def page(slug, blocks): return make("page", {"slug": slug, "title": f"صفحه {slug}", "published": True, "doc": {"sections": [{"blocks": blocks}]}})
    home = page("home", [{"id": "t", "type": "text", "props": {"markdown": "متن"}}])
    contact = page("contact", [{"id": "contact", "type": "form", "props": {"title": "فرم", "target": "lead", "submit_label": "بفرست"}}])
    def translate(kind, id_, fields): must("translation.set", {"target_type": kind, "target_id": id_, "lang": SECOND, "fields": fields, "published": True})
    translate("settings", "site", {"name": "Second"})
    translate("settings", "chrome", {})
    translate("page", home, {"title": "Home", "block:t/markdown": "Text"})
    translate("page", contact, {"title": "Contact", "block:contact/title": "Form", "block:contact/submit_label": "Send"})

def order(prefix, n):
    """One order through the public checkout under `prefix`; (row id, the sentence beside the tick, status page path)."""
    client = address()
    s, h, b = http("GET", f"{prefix}/checkout?items=case%3A1", ip=client)
    assert s == 303, (prefix, s, b[:300])
    where = h["location"]
    s, _, page_ = http("GET", where, ip=client)
    assert s == 200, (where, s)
    val = lambda k: html.unescape((re.search(rf'name="{k}" value="([^"]*)"', page_) or [None, ""])[1])
    action = html.unescape(re.search(r'class="lead shop-checkout" method="post" action="([^"]*)"', page_)[1])
    tick = page_[page_.index('name="agree"'):]
    shown = html.unescape(tick[tick.index("<span>") + 6:tick.index("</span>")])
    form = {"website": "", "items": "case:1", "key": val("key"), "quoted": val("quoted"), "name": f"خریدار {n}", "mobile": f"0912000{n:04d}",
            "province": "فارس", "city": "شیراز", "address": "خیابان نمونه", "postal_code": "", "note": "", "delivery": val("delivery"),
            "payment_method": "card", "agree": "1"}
    before = {r[0] for r in q("SELECT id FROM shop_shop_order")}
    s, h, b = http("POST", action, form=form, ip=client)
    assert s == 303 and "/orders/" in h["location"], (prefix, s, h.get("location"), b[:600])
    new_ = {r[0] for r in q("SELECT id FROM shop_shop_order")} - before
    assert len(new_) == 1
    return new_.pop(), shown, h["location"]

def send_form(prefix, lang, n):
    client = address()
    s, _, page_ = http("GET", f"{prefix}/contact", ip=client)
    assert s == 200, (prefix, s)
    form = owner.fill_form(page_, "contact", "contact", n)
    assert form, page_[-1500:]
    assert (dict(form).get("lang", "") == lang), (prefix, form)
    before = q("SELECT count(*) FROM leads_lead")[0][0]
    s, h, b = http("POST", "/f/contact/contact", form=form, ip=client)
    assert s == 303 and q("SELECT count(*) FROM leads_lead")[0][0] == before + 1, (s, b[:600])

def dashboard_order(n):
    """An order a person makes in the dashboard: no page, so no sentence was shown; its row id."""
    before = {r[0] for r in q("SELECT id FROM shop_shop_order")}
    delivery = q("SELECT id FROM shop_shop_delivery_method")[0][0]
    make("shop_order", {"items": "case:1", "delivery": delivery, "payment_method": "card", "name": f"خریدار {n}", "mobile": f"0912000{n:04d}",
                        "province": "فارس", "city": "شیراز", "address": "خیابان نمونه", "postal_code": "", "note": "", "agree": "1"})
    new_ = {r[0] for r in q("SELECT id FROM shop_shop_order")} - before
    assert len(new_) == 1
    return new_.pop()

def from_a_page(step):
    """The second language's product page is served and leads on within that language."""
    s, _, page_ = get(f"/{SECOND}/products/case")
    links = sorted({l for l in re.findall(r'(?:href|action|data-[a-z-]+)="(/[^"]*)"', page_) if "cart" in l or "checkout" in l})
    info(f"{step}: links of the second language's product page to the cart or checkout: {links}")
    check(f"{step}: the second language's product page leads to that language's cart or checkout",
          s == 200 and links and all(l.startswith(f"/{SECOND}/") for l in links), (s, links))

def expect_dashboard(step, oid, new_program):
    stored, kind = agreed(oid)
    want = SENTENCES[TEXT_OF[SITE]] if new_program else PERSIAN
    check(f"{step}: the dashboard's order stores the {'base language' if new_program else 'Persian'} sentence", kind == "text" and stored == want, (stored, want))

def export():
    """The shop orders as the dashboard's data browser exports them (CSV); row id -> {column: value}."""
    s, _, b = http("POST", "/v1/daftar/export", js={"table": "shop_shop_order"}, cookie=cookie, ip="198.51.100.9")
    assert s == 200, (s, b[:400])
    b = b.lstrip("\ufeff")
    rows = list(csv.DictReader(io.StringIO(b)))
    info(f"export columns: {sorted(rows[0])}")
    return b, {r["id"]: r for r in rows}

def raw_rows(table):
    """id -> every column as (name, type, quoted value); for `data`, every JSON field with its type too."""
    c = sqlite3.connect(f"file:{data / 'karb.db'}?mode=ro", uri=True)
    cols = [r[1] for r in c.execute(f'PRAGMA table_info("{table}")')]
    got = {}
    for r in c.execute(f'SELECT id, {", ".join(f"typeof({chr(34)}{x}{chr(34)}), quote({chr(34)}{x}{chr(34)})" for x in cols)} FROM "{table}"'):
        row = [(x, r[1 + 2 * i], r[2 + 2 * i]) for i, x in enumerate(cols)]
        row += [(f"data.{k}", t, v) for k, t, v in c.execute(f'SELECT key, type, quote(value) FROM "{table}", json_each("{table}".data) WHERE "{table}".id = ?', (r[0],))]
        got[r[0]] = row
    c.close()
    return got
def both(): return {t: raw_rows(t) for t in ("shop_shop_order", "leads_lead")}

def reads(pages):
    got = {}
    for kind in ("shop_order", "lead"):
        s, _, b = http("GET", f"/v1/entities/{kind}?limit=200", cookie=cookie, ip="198.51.100.9")
        assert s == 200, (kind, s, b[:300])
        for i in json.loads(b)["items"]: got[f"{kind} {i['id']}"] = i
    for p in pages:
        s, _, b = http("GET", p, ip=address())
        got["GET " + p] = (s, re.sub(r'(nonce="|name="(?:token|qv|key|_csrf)" value=")[^"]*', r"\1X", b))
    return got

def program(binary, tag):
    global cookie
    assert ctl("upgrade", "site", binary, tag) == 0
    systemctl("stop", "karb@site.service"); systemctl("start", "karb@site.service"); assert wait_up(); cookie = login()

def lanes(step, n):
    """An order and a form in each language; lane -> (order id, sentence shown, status page)."""
    got = {}
    for k, (lane, prefix, lang) in enumerate((("base", "", ""), ("second", f"/{SECOND}", SECOND))):
        got[lane] = order(prefix, n + k)
        send_form(prefix, lang, n + k)
        info(f"{step}, {lane} language: shown «{got[lane][1]}»")
    return got

agreed = lambda oid: q("SELECT json_extract(data, '$.agreed_to'), json_type(data, '$.agreed_to') FROM shop_shop_order WHERE id = ?", (oid,))[0]
def expect(step, made, new_program):
    for lane, (oid, shown, _) in made.items():
        stored, kind = agreed(oid)
        lang = SITE if lane == "base" else SECOND
        if new_program or lane == "second" or SITE == "fa":
            check(f"{step}: the order in the {lane} language ({lang}) stores the sentence the buyer was shown", kind == "text" and stored == shown, (stored, shown))
        else:
            check(f"{step}: the order in the base language ({lang}) stores the Persian sentence, not the one shown",
                  kind == "text" and stored != shown and stored == PERSIAN, (stored, shown))

info(f"old {run(OLD, '--version').stdout.strip()}, new {run(NEW, '--version').stdout.strip()}, base {SITE}, second {SECOND}, plant {PLANT or 'none'}")
shutil.copy(OLD, lib / "versions" / "karb-old-bin")
(lib / "sites" / "site").symlink_to(lib / "versions" / "karb-old-bin")
assert run(OLD, "migrate", "--config", str(cfg)).returncode == 0
assert run(OLD, "user", "add", "--username", "owner", "--role", "admin", "--config", str(cfg), inp=PW + "\n").returncode == 0
systemctl("start", "karb@site.service"); assert wait_up(); cookie = login()
seed()
systemctl("stop", "karb@site.service"); systemctl("start", "karb@site.service"); assert wait_up(); cookie = login()
PERSIAN = None

print("== 1. the old program", flush=True)
from_a_page("old")
old_made = lanes("old", 1)
src = (ROOT / "crates/modules/shop/src/order_pages.rs").read_text()
SENTENCES = re.findall(r'"shop\.order\.agree",\s*"([^"]*)"', src)  # one word table per language since v0.18.50
# the old program is held to the same rule as the new one
assert len(SENTENCES) == 3, SENTENCES
PERSIAN = SENTENCES[0]
expect("old", old_made, True)
old_dash = dashboard_order(5)
expect_dashboard("old", old_dash, True)
old_rows = both()
pages = [m[2] for m in old_made.values()]
old_reads = reads(pages)

print("== 2. the new program (karb-ctl upgrade)", flush=True)
program(NEW, "new")
if PLANT in ("text", "type"):
    sql = ("UPDATE shop_shop_order SET data = json_set(data, '$.agreed_to', 'PLANTED') WHERE id = ?" if PLANT == "text"
           else "UPDATE shop_shop_order SET data = CAST(data AS BLOB) WHERE id = ?")
    k = sqlite3.connect(data / "karb.db"); assert k.execute(sql, (old_made["base"][0],)).rowcount == 1; k.commit(); k.close()
    info(f"PLANTED {PLANT} on the old base-language order")
same = lambda a, b: [(t, i, [(x, y) for x, y in zip(a[t][i], b[t].get(i, [])) if x != y]) for t in a for i in a[t] if b[t].get(i) != a[t][i]]
check("after the update: the old orders and forms are stored as before, column by column with types", not same(old_rows, both()), same(old_rows, both()))
got = reads(pages)
check("after the update: the old orders, forms and status pages read as before", all(got.get(k) == v for k, v in old_reads.items()),
      [k for k, v in old_reads.items() if got.get(k) != v])
from_a_page("new")
new_made = lanes("new", 11)
expect("new", new_made, True)
new_dash = dashboard_order(15)
expect_dashboard("new", new_dash, True)
new_rows = both()
pages += [m[2] for m in new_made.values()]
new_reads = reads(pages)
new_csv, new_exported = export()
made_new = [m[0] for m in new_made.values()] + [new_dash]
want = {i: agreed(i)[0] for i in made_new}
check("new: its export holds each of its orders' sentences as stored", all(new_exported[i]["data.agreed_to"] == want[i] for i in made_new))
shape = lambda rows: {t: sorted({tuple((c, k) for c, k, _ in r) for r in rows[t].values()}) for t in rows}
check("new rows have the old rows' columns, fields and types", shape(old_rows) == shape(new_rows), (shape(old_rows), shape(new_rows)))

print("== 3. back (karb-ctl upgrade with the old program)", flush=True)
if PLANT == "lost":
    k = sqlite3.connect(data / "karb.db"); assert k.execute("DELETE FROM leads_lead WHERE rowid = (SELECT max(rowid) FROM leads_lead)").rowcount == 1; k.commit(); k.close()
    info("PLANTED lost: one form row deleted")
if PLANT == "export":
    k = sqlite3.connect(data / "karb.db"); assert k.execute("UPDATE shop_shop_order SET data = json_set(data, '$.agreed_to', 'PLANTED') WHERE id = ?", (new_made["base"][0],)).rowcount == 1; k.commit(); k.close()
    info("PLANTED export: one new order's sentence changed before the way back")
program(OLD, "back")
check("back: every order and form, old and new, is stored as the new program left it, column by column with types", not same(new_rows, both()), same(new_rows, both()))
check("back: the old orders are stored as before the update", not same(old_rows, both()), same(old_rows, both()))
got = reads(pages)
check("back: every order, form and status page reads as the new program served it", got == new_reads,
      [k for k in set(got) | set(new_reads) if got.get(k) != new_reads.get(k)])
back_csv, back_exported = export()
check("back: the old program exports the orders byte for byte as the new program exported them", back_csv == new_csv, (len(new_csv), len(back_csv)))
got_ = {i: back_exported.get(i, {}).get("data.agreed_to") for i in made_new}
check("back: each order the new program wrote is exported by the old one with its sentence as stored", got_ == want, (want, got_))
for i in made_new:
    s_, _, b_ = http("GET", f"/v1/entities/shop_order/{i}", cookie=cookie, ip="198.51.100.9")
    check(f"back: an order the new program wrote opens in the old one with its sentence as stored", s_ == 200 and json.loads(b_)["data"]["agreed_to"] == want[i], (s_, b_[:200]))
info("back: sentences of the new program's orders as exported: " + str(sorted(set(got_.values()))))
back_made = lanes("back", 21)
expect("back", back_made, True)
back_dash = dashboard_order(25)
expect_dashboard("back", back_dash, True)
ends = both()
check("back: after the old program's new orders, the earlier rows are still as the new program left them",
      all(ends[t].get(i) == row for t in new_rows for i, row in new_rows[t].items()))
check("audit verify after the way back", audit(OLD)[0] == 0, audit(OLD))
(OUT / "kept.pickle").write_bytes(pickle.dumps((old_rows, new_rows, both(), old_reads, new_reads)))
info(f"checks: {counts}")
sys.exit(1 if counts["FAIL"] else 0)
