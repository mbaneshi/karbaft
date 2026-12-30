"""The public doors of a made-up site, each as load (read the page, fill its form) and send (post what was read), so
that the program can be changed between the two. Used by the pages and causes scripts."""
import html as htmllib, datetime, collections
a_, b_ = source.index("\n# --- a booking through the public page"), source.index("\n# --- what a person can see of the four approvals")
exec(compile(source[a_:b_], str(script), "exec"), g)
seed_shop, booking_block = g["seed_shop"], g["booking_block"]  # confirm_order too, from the same slice
DOORS = ["contact", "booking", "order", "order through the cart", "payment claim", "shop request", "offer answer"]
serial = [0]
def nxt():
    serial[0] += 1
    return serial[0]
def ip_of(n): return f"198.18.{n // 250}.{n % 250 + 1}"

def forms(page_):
    """(action, fields as a browser would send them untouched) for every post form of the page."""
    found = []
    for m in re.finditer(r'(?is)<form\b([^>]*)>(.*?)</form>', page_):
        at = dict(re.findall(r'([a-z-]+)="([^"]*)"', m.group(1)))
        if at.get("method", "get").lower() != "post": continue
        fields = {}
        for tag in re.finditer(r'(?is)<input\b([^>]*)>|<textarea\b([^>]*)>(.*?)</textarea>|<select\b([^>]*)>(.*?)</select>|<button\b([^>]*)>', m.group(2)):
            attrs = tag.group(1) or tag.group(2) or tag.group(4) or tag.group(6) or ""
            a = dict(re.findall(r'([a-z-]+)="([^"]*)"', attrs))
            name, kind = a.get("name"), a.get("type", "text")
            if not name: continue
            if tag.group(5) is not None:
                options = [o for o in re.findall(r'<option value="([^"]*)"', tag.group(5)) if o]
                fields[name] = htmllib.unescape(options[0]) if options else ""
            elif kind == "checkbox": fields[name] = a.get("value", "on")
            elif kind == "radio": fields.setdefault(name, htmllib.unescape(a.get("value", "")))
            elif tag.group(6) is not None: fields.setdefault(name, htmllib.unescape(a.get("value", "")))
            else: fields[name] = htmllib.unescape(a.get("value", tag.group(3) or ""))
        found.append((htmllib.unescape(at.get("action", "")), fields))
    return found
def filled(fields, n):
    for k in fields:
        if fields[k] or k == "website": continue
        if k in ("phone", "mobile"): fields[k] = f"0912{n:07d}"
        elif k in ("digits",): fields[k] = "1234"
        elif k == "email": fields[k] = "a@example.com"
        else: fields[k] = "نمونه"
    return fields
def get(path, n):
    s, h, b = http("GET", path, ip=ip_of(n))
    for _ in range(3):
        if s not in (301, 302, 303): break
        path = h["location"].replace(BASE, "")
        s, h, b = http("GET", path, ip=ip_of(n))
    return s, path, b
def with_word(path, word):
    return path if word is None else path + ("&" if "?" in path else "?") + "from=" + urllib.parse.quote(word, safe="./")
def pick(page_, path, test):
    got = [f for f in forms(page_) if test(*f)]
    assert got, (path, [a for a, _ in forms(page_)], page_[:200])
    return got[0]

def booking_site():
    """A service that asks for an SMS code, with every day open."""
    make = lambda kind, d: cmd(f"{kind}.create", {"data": d})["id"]
    loc = make("location", {"name": "شعبهٔ ساختگی", "timezone": "Asia/Tehran"})
    who = make("provider", {"name": "متصدی ساختگی", "location": loc})
    svc = make("service", {"name": "خدمت ساختگی", "duration_min": 5, "location": loc})
    make("provider_service", {"provider": who, "service": svc})
    for d in ("sat", "sun", "mon", "tue", "wed", "thu", "fri"):
        make("availability_rule", {"provider": who, "weekday": d, "start": "00:00", "end": "23:55"})
    have = must("GET", "/v1/entities/booking_settings", who=cookie)["items"]
    v = {"sms_code": True, "min_notice_min": 0, "horizon_days": 120, "max_future_without_code": 50}
    if have: cmd("booking_settings.update", {"id": have[0]["id"], "data": {**have[0]["data"], **v}, "version": have[0]["version"]})
    else: make("booking_settings", {"key": "site", **v})
    return {"service": svc, "provider": who}
