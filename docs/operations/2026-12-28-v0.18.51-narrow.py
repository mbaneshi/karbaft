"""2026-12-28-v0.18.51-narrow.py TREE OUT OLD NEW PART[:PLANT]: v0.18.50 and v0.18.51 on made-up sites, both ways.
PART: brief (the morning brief's counts over rows written by each program) | licences (the licence, assessment and
road map pages with none, samples only, and loaded licences) | pages (one round of every public page, and the audit
chain). OLD, NEW: programs built with mcp. PLANTS: brief:lead | brief:task | licences:title | pages:hide |
pages:audit."""
from pathlib import Path
import datetime, sys
argv = sys.argv[1:]
PART, _, PLANTED = argv[4].partition(":")
sys.argv = sys.argv[:1] + argv[:4]
body = Path(__file__).with_name("2026-12-28-v0.18.51-common.py")
exec(compile(body.read_text(), str(body), "exec"))

def reads():
    got = {}
    for path in ("/v1/brief", "/v1/onboarding", "/v1/modules"):
        s, _, b = req("GET", path, who=cookie)
        if path == "/v1/modules" and s == 200:
            b = sorted((m["id"], m.get("enabled"), json.dumps(m.get("setup"), sort_keys=True)) for m in b) if isinstance(b, list) else b
        got[path] = (s, b)
    return got

# --- (1) the brief ---------------------------------------------------------------------------------
def tehran_today(): return (datetime.datetime.now(datetime.timezone.utc) + datetime.timedelta(hours=3, minutes=30)).date()
def days_ago(n): return (datetime.datetime.now(datetime.timezone.utc) - datetime.timedelta(days=n)).strftime("%Y-%m-%dT%H:%M:%S.000Z")
made = [0]
def by_the_program(v):
    """Rows written through the running program's own doors."""
    made[0] += 1; n = made[0]
    for i in range(3):
        page_ = http("GET", "/contact", ip=f"203.0.113.{n * 10 + i}")[2]
        where_, fields = next((m.group(1), owner.fill_form(page_, m.group(2), m.group(3), n * 10 + i)) for m in re.finditer(r'action="(/f/([^/"]+)/([^/"]+))"', page_))
        s, _, b = http("POST", where_, form=fields, ip=f"203.0.113.{n * 10 + i}")
        assert s == 303, (s, b[:300])
    ids = [cmd("lead.create", {"data": {"name": f"نمونه {n} {i}", "phone": f"0912{n:03d}{i:04d}", "page": "contact"}})["id"] for i in range(4)]
    for id_, status in zip(ids, ("contacted", "won", "lost")):
        got = must("GET", f"/v1/entities/lead/{id_}", who=cookie)
        must("PUT", f"/v1/entities/lead/{id_}", {"data": {**got["data"], "status": status}, "version": got["version"]}, cookie)
    today = tehran_today()
    for i, (off, state) in enumerate(((0, "open"), (0, "open"), (-1, "open"), (-30, "open"), (1, "open"), (0, "done"), (-2, "dropped"))):
        cmd("work_task.create", {"data": {"title": f"کار {n} {i}", "due": (today + datetime.timedelta(days=off)).isoformat(), "state": state}})
def by_hand(tag, shapes):
    """Rows of shapes no door writes: a copy of a stored row with the status changed, dated days ago."""
    k = sqlite3.connect(data / "karb.db")
    cur = k.execute("SELECT * FROM leads_lead LIMIT 1"); cols = [c[0] for c in cur.description]; base = dict(zip(cols, cur.fetchone()))
    for i, (status, age) in enumerate(shapes):
        d = json.loads(base["data"]); d.pop("status", None)
        if status != "absent": d["status"] = status
        row = {**base, "id": f"{tag}-{i:05d}", "data": json.dumps(d, ensure_ascii=False), "created_at": days_ago(age), "updated_at": days_ago(age)}
        k.execute(f"INSERT INTO leads_lead ({','.join(cols)}) VALUES ({','.join('?' * len(cols))})", [row[c] for c in cols])
    k.commit(); k.close()
