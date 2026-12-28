OUT.mkdir(parents=True, exist_ok=True)
NOW = datetime.datetime.now(datetime.timezone.utc)
TODAY = NOW.date()
def day(n): return (TODAY + datetime.timedelta(days=n)).isoformat()
PAST = (NOW - datetime.timedelta(days=3)).strftime("%Y-%m-%dT%H:%M:%S.000Z")
KINDS = ["crm_business", "crm_contact", "crm_opportunity", "crm_activity", "crm_outreach_draft", "crm_growth_asset",
         "crm_outreach_settings", "channels_thread", "channels_message", "redirects_rule", "shop_order"]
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
def drafts(opp): return [i for i in entities("crm_outreach_draft") if i["data"]["opportunity"] == opp]
def send_manual(opp, tag):
    made_ = must("crm.outreach.draft", {"opportunity": opp, "asset_tag": tag, "channel": "manual"})
    assert "id" in made_, made_
    check_ = must("crm.outreach.check", {"id": made_["id"]})
    a = must("crm.outreach.approve", {"id": made_["id"], "version": check_.get("version", item("crm_outreach_draft", made_["id"])["version"])})
    b = must("crm.outreach.mark_sent", {"id": made_["id"]})
    return made_["id"], a, b

_src = Path(__file__).read_text()
exec(compile(_src[_src.index("\ndef seed_shop"):_src.index("\ndef place_order")], "seed_shop", "exec"))

import datetime as _dt
QUIET = ((_dt.datetime.now(_dt.timezone.utc) + _dt.timedelta(hours=3, minutes=30)).hour + 12) % 23
def base():
    ids = {}
    for m in ("crm", "shop", "channels", "redirects", "licenses"):
        s, b = cmd("modules.set_enabled", {"module": m, "enabled": True})
        assert s == 200, (m, s, b)
    must("crm.outreach.settings_set", {"optout_line": "لغو ارسال: عدد ۱۱", "pulse_enabled": True, "followup_asset_tag": "followup",
                                       "referral_asset_tag": "referral", "max_followups": 1, "recontact_days": 1, "referral_after_days": 1,
                                       # this round ran at night in the site's zone: the made-up site's quiet hour is put half a day away
                                       "quiet_from_hour": QUIET, "quiet_to_hour": QUIET + 1})
    for tag in ("first", "followup", "referral"):
        make("crm_growth_asset", {"kind": "message", "title": tag, "tag": tag, "status": "approved", "body": f"سلام {{business}} ({tag})"})
    for i, key in enumerate(("log", "demo", "won", "pay", "fu", "ref", "c1", "c2")):
        biz = make("crm_business", {"name": f"کسب {key}", "city": "شیراز"})
        ids["p_" + key] = make("crm_contact", {"business": biz, "name": f"مخاطب {key}", "how_obtained": "نمونه", "phone": f"0912100{i:04d}"})
        ids["o_" + key] = make("crm_opportunity", {"business": biz, "title": f"فرصت {key}", "stage": "qualified"})
    for key in ("fu", "ref"):
        send_manual(ids["o_" + key], "first")
    put("crm_opportunity", ids["o_fu"], next_follow_up="2026-01-01T00:00:00.000Z")
    s = must("channels.send", {"contact_id": ids["p_c1"], "channel": "sms", "body": "پیام نخست", "purpose": "service"})
    assert s["outbox_id"], s
    ids["t1"] = s["thread_id"]
    assert seed_shop() is None
    make("redirects_rule", {"from": "/old-a", "to": "/"})
    make("redirects_rule", {"from": "/old-gone", "to": "", "kind": "gone"})
    lic = lambda i, sector: {"id": f"b{i:02}", "title": f"مجوز {i:02}", "sector": sector, "source_url": f"https://example.test/{i}",
                             "retrieved_at": "2026-11-25T19:06:48Z", "items": [{"kind": "cost", "seq": 1, "label": "عوارض", "amount": "100"}]}
    rows = [lic(i, "senfi") for i in range(20)] + [lic(i, "health") for i in range(20, 32)] + [lic(i, "noname") for i in range(32, 44)] + [lic(44, ""), lic(45, "سایر")]
    must("licenses.import", {"licenses": rows, "sectors": [{"slug": "senfi", "name": "صنفی"}, {"slug": "health", "name": "سلامت"}]})
    return ids

