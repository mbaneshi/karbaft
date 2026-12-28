"""2026-12-28-v0.18.52-stamp.py TREE OUT OLD NEW [PLANT]: (a) the shape stamp. OLD (.51), NEW (.52); v0.18.35 from the
environment (KARB35). What the first start of .52 changes; hand-made stamps under writes by .51 and .52, the way back
twice; backup; v0.18.35 on a database .52 has started, with v0.18.35 on one only .51 has started beside it.
PLANT: trigger (one update trigger dropped) | restamp (a touched row's stamp put back)."""
from pathlib import Path
import sys, statistics
plant_ = sys.argv[5] if len(sys.argv) > 5 else None
sys.argv = sys.argv[:5]
for part in ("common", "doors"):
    body = Path(__file__).with_name(f"2026-12-28-v0.18.52-{part}.py")
    exec(compile(body.read_text(), str(body), "exec"))

def schema(): return {(t, n): s for t, n, s in q("SELECT type, name, sql FROM sqlite_master WHERE name NOT LIKE 'sqlite_%'")}
def record_tables():
    """table -> the record type its stamps go under, read from the triggers themselves."""
    return {t: re.search(r"kind = '([a-z0-9_]+)'", s).group(1) for t, s in q("SELECT tbl_name, sql FROM sqlite_master WHERE type = 'trigger' AND name LIKE '%\\_shape\\_%' ESCAPE '\\'")}
def records():
    """(kind, id) -> the data, of every record."""
    return {(kind, i): d for t, kind in record_tables().items() for i, d in q(f'SELECT id, data FROM "{t}"')}
def stamps(): return {(k, i): s for k, i, s in q("SELECT kind, id, shape FROM record_shape")}
def stamp_all():
    for t, kind in record_tables().items():
        write(f'INSERT OR REPLACE INTO record_shape (kind, id, shape) SELECT ?, id, 7 FROM "{t}"', (kind,))
    return records()
def judge(where, before):
    """Every row written since `before` reads 0; a row nobody wrote keeps what it had."""
    now, have = records(), stamps()
    touched = [k for k in before if now.get(k) != before[k]] + [k for k in now if k not in before]
    left = [k for k in touched if k in have]
    kept_ = sum(1 for k in before if now.get(k) == before[k] and k in have)
    same_ = sum(1 for k in before if now.get(k) == before[k])
    info(f"{where}: {len(touched)} rows written, new or gone; {kept_} of {same_} unchanged rows still have their stamp")
    check(f"{where}: every row written since reads 0", touched and not left, [k[0] for k in left][:5] or len(touched))
    check(f"{where}: rows nobody wrote keep their stamp", kept_ > same_ * 0.7, (kept_, same_))
    return touched

def oldest(kind, skip_=0):
    table = next(t for t, k in record_tables().items() if k == kind) if record_tables() else {"post": "site_post", "lead": "leads_lead"}[kind]
    return q(f'SELECT id FROM "{table}" ORDER BY created_at, id LIMIT 1 OFFSET {skip_}')[0][0]