SHAPES = [("absent", 3), (None, 2), ("new", 2), ("unknown", 40), ("", 41), (5, 42), ("NEW", 43), ("contacted", 44)]
FA = str.maketrans("0123456789", "۰۱۲۳۴۵۶۷۸۹")
def stored():
    """The same counts, worked out here from the stored rows."""
    leads = [(json.loads(d).get("status"), c) for d, c in q("SELECT data, created_at FROM leads_lead")]
    waiting = [c for s, c in leads if s is None or s == "new"]
    tasks = [json.loads(d) for d, in q("SELECT data FROM work_work_task")]
    today = tehran_today().isoformat()
    due = [t for t in tasks if t.get("state") == "open" and t["due"] == today]
    late = [t for t in tasks if t.get("state") == "open" and t["due"] < today]
    oldest = None
    if waiting:
        oldest = (datetime.datetime.now(datetime.timezone.utc) - datetime.datetime.fromisoformat(min(waiting).replace("Z", "+00:00"))).days
    return len(waiting), oldest, len(due), len(late)
def as_stored(where, got):
    n, oldest, due, late = stored()
    lines = {l["path"]: l["text"] for l in got["/v1/brief"][1]["lines"]}
    lead = next((t for p, t in lines.items() if p.startswith("/e/lead")), None)
    task = next((t for p, t in lines.items() if "work_task" in p), None)
    ok_lead = lead is None if not n else lead is not None and lead.startswith(f"{n} ".translate(FA)) and (oldest is None or oldest < 1 or f" {oldest} روز".translate(FA) in lead)
    ok_task = task is None if not (due or late) else task is not None and (not due or task.startswith(f"{due} ".translate(FA))) and (not late or f"{late} ".translate(FA) in task)
    check(f"{where}: the brief says what the rows hold ({n} unanswered, oldest {oldest} days; {due} tasks today, {late} late)", ok_lead and ok_task, (lead, task))
def both(where, first, second):
    """The brief read by `first`, then by `second` over the same rows."""
    one = reads(); as_stored(f"{where}, read by .{first}", one)
    keep_brief = one
    down(); boot(second); globals()["cookie"] = login()
    two = reads(); as_stored(f"{where}, read by .{second}", two)
    check(f"{where}: brief, checklist and what modules lack are the same from .{first} and .{second}", keep_brief == two, [p for p in keep_brief if keep_brief[p] != two[p]])
    down(); boot(first); globals()["cookie"] = login()

def brief():
    seed("salon"); boot("50"); globals()["cookie"] = login()
    modules_on("leads", "work", "shop", "licenses", "journeys")
    at_ = must("GET", "/v1/settings/brief", who=cookie)
    later = (datetime.datetime.now(datetime.timezone.utc) + datetime.timedelta(hours=15, minutes=30)).hour   # no message goes out during the run
    must("PUT", "/v1/settings/brief", {"value": {**at_["value"], "enabled": True, "hour": later, "quiet_line": False}, "version": at_["version"]}, cookie)
    by_the_program("50"); by_hand("a50", SHAPES)
    before = reads(); as_stored("rows of .50, read by .50", before)
    info("brief lines: " + str([l["text"] for l in before["/v1/brief"][1]["lines"]]))
    check("the brief is on and has lines to compare", before["/v1/brief"][1]["enabled"] and len(before["/v1/brief"][1]["lines"]) >= 2, before["/v1/brief"][1])
    upgrade(); after_ctl("51")
    if PLANTED == "lead": write("DELETE FROM leads_lead WHERE id = 'a50-00000'"); info("PLANTED rows: a lead without a status deleted")
    if PLANTED == "task": write("DELETE FROM work_work_task WHERE rowid = (SELECT min(rowid) FROM work_work_task WHERE json_extract(data,'$.state')='open')"); info("PLANTED rows: an open task deleted")
    now = reads(); as_stored("rows of .50, read by .51", now)
    check("after the update: the reads are as before it", now == before, [p for p in now if now[p] != before[p]])
    by_the_program("51"); by_hand("b51", [("absent", 60), ("new", 5), ("lost", 80)])
    both("rows of .50 and .51, the oldest one without a status", "51", "50")
    wrote = reads()
    way_back(); after_ctl("50")
    back = reads(); as_stored("rows of both, read by .50 after the way back", back)
    check("after the way back: the reads are as .51 gave them", back == wrote, [p for p in back if back[p] != wrote[p]])
    by_the_program("50"); both("more rows of .50 after the way back", "50", "51")
    by_hand("many", [("absent", 4)] * 1500 + [("new", 4)] * 700)
    both("2200 more waiting, most without a status", "50", "51")
    by_hand("late", [("new", 200)])
    both("the oldest one marked new", "50", "51")
    write("UPDATE leads_lead SET data = json_remove(data, '$.status') WHERE COALESCE(json_extract(data,'$.status'),'new') = 'new'")
    both("every waiting one without a status", "50", "51")
    write("UPDATE leads_lead SET data = json_set(data, '$.status', 'won')")
    write("UPDATE work_work_task SET data = json_set(data, '$.state', 'done')")
    both("nothing waiting", "50", "51")
    chain("end")