def order(n):
    """Places one order through the public checkout; returns (order id, what the two steps answered)."""
    ip = f"203.0.113.{n}"
    s, h, _ = req("GET", "/checkout?items=case%3A2", ip=ip, anon=True)
    assert s == 303, s
    where = h["location"]
    page_ = req("GET", where, ip=ip, anon=True)[2]
    val = lambda k: (re.search(rf'name="{k}" value="([^"]*)"', page_) or [None, ""])[1].replace("&amp;", "&")
    form = {"website": "", "items": "case:2", "key": val("key"), "quoted": val("quoted"), "name": f"خریدار {n}", "mobile": f"0912000{n:04d}",
            "province": "فارس", "city": "شیراز", "address": "خیابان نمونه", "postal_code": "", "note": "", "delivery": val("delivery"), "payment_method": "card", "agree": "1"}
    s2, h2, _ = req("POST", where, form=form, ip=ip, anon=True)
    assert s2 == 303 and "/orders/" in h2["location"], (s2, h2.get("location"))
    newest = max(entities("shop_order"), key=lambda i: i["data"]["number"])
    return newest["id"], [f"{where}", f"key-length {len(val('key'))}", h2["location"]], h2["location"]

def seen(id_):
    d = item("shop_order", id_)["data"]
    return {"seen_state": d["state"], "seen_payment": d["payment_state"]}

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