CHOSEN = {}
def site(pack="showcase", v="52", rev="HEAD"):
    global cookie
    seed(pack, v, rev); boot(v); globals()["cookie"] = login(); g["cookie"] = cookie
    modules_on("leads", "shop", "appointments", "crm")
    why = seed_shop(); assert why is None, why
    CHOSEN.update(booking_site())
    assert booking_block(), "no page with a booking block"

def offer_path():
    n = nxt()
    make = lambda kind, d: cmd(f"{kind}.create", {"data": d})["id"]
    biz = make("crm_business", {"name": f"کسب‌وکار ساختگی {n}", "category": "salon", "phone": f"0710000{n:04d}", "website": f"https://s{n}.example"})
    deal = make("crm_opportunity", {"business": biz, "title": "سایت نمونه", "stage": "responded", "demo_url": "https://sample.example/preview"})
    make("crm_site_audit", {"business": biz, "status": "ok", "site": f"s{n}.example", "https": True, "mobile": False, "booking": True, "contact": True, "score": 70,
                            "checked_at": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")})
    offer = cmd("crm.offer.save", {"opportunity": deal, "what_we_do": "یک سایت خیالی", "included": "صفحهٔ نمونه", "price_rial": 1000000, "payment_terms": "نقدی", "valid_days": 14})
    return cmd("crm.offer.ready", {"id": offer["id"]})["path"]

def load(door, word):
    """What the visitor's browser holds after reading the page: (door, action, fields, ip number)."""
    n = nxt()
    if door == "contact":
        s, path, page_ = get(with_word("/contact", word), n)
        action, fields = pick(page_, path, lambda a, f: a.startswith("/f/"))
        _, _, slug, block = action.split("?")[0].split("/")
        clean = page_.replace(htmllib.escape(action), action.split("?")[0]).replace(action, action.split("?")[0])
        fields = owner.fill_form(clean, slug, block, n)
        if "phone" in fields: fields["phone"] = f"0912{n:07d}"
    elif door == "booking":
        slug, block = booking_block()
        base = "/" if slug == "home" else "/" + slug
        for ahead in range(2 + n % 20, 40):
            day = (datetime.date.today() + datetime.timedelta(days=ahead)).isoformat()
            s, path, page_ = get(with_word(f"{base}?s={CHOSEN['service']}&p={CHOSEN['provider']}&d={day}", word), n)
            tokens = re.findall(r'<button name="token" value="([^"]*)"', page_)
            if tokens: break
        action, fields = pick(page_, path, lambda a, f: "/hold" in a)
        fields = filled({**fields, "token": htmllib.unescape(tokens[n % len(tokens)])}, n)
    elif door in ("order", "order through the cart", "payment claim"):
        start = "/cart?items=case%3A2" if door == "order through the cart" else "/checkout?items=case%3A2"
        if door == "order through the cart":
            s, path, page_ = get(with_word(start, word), n)
            link = next((htmllib.unescape(h_) for h_ in re.findall(r'href="(/checkout[^"]*)"', page_)), None)
            assert link, ("no way from the cart to the checkout", path, page_[:300])
            s, path, page_ = get(link, n)
        else:
            s, path, page_ = get(with_word(start, word if door == "order" else None), n)
        if word is not None and "from=" not in path and door != "payment claim": s, path, page_ = get(with_word(path, word), n)
        action, fields = pick(page_, path, lambda a, f: "key" in f)
        fields = filled({**fields, "province": "فارس", "city": "شیراز", "address": "خیابان نمونه", "postal_code": "", "note": "", "payment_method": "card", "agree": "1", "name": f"خریدار {n}", "mobile": f"0912{n:07d}"}, n)
        fields["postal_code"], fields["note"] = "", ""
        if door == "payment claim":
            s, h, _ = http("POST", action, form=fields, ip=ip_of(n))
            assert s == 303 and "/orders/" in h["location"], (s, h.get("location"))
            g["cookie"] = cookie
            st, said_ = g["confirm_order"]()
            assert st == 200, (st, said_)
            s, path, page_ = get(with_word(h["location"].replace(BASE, "").split("?")[0], word), n)
            action, fields = pick(page_, path, lambda a, f: "digits" in f)
            fields = filled(fields, n)
    elif door == "shop request":
        s, path, page_ = get(with_word("/products/case", word), n)
        action, fields = pick(page_, path, lambda a, f: "mobile" in f or "phone" in f)
        fields = filled(fields, n)
    elif door == "offer answer":
        s, path, page_ = get(with_word(offer_path(), word), n)
        action, fields = pick(page_, path, lambda a, f: "/proposal/" in a)
    return (door, action, fields, n)

def mark(): return q("SELECT COALESCE(MAX(seq), 0) FROM event_log")[0][0]
def lines_since(seq): return q("SELECT entity_type, event, cause, entity_id, before, after FROM event_log WHERE seq > ? ORDER BY seq", (seq,))
CREATED = {"contact": "lead.created", "order": "shop_order.created", "order through the cart": "shop_order.created", "payment claim": "shop_payment_claim.created",
           "shop request": "shop_request.created", "offer answer": "crm_offer_reply.created"}
def send(loaded, drop=None):
    """Posts what was read. Returns (taken, what the door answered, the log lines it left)."""
    door, action, fields, n = loaded
    fields = {k: v for k, v in fields.items() if k != drop}
    at_ = mark(); before_sms = len(sms)
    s, h, b = http("POST", action, form=fields, ip=ip_of(n))
    where = (h.get("location") or "").replace(BASE, "")
    said = (s, re.sub(r"[0-9a-f-]{20,}|key=[^&]*", "*", where))
    if door == "booking" and s == 303 and "/code/" in where:
        for _ in range(120):
            if len(sms) > before_sms: break
            time.sleep(0.25)
        code = re.search(r"(?<!\d)\d{4,6}(?!\d)", json.dumps(sms[-1], ensure_ascii=False).translate(str.maketrans("۰۱۲۳۴۵۶۷۸۹", "0123456789"))).group(0)
        _, path, page_ = get(where, n)
        action2, f2 = pick(page_, path, lambda a, f: "code" in f)
        f2["code"] = code
        CHOSEN["code step"] = (action2, f2, n)
        if CHOSEN.pop("stop at code", False):
            return (True, said, lines_since(at_))
        s, h, b = http("POST", action2, form=f2, ip=ip_of(n))
        where = (h.get("location") or "").replace(BASE, "")
        said = said + (s, re.sub(r"[0-9a-f-]{20,}", "*", where.split("?")[0]))
    new = lines_since(at_)
    if door == "booking": taken = s == 303 and "/done/" in where
    else: taken = any(e == CREATED[door] for _, e, *_ in new)
    return (taken, said, new)
def send_code(step):
    """The code step alone, with what an earlier page held."""
    action2, f2, n = step
    at_ = mark()
    s, h, b = http("POST", action2, form=f2, ip=ip_of(n))
    where = (h.get("location") or "").replace(BASE, "")
    return (s == 303 and "/done/" in where, (s, where.split("?")[0][-40:]), lines_since(at_))
def froms(lines): return sorted({(t, e, c) for t, e, c, *_ in lines if c and c.startswith("from:")})