# --- (2) licences, assessment, road map -----------------------------------------------------------
PAGES = ["/licenses", "/licenses/nemooneh-01", "/licenses/nemooneh-02", "/licenses/sakhtegi-01", "/licenses/sakhtegi-02",
         "/licenses?q=%D9%85%D8%AC%D9%88%D8%B2", "/licenses/compare?l=sakhtegi-01&l=sakhtegi-02", "/licenses/compare?l=nemooneh-01&l=nemooneh-02",
         "/assessment", "/assessment?l=nemooneh-01", "/assessment?l=sakhtegi-01", "/assessment?l=sakhtegi-01&l=sakhtegi-02",
         "/roadmap?l=nemooneh-01&who=person", "/roadmap?l=sakhtegi-01&who=person", "/roadmap?l=sakhtegi-02&who=company"]
def licence_reads(sectors_too=True):
    got = {}
    seeds = list(PAGES) + [f"/licenses?sector={urllib.parse.quote(s)}" for s, in q("SELECT DISTINCT sector FROM licenses_license") if s]
    for p in seeds:
        s, h, b = http("GET", p, ip="198.51.100.9")
        got[p] = (s, owner.normal(b))
    r = reads()
    got["panel: checklist"], got["panel: modules"] = r["/v1/onboarding"], r["/v1/modules"]
    return got
def load():
    lic = [{"id": f"sakhtegi-0{i}", "title": f"مجوز ساختگی {i}", "sector": "made", "source_url": "/about", "retrieved_at": "2026-12-20T00:00:00Z",
            "receiver_types": "اشخاص حقیقی, اشخاص حقوقی", "items": [{"kind": k, "seq": 1, "label": f"مورد ساختگی {k} {i}"} for k in ("inquiry", "document", "condition", "cost")]} for i in (1, 2)]
    (top / "lic.jsonl").write_text(json.dumps({"licenses": lic, "sectors": [{"slug": "made", "name": "بخش ساختگی"}], "derive": True}, ensure_ascii=False) + "\n")
    rc, said = cli(link.resolve().name[-2:], "data", "import", "--command", "licenses.import", "--input", str(top / "lic.jsonl"))
    assert rc == 0, said[-400:]
def same(where, a, b):
    check(f"{where}: {len(a)} reads, the same status and content", a == b, [p for p in sorted(set(a) | set(b)) if a.get(p) != b.get(p)])
def licences():
    for state, pack in (("no licences", "salon"), ("samples only", "showcase"), ("licences loaded", "showcase"), ("loaded, no samples", "salon")):
        down()
        shutil.rmtree(data, True); data.mkdir(); shutil.rmtree(top / "old-tag", True)
        for p in (lib / "sites" / "site.previous",):
            if p.exists(): p.unlink()
        seed(pack)
        # both modules sold and held, so that the panel says what each still lacks
        (top / "prices.toml").write_text("".join(f'[[units]]\ncapability = "feature:module:{m}"\nunit = "30d"\nrial_per_unit = 700\n\n' for m in ("licenses", "journeys")))
        for a in (("wallet", "prices", "set", "--file", str(top / "prices.toml"), "--off-modules", "sell"), ("entitlement", "grant", "--feature", "module:licenses", "--note", "made up"),
                  ("entitlement", "grant", "--feature", "module:journeys", "--note", "made up")):
            rc, said = cli("50", *a); assert rc == 0, said[-300:]
        boot("50"); globals()["cookie"] = login()
        modules_on("licenses", "journeys")
        if state.startswith("loaded") or state == "licences loaded": down(); load(); boot("50"); globals()["cookie"] = login()
        before = licence_reads()
        info(f"{state}: statuses {sorted(collections.Counter(v[0] for k, v in before.items() if k.startswith('/')).items())}; panel says: {[m[0] + ' ' + m[2] for m in before['panel: modules'][1] if m[0] in ('licenses', 'journeys')]}")
        upgrade(state); after_ctl("51")
        if PLANTED == "title" and state == "licences loaded": write("UPDATE licenses_license SET title = 'PLANTED' WHERE id = 'sakhtegi-01'"); info("PLANTED rows: one title")
        same(f"{state}, after the update", before, licence_reads())
        if state == "no licences":
            down(); load(); boot("51"); globals()["cookie"] = login()
            loaded = licence_reads()
            info(f"loaded by .51: statuses {sorted(collections.Counter(v[0] for k, v in loaded.items() if k.startswith('/')).items())}; panel says: {[m[0] + ' ' + m[2] for m in loaded['panel: modules'][1] if m[0] in ('licenses', 'journeys')]}")
        else: loaded = licence_reads()
        way_back(); after_ctl("50")
        same(f"{state}, after the way back", loaded, licence_reads())
        chain(state)