def work(label):
    """Writes through many doors, on whatever program is running."""
    g["cookie"] = cookie
    n = nxt()
    for door in ("contact", "order", "shop request"):
        try:
            ok_, said, _ = send(load(door, None))
            check(f"{label}: {door} is taken", ok_, said)
        except AssertionError as e:
            check(f"{label}: {door} is taken", False, str(e)[:200])
    product = must("GET", "/v1/entities/shop_product?limit=1", who=cookie)["items"][0]
    s = req("PUT", f"/v1/entities/shop_product/{product['id']}", {"data": {**product["data"], "name": f"قاب {n}"}, "version": product["version"]}, who=cookie)[0]
    check(f"{label}: a record is edited", s == 200, s)
    post = cmd("post.create", {"data": {"slug": f"w-{n}", "title": "نوشته", "published": True, "published_at": "2026-01-01T00:00:00.000Z", "body": "ساختگی"}})
    old_post = must("GET", f"/v1/entities/post/{oldest('post')}", who=cookie)
    s = req("DELETE", f"/v1/entities/post/{old_post['id']}?version={old_post['version']}", who=cookie)[0]
    check(f"{label}: a record is made, and an older one deleted", s in (200, 204), s)
    lead = must("GET", f"/v1/entities/lead/{oldest('lead')}", who=cookie)
    s = req("PUT", f"/v1/entities/lead/{lead['id']}", {"data": {**lead["data"], "status": "contacted" if lead["data"].get("status") != "contacted" else "won"}, "version": lead["version"]}, who=cookie)[0]
    check(f"{label}: a request's status is changed", s == 200, s)
    other = must("GET", f"/v1/entities/lead/{oldest('lead', 1)}", who=cookie)   # not the one edited: its stamp is judged
    s = req("POST", "/v1/commands/lead.erase", {"id": other["id"]}, who=cookie)[0]
    check(f"{label}: a request is erased", s == 200, s)
def terminal(v):
    """Writes from the operator's terminal."""
    down()
    pid, = q("SELECT id FROM shop_shop_product LIMIT 1")[0]
    data_ = json.loads(q("SELECT data FROM shop_shop_product WHERE id = ?", (pid,))[0][0]); data_["name"] += " (operator)"
    rc, said = cli(v, "data", "put", "--table", "shop_shop_product", "--key", pid, "--set", "data=" + json.dumps(data_, ensure_ascii=False), "--backup-dir", str(top / f"bk-{nxt()}"))
    check(f"data put by .{v}", rc == 0, said[-200:])
    rc, said = cli(v, "pack", "apply", "--pack", str(top / "old-tag" / "packs" / "showcase"), "--demo")
    check(f"pack apply by .{v}", rc == 0, said[-200:])
    systemctl("start", "karb@site.service"); assert wait_up()

site()
start("51"); g["cookie"] = cookie; work("on .51 first")
down(); s0, d0 = schema(), dump(data / "karb.db")
switch("52"); down(); s1 = schema()
new = sorted(k for k in s1 if k not in s0)
tables = record_tables()
info(f"first start of .52: {len(tables)} record tables; new in the schema {collections.Counter(t for t, _ in new)}; changed rows {changed(d0, dump(data / 'karb.db'))}")
check("first start of .52 adds record_shape and three triggers for each record table, and changes nothing that was there",
      all(s1.get(k) == v for k, v in s0.items()) and sorted(n for t, n in new if t == "table") == ["record_shape"] and sum(1 for t, _ in new if t == "trigger") == 3 * len(tables), [k for k in s0 if s1.get(k) != s0[k]])
check("every record table has its triggers", {t for t, in q("SELECT name FROM sqlite_master WHERE type = 'table'") if any(c[1] == "search_key" for c in q(f'PRAGMA table_info("{t}")'))} <= set(tables), None)
systemctl("start", "karb@site.service"); wait_up(); g["cookie"] = cookie
work("on .52")
terminal("52")
check("after every write of .52 nothing has written a stamp", not stamps(), len(stamps()))

times = {}
for turn in (1, 2):
    switch("52", f"turn {turn}")
    if plant_ == "trigger":
        name = next(n for n, in q("SELECT name FROM sqlite_master WHERE type = 'trigger' AND name LIKE 'lead%shape_update%' OR type = 'trigger' AND name LIKE '%lead_shape_update%'"))
        write(f"DROP TRIGGER {name}"); info(f"PLANTED rows: trigger {name} dropped")
    before = stamp_all()
    switch("51", f"turn {turn} back"); g["cookie"] = cookie
    work(f"turn {turn}, on .51"); terminal("51")
    touched = judge(f"turn {turn}, after .51 wrote", before)
    if plant_ == "restamp":
        k = next(k for k in touched if k in records())
        write("INSERT OR REPLACE INTO record_shape (kind, id, shape) VALUES (?, ?, 7)", k); info("PLANTED rows: 1 stamp put back")
    switch("52", f"turn {turn} again"); g["cookie"] = cookie
    have = stamps()
    check(f"turn {turn}, .52 again: a row .51 wrote reads 0, not its old stamp", not [k for k in touched if k in have], [k[0] for k in touched if k in have][:5])
    check(f"turn {turn}, .52 again: the triggers are as before", sorted(k for k in schema() if "_shape_" in k[1]) == sorted(k for k in s1 if "_shape_" in k[1]))
    before = stamp_all(); work(f"turn {turn}, on .52 over stamps"); terminal("52"); judge(f"turn {turn}, after .52 wrote over stamps", before)
    chain(f"turn {turn}")