def scenario(ids):
    said = []
    def say(what, value): said.append((what, value))
    def do(what, name, js): r = cmd(name, js); say(what, r); return r[1]
    # channels (C1: a queued message updates its thread; C2: mark read)
    do("C1 send on the existing thread", "channels.send", {"contact_id": ids["p_c1"], "channel": "sms", "body": "دومی", "purpose": "service"})
    do("C1 send opening a thread", "channels.send", {"contact_id": ids["p_c2"], "channel": "sms", "body": "سلام", "purpose": "service"})
    do("send refused (no consent)", "channels.send", {"contact_id": ids["p_c2"], "channel": "sms", "body": "تبلیغ", "purpose": "marketing"})
    do("C2 mark read, unread 3", "channels.mark_read", {"thread_id": ids["t1"]})
    do("C2 mark read again", "channels.mark_read", {"thread_id": ids["t1"]})
    do("C2 mark read, no such thread", "channels.mark_read", {"thread_id": "0190aaaa-0000-7000-8000-000000000000"})
    do("reply on the thread", "channels.reply", {"thread_id": ids["t1"], "body": "پاسخ"})
    do("reply, no such thread", "channels.reply", {"thread_id": "0190aaaa-0000-7000-8000-000000000000", "body": "پاسخ"})
    # crm
    do("R1 log activity with next follow-up", "crm.log_activity", {"data": {"opportunity": ids["o_log"], "kind": "call", "occurred_at": PAST, "summary": "تماس", "next_follow_up": "2027-01-05T09:00:00.000Z"}})
    do("log activity without", "crm.log_activity", {"data": {"opportunity": ids["o_log"], "kind": "note", "occurred_at": PAST, "summary": "یادداشت"}})
    do("R2 attach demo", "crm.opportunity.attach_demo", {"opportunity": ids["o_demo"], "demo_url": "https://demo.example.ir/a"})
    do("R2 attach demo again (tag kept)", "crm.opportunity.attach_demo", {"opportunity": ids["o_demo"], "demo_url": "https://demo.example.ir/b"})
    do("R2 no such deal", "crm.opportunity.attach_demo", {"opportunity": "0190aaaa-0000-7000-8000-000000000000", "demo_url": "https://demo.example.ir/a"})
    do("R3 mark won", "crm.opportunity.mark_won", {"opportunity": ids["o_won"], "value_rial": 250000000})
    do("R3 mark won again", "crm.opportunity.mark_won", {"opportunity": ids["o_won"], "value_rial": 1})
    do("R3 no such deal", "crm.opportunity.mark_won", {"opportunity": "0190aaaa-0000-7000-8000-000000000000"})
    do("R4 record payment", "crm.payment.record", {"opportunity": ids["o_pay"], "amount_rial": 9000000, "paid_on": day(0), "reference": "REF-1"})
    do("R4 same reference", "crm.payment.record", {"opportunity": ids["o_pay"], "amount_rial": 1, "paid_on": day(0), "reference": "REF-1"})
    do("R4 second payment on a won deal", "crm.payment.record", {"opportunity": ids["o_pay"], "amount_rial": 5, "paid_on": day(-1), "reference": "REF-2"})
    do("R4 no such deal", "crm.payment.record", {"opportunity": "0190aaaa-0000-7000-8000-000000000000", "amount_rial": 5, "paid_on": day(0), "reference": "REF-3"})
    do("R6 pulse: a follow-up is due (none before)", "crm.pulse.run", {})
    fresh = [d for d in drafts(ids["o_fu"]) if d["data"]["state"] == "draft"]
    say("R6 the follow-up drafts", [d["data"]["reason"] for d in fresh])
    for d in fresh:
        do("approve follow-up", "crm.outreach.approve", {"id": d["id"], "version": d["version"]})
        do("mark follow-up sent", "crm.outreach.mark_sent", {"id": d["id"]})
    say("set the follow-up date past again", put("crm_opportunity", ids["o_fu"], next_follow_up="2026-01-02T00:00:00.000Z")[0])
    do("R6 pulse: the cap of 1 is reached", "crm.pulse.run", {})
    say("R6 drafts on the deal", sorted((d["data"]["state"], d["data"]["reason"]) for d in drafts(ids["o_fu"])))
    say("referral: deal won three days ago", put("crm_opportunity", ids["o_ref"], stage="payment_received", won_at=PAST)[0])
    asks = lambda: [d for d in drafts(ids["o_ref"]) if d["data"]["reason"].startswith("referral") or d["data"]["asset_tag"] == "referral"]
    for _ in range(60):
        if asks() and item("crm_opportunity", ids["o_ref"])["data"].get("referral_asked_at"): break
        time.sleep(0.5)
    say("R5 the one referral ask", [(d["data"]["state"], d["data"]["reason"]) for d in asks()])
    for d in asks():
        do("reject the ask", "crm.outreach.reject", {"id": d["id"]})
    say("clear referral_asked_at by a plain edit", put("crm_opportunity", ids["o_ref"], referral_asked_at=None)[0])
    make("crm_activity", {"opportunity": ids["o_ref"], "kind": "note", "occurred_at": PAST, "summary": "بعد"})
    say("trigger the subscription again", put("crm_opportunity", ids["o_ref"], next_action="دوباره")[0])
    time.sleep(8)
    say("R5 asked again? the drafts", [(d["data"]["state"], d["data"]["reason"]) for d in asks()])
    # redirects (the read path; the writes are the generic ones)
    a = make("redirects_rule", {"from": "/old-b/*", "to": "/two"})
    b = make("redirects_rule", {"from": "/old-c", "to": "/"})
    say("redirect update", put("redirects_rule", a, to="/", note="تازه")[0])
    s, _, body = req("DELETE", f"/v1/entities/redirects_rule/{b}?version={item('redirects_rule', b)['version']}")
    say("redirect delete", s)
    if PLANT == "answers":
        rid = next(i["id"] for i in entities("redirects_rule") if i["data"]["from"] == "/old-a")
        if NEW_SIDE: put("redirects_rule", rid, to="/planted")
    # shop (S2: the form key; S1: the returned day)
    placed = []
    for n in range(1, 6):
        oid, answers, page_of = order(n)
        placed.append((oid, page_of))
        say(f"S2 checkout {n}", answers)
    for n, (oid, _) in enumerate(placed[:4], 1):
        do(f"confirm payment {n}", "shop_order.confirm_payment", {"id": oid, **seen(oid)})
        do(f"cancel {n}", "shop_order.cancel", {"id": oid, "reason": "نمونه", **seen(oid)})
    first = placed[0][0]
    bad = [day(-2), day(2), day(-400), day(400), "", " ", "yesterday", day(0) + " ", " " + day(0), day(0) + "T00:00:00Z", day(0).replace("-", "/"),
           f"{TODAY.year}-{TODAY.month}-{TODAY.day}" if TODAY.month < 10 or TODAY.day < 10 else "2026-1-5", f"+{day(0)}", f"-{day(0)}", "0" + day(0),
           day(0)[2:], "2026-02-30", "2026-13-01", "2026-00-10", "۲۰۲۶-۱۲-۲۸", day(0) + "\u0000", "now", str(TODAY.toordinal() + 1721425)]
    for d_ in bad:
        do(f"S1 day {d_!r}", "shop_order.close_money", {"id": first, "outcome": "returned", "day": d_, **seen(first)})
    do("S1 no day at all", "shop_order.close_money", {"id": first, "outcome": "returned", **seen(first)})
    for (oid, _), n in zip(placed[:4], (-1, 0, 1, 0)):
        do(f"S1 returned, day today{n:+d}", "shop_order.close_money", {"id": oid, "outcome": "returned", "day": day(n), **seen(oid)})
    for n, (oid, page_of) in enumerate(placed, 1):
        s, _, b = req("GET", page_of, anon=True)
        say(f"order status page {n}", (s, scrub(b)))
    return said