# --- (3) every page --------------------------------------------------------------------------------
def crawl():
    seeds = ["/sitemap.xml", "/rss.xml", "/robots.txt", "/products", "/licenses", "/nobat", "/blog", "/contact", "/about", "/privacy", "/assessment?l=nemooneh-01", "/roadmap?l=nemooneh-01&who=person"]
    return owner.crawl(http, seeds, BASE)
def round_(where, old_=None):
    got = crawl()
    linked = {r.replace(BASE, "").split("#")[0].split("?")[0] for v in got[0].values() for r in re.findall(r'(?:href|src)="([^"]+)"', v[1]) + re.findall(r"<loc>([^<]+)</loc>", v[1])}
    fine = (200, 301, 302, 303, 307, 308)
    bad = [(p, v[0]) for p, v in list(got[0].items()) + list(got[1].items()) if v[0] not in fine and p.split("?")[0] in linked]
    info(f"{where}: addresses the script asks for that nothing links to and that do not answer 200: {sorted((p, v[0]) for p, v in got[0].items() if v[0] not in fine and p.split('?')[0] not in linked)}")
    info(f"{where}: {len(got[0])} pages, {len(got[1])} files; statuses {sorted(collections.Counter(v[0] for v in got[0].values()).items())}")
    check(f"{where}: every page and file a page links to, or the sitemap lists, answers 200 (or sends on)", not bad, bad)
    if old_:
        d = owner.compare(old_, got)
        for line in d["lines"][:12]: info("  differs: " + line.replace(str(top), "<folder>")[:300])
        check(f"{where}: the same pages and files as before: status, words, markup", not (d["status"] or d["text"] or d["lines"]), d["status"] + d["text"] or len(d["lines"]))
    types = [e["type"] for m in must("GET", "/v1/modules", who=cookie) if m.get("enabled") for e in m.get("entities", [])]
    off = [(t, s) for t in types for s in [req("GET", f"/v1/entities/{t}?limit=50", who=cookie)[0]] if s != 200]
    off += [(p, s) for p in ("/admin/", "/v1/brief", "/v1/onboarding", "/v1/modules", "/v1/inbox", "/v1/auth/me") for s in [req("GET", p, who=cookie)[0]] if s != 200]
    check(f"{where}: the dashboard's reads answer 200 ({len(types)} record types and 6 others)", not off, off)
    return got
def pages():
    seed("showcase"); boot("50"); globals()["cookie"] = login()
    before = round_("on .50")
    chain("on .50")
    upgrade(); after_ctl("51")
    if PLANTED == "hide":
        got = next(i for i in must("GET", "/v1/entities/page?limit=50", who=cookie)["items"] if i["data"]["slug"] == "about")
        must("PUT", f"/v1/entities/page/{got['id']}", {"data": {**got["data"], "published": False}, "version": got["version"]}, cookie); info("PLANTED rows: one page unpublished")
    round_("after the update", before)
    cmd("faq_item.create", {"data": {"question": "پرسش ساختگی", "answer": "پاسخ", "position": 9, "published": False}}) if "faq" in [m["id"] for m in must("GET", "/v1/modules", who=cookie) if m.get("enabled")] else None
    cmd("lead.create", {"data": {"name": "نمونه", "phone": "09120000001", "page": "contact"}})
    if PLANTED == "audit":
        down()
        for trigger, in q("SELECT name FROM sqlite_master WHERE type = 'trigger' AND tbl_name = 'event_log'"): write(f"DROP TRIGGER {trigger}")   # the plant only
        info(f"PLANTED rows: {write('UPDATE event_log SET event = event || ? WHERE seq = 3', ('.x',))}")
        systemctl("start", "karb@site.service"); assert wait_up(); globals()["cookie"] = login()
    chain("after the update")
    way_back(); after_ctl("50")
    round_("back on .50", before)
    chain("back on .50")

import collections
{"brief": brief, "licences": licences, "pages": pages}[PART]()
end()