# a module switched on while .51 runs: its table gets triggers at the next start of .52
switch("51", "late module"); g["cookie"] = cookie
have_types = set(tables.values())
modules_on("work", "journeys", "licenses", "knowledge")
switch("52", "late module again"); g["cookie"] = cookie
missing = {t for t, in q("SELECT name FROM sqlite_master WHERE type = 'table'") if any(c[1] == "search_key" for c in q(f'PRAGMA table_info("{t}")'))} - set(record_tables())
check("modules switched on under .51: every record table has triggers once .52 starts", not missing, sorted(missing))

# backup of .52's database, restored, read by both
before = stamp_all(); down()
rc, said = cli("52", "backup", "--dir", str(top / "copies"))
check("backup by .52", rc == 0, said[-200:])
copy_ = sorted((top / "copies").glob("karb-*.db"))[-1]
for f in data.glob("karb.db*"): f.unlink()
shutil.copy(copy_, data / "karb.db")
for v in ("51", "52"):
    start(v); g["cookie"] = cookie
    check(f"the restored backup on .{v}: serves, the stamps came with it", http("GET", "/healthz")[0] == 200 and len(stamps()) == len(before), (len(stamps()), len(before)))

# how long a write takes, for the record
for v in ("51", "52"):
    switch(v, "time"); g["cookie"] = cookie
    got = []
    for i in range(150):
        p = must("GET", "/v1/entities/shop_product?limit=1", who=cookie)["items"][0]
        t0 = time.time(); must("PUT", f"/v1/entities/shop_product/{p['id']}", {"data": {**p["data"], "name": f"قاب {i}"}, "version": p["version"]}, cookie); got.append(time.time() - t0)
    times[v] = statistics.median(got) * 1000
info(f"one record edit, median of 150, a debug build: .51 {times['51']:.1f} ms, .52 {times['52']:.1f} ms")

# v0.18.35
def on35(label, through_52):
    down()
    for f in data.iterdir(): shutil.rmtree(f) if f.is_dir() else f.unlink()
    for p in (lib / "sites" / "site.previous",):
        if p.exists(): p.unlink()
    site("showcase", "35", "v0.18.35")
    switch("51", f"{label}"); g["cookie"] = cookie
    if through_52: switch("52", label); g["cookie"] = cookie; work(f"{label}, on .52"); stamp_all()
    before = stamp_all() if through_52 else None
    switch("35", f"{label} back"); g["cookie"] = cookie
    work(f"{label}, v0.18.35 writes"); terminal("35")
    for door in ("booking",):
        try: ok_, said, _ = send(load(door, None)); check(f"{label}, v0.18.35: {door} is taken", ok_, said)
        except AssertionError as e: check(f"{label}, v0.18.35: {door} is taken", False, str(e)[:200])
    if through_52:
        judge(f"{label}, after v0.18.35 wrote", before)
        switch("52", f"{label} up again"); g["cookie"] = cookie
        check(f"{label}: .52 starts again over it", http("GET", "/healthz")[0] == 200)
    chain(label, ("35", "51", "52"))
if os.environ.get("KARB35"):
    info("v0.18.35 program: " + run(PROG["35"], "--version").stdout.strip())
    on35("v0.18.35 on a database only .51 has started", False)
    on35("v0.18.35 on a database .52 has started", True)
else: skip("v0.18.35 (no program given)")
end()