def reads():
    got = {}
    for k in KINDS:
        s, _, b = req("GET", f"/v1/entities/{k}?limit=200")
        got[k] = (s, json.loads(b)["items"] if s == 200 else b)
    for name, js in (("channels.threads", {}), ("crm.payments", {}), ("shop_order.waiting", {})):
        got[name] = cmd(name, js)
    for t in got["channels_thread"][1]:
        got["thread " + t["id"]] = cmd("channels.thread", {"thread_id": t["id"]})
    for path in ("/licenses", "/licenses?page=2", "/licenses/b00", "/licenses/b25", "/licenses/b33", "/licenses/b44", "/licenses/b45", "/licenses/nope",
                 "/sectors", "/sectors/senfi", "/sectors/health", "/sectors/noname", "/sectors/nope",
                 "/old-a", "/old-gone", "/old-b/x/y", "/old-c", "/old-a?utm=1", "/nowhere", "/sitemap.xml"):
        s, h, b = req("GET", path, anon=True)
        got["GET " + path] = (s, h.get("location"), scrub(b))
    return got

def normaliser():
    seen_ = {}
    def one(kind, m): return seen_.setdefault((kind, m), f"<{kind}{sum(1 for k, _ in seen_ if k == kind) + 1}>")
    def norm(text):
        text = re.sub(r"[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[0-9a-f]{4}-[0-9a-f]{12}", lambda m: one("id", m[0]), text)
        text = re.sub(r"(?<![0-9a-zA-Z])[0-9a-f]{12,}(?![0-9a-zA-Z])", lambda m: one(f"hex{len(m[0])}", m[0]), text)
        text = re.sub(r"\d{4}-\d\d-\d\d[T ]\d\d:\d\d(:\d\d(\.\d+)?)?(Z|[+-]\d\d:\d\d)?", lambda m: "<time " + re.sub(r"\d", "d", m[0]) + ">", text)
        return text
    return norm

SKIP = {"event_log": {"hash", "prev_hash"}}
def rows(db):
    """table -> list of rows, each column as (name, type, normalised quoted value)."""
    c = sqlite3.connect(f"file:{db}?mode=ro", uri=True)
    norm, out_ = normaliser(), {}
    names = [r[0] for r in c.execute("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name")]
    for t in names:
        if not (t.startswith(("crm_", "channels_", "shop_", "redirects_", "licenses_")) or t in ("outbox", "event_log")): continue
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
            v = re.sub(r"(sub:crm\.referral\.\w+:)\d+", r"\1N", v)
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
assert k.execute("UPDATE channels_channels_thread SET data = json_set(data, '$.unread', 3) WHERE id = ?", (ids["t1"],)).rowcount == 1
k.commit(); k.close()
folder_a = top / "folder-a"
shutil.copytree(data, folder_a)

print("== A. the input given to the OLD program", flush=True)
NEW_SIDE = False
p = serve(folder_a, OLD, "a"); cookie = login()
said_a = scenario(ids); settle(folder_a); read_a = reads(); stop(p)
rows_a = rows(folder_a / "karb.db")

print("== B. the same input given to the NEW program (after karb-ctl upgrade)", flush=True)
at["url"] = BASE
assert ctl("upgrade", "site", NEW, "new") == 0
systemctl("stop", "karb@site.service"); systemctl("start", "karb@site.service"); assert wait_up(); cookie = login()
NEW_SIDE = True
said_b = scenario(ids); settle(data); read_b = reads()
systemctl("stop", "karb@site.service")
if PLANT == "rows":
    k = sqlite3.connect(data / "karb.db")
    assert k.execute("UPDATE crm_crm_opportunity SET data = json_set(data, '$.won_value_rial', '250000000') WHERE id = ?", (ids["o_won"],)).rowcount == 1
    assert k.execute("UPDATE crm_payment SET reference = CAST(reference AS BLOB) WHERE reference = 'REF-1'").rowcount == 1
    k.commit(); k.close(); info("PLANTED rows: an integer in JSON as text; one column as blob")
rows_b = rows(data / "karb.db")

print("== back: karb-ctl upgrade with the old program; it reads what the new one wrote", flush=True)
if PLANT == "readback":
    k = sqlite3.connect(data / "karb.db")
    assert k.execute("DELETE FROM crm_crm_activity WHERE rowid = (SELECT max(rowid) FROM crm_crm_activity)").rowcount == 1
    k.commit(); k.close(); info("PLANTED readback: one activity row deleted")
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
ra = {k: na(json.dumps(v, ensure_ascii=False)) for k, v in read_a.items() if not k.startswith("thread ")}
rb = {k: nb(json.dumps(v, ensure_ascii=False)) for k, v in read_b.items() if not k.startswith("thread ")}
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
