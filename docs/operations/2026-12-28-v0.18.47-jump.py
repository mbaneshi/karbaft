"""2026-12-28-v0.18.47-jump.py TREE OUT BINDIR PACK [PLANT]: from one and the same site written by the version running
now (BASE_N=41 or 42), one jump to v0.18.47 and back and, with MODE=all, the same one version at a time, both with deploy/karb-ctl as TREE carries it.
PACK: salon. BINDIR holds karb-kb41 .. karb-kb47, built with --no-default-features --features leads,appointments,shop,licenses,journeys,redirects,seo,aliases,content. PLANT (row|migration|file|page|setting|seen|gone|job|daypage,
or -): a change put in during the run, to see a comparison turn red."""
import sys, textwrap
from pathlib import Path
tree, out, bindir, pack, *rest = sys.argv[1:]
PLANT = rest[0] if rest and rest[0] != "-" else None
import os
BASE_N = int(os.environ.get("BASE_N", "41")); MODE = os.environ.get("MODE", "all")
REV = {41: "v0.18.41", 42: "595366a14"}[BASE_N]
bindir = Path(bindir)
B = {n: bindir / f"karb-kb{n}" for n in range(41, 48)}
SUF = "f.leads.appointments.shop.licenses.journeys.redirects.seo.aliases.content"
label = {n: f"v0.18.{n}-{SUF}" for n in B}
script = Path(tree) / "scripts/there-and-back"
source = script.read_text().replace('TAG, WORK, OLD, NEW = "v0.18.35"', f'TAG, WORK, OLD, NEW = "{REV}"')
g = {"__name__": "__main__", "__file__": str(script)}
sys.argv = [str(script), f"--one={pack}", f"--old={B[BASE_N]}", f"--new={B[47]}", f"--work={out}"]
head, rest_ = source.split("\n# =====================================================================================================\n")
exec(compile(head, str(script), "exec"), g)
def plant_sql(sql):
    c = sqlite3.connect(data / "karb.db"); c.execute(sql); c.commit(); c.close()
def send_form():
    def walk(node):
        if isinstance(node, dict):
            if node.get("type") == "form" and node.get("id"): yield node["id"]
            for v in node.values(): yield from walk(v)
        elif isinstance(node, list):
            for v in node: yield from walk(v)
    found = next(((i["data"]["slug"], f) for i in g["entities"]("page") if i["data"].get("published") for f in walk(i["data"]["doc"])), None)
    if not found: return "no form"
    slug, block = found
    html_ = g["http"]("GET", "/" if slug == "home" else "/" + slug, ip="203.0.113.5")[2]
    s, _, b = g["http"]("POST", f"/f/{slug}/{block}", form=g["owner"].fill_form(html_, slug, block, 5) or {}, ip="203.0.113.5")
    return f"/{slug}: {s}"
g["send_form"] = send_form
seed = textwrap.dedent(rest_[rest_.index("try:\n") + 5:rest_.index('    print("== 2. up: karb-ctl upgrade"')])
seed = seed.replace("karb-v0.18.35", "karb-" + label[BASE_N]).replace('key_input = {"label": "there-and-back", "api": ["faq_item.create"]}\n', 'key_input = None\n')
a, b = seed.index("key_input = None"), seed.index("ok_, d = owner.owner_post")
seed = seed[:a] + seed[b:]
seed = seed[:seed.index('check("old: two proposals')] + 'old_pages = crawl()\ncheck("old: the event chain verifies", audit(OLD)[0] == 0, audit(OLD))\n'
seed = seed.replace("for slug, name in ((\"one\", \"C1\"), (\"two\", \"C2\")):", "for slug, name in ():")
seed = seed.replace("why = seed_shop()", """for m in ('shop', 'redirects', 'seo', 'aliases', 'journeys', 'content', 'licenses', 'leads'):
    s_, _, b_ = http("POST", "/v1/commands/modules.set_enabled", js={"module": m, "enabled": True}, cookie=cookie)
    info(f"module {m}: {s_} {'' if s_ == 200 else b_[:120]}")
command("redirects_rule.create", {"data": {"from": "/old-41", "to": "/one"}})
info(f"a form on the running version: {send_form()}")
why = seed_shop()""")
exec(compile(seed, "seed", "exec"), g)
globals().update({k: v for k, v in g.items() if not k.startswith("__")})
import re, shutil, subprocess, time, json

def mask(s):
    s = re.sub(r"\d{4}-\d\d-\d\d[T ]\d\d:\d\d:\d\d(\.\d+)?(Z|\+\d\d:\d\d)?", "<at>", s)
    s = re.sub(r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}", "<uuid>", s)
    s = re.sub(r"\b[0-9a-f]{32,}\b", "<hex>", s)
    s = re.sub(r"\b01[0-9A-HJKMNP-TV-Z]{24}\b", "<ulid>", s)
    return s
def masked(d): return {t: sorted(mask(r) for r in rows) for t, rows in d.items()}
def bdir(): return sorted(p.name for p in backups.iterdir())
def shape(names): return [re.sub(r"\d{8}T\d{6}Z", "<stamp>", n) for n in names]
def prevfile():
    f = lib / "sites" / "site.previous"
    return [Path(x).name for x in f.read_text().splitlines()] if f.exists() else None
def running(): return Path(os.readlink(lib / "sites" / "site")).name
def stop(): systemctl("stop", "karb@site.service")
def start():
    systemctl("start", "karb@site.service")
    assert wait_up(), "the site does not come up"
def state_now():
    """Everything on disk, with the site stopped."""
    return {"db": dump(data / "karb.db"), "files": files(data), "versions": sorted(p.name for p in (lib / "versions").iterdir()),
            "sites": sorted(p.name for p in (lib / "sites").iterdir()), "etc": files(etc), "backups": bdir(), "running": running(), "previous": prevfile(),
            "data_names": sorted(re.sub(r"\d{8}T\d{6}Z(-\d+)?", "<stamp>", p.name) for p in data.iterdir())}
def settle(seconds):
    time.sleep(seconds)   # start-up work and the timed loops (30 s alarm, visit flush)
    stop()
def up(n, wait):
    check(f"karb-ctl upgrade to .{n}", ctl("upgrade", "site", B[n], label[n]) == 0)
    settle(wait)
    return state_now()

stop()
snap = Path(str(top) + ".seeded")
shutil.copytree(top, snap, symlinks=True, ignore=shutil.ignore_patterns("serve.pid"))
atexit.register(lambda: shutil.rmtree(snap, True))
def rewind(where):
    stop()
    for p in list(top.iterdir()):
        if p.is_dir() and not p.is_symlink(): shutil.rmtree(p)
        else: p.unlink()
    shutil.copytree(where, top, symlinks=True, dirs_exist_ok=True)
S0 = state_now()

def writes(who):
    """The same things done through the doors, on whatever version runs."""
    global cookie
    start(); cookie = login(g["PW"]); g["cookie"] = cookie
    assert cookie, "no login"
    n = {"47": 47, "41again": 51}[who]
    page(f"p{n}", f"صفحهٔ {who}")
    ok("POST", "/v1/entities/post", {"data": {"title": f"نوشتهٔ {who}", "slug": f"post-{n}", "published": True, "published_at": "2026-01-01T00:00:00.000Z", "body": "ساختگی"}})
    command("faq_item.create", {"data": {"question": f"پرسش {who}", "answer": "ساختگی", "position": n, "published": True}})
    command("redirects_rule.create", {"data": {"from": f"/old-{n}", "to": "/one"}}) if q("SELECT 1 FROM site_modules WHERE module='redirects' AND enabled=1") else None
    ok("POST", f"/v1/storage/small?filename=f{n}.txt&kind=file", raw=f"invented file {who}".encode())
    done = ["page", "post", "question", "file"]
    if has_booking:
        why = book(); check(f"{who}: a time is booked", why is None, why); done.append("booking")
    if has_shop:
        why = place_order(n); check(f"{who}: an order with consent is placed", why is None, why); done.append("order")
    info(f"{who}: a form: {send_form()}")
    s, _, b = http("GET", f"/p{n}"); check(f"{who}: the new page is served", s == 200, s)
    info(f"{who}: written: {done}")
    time.sleep(12)
    stop()
    check(f"{who}: the event chain verifies", audit(B[int(who[:2])] if who == "47" else B[BASE_N])[0] == 0, "")
def counts_of(st): return {t: len(v) for t, v in st["db"].items()}
def views(who):
    """The pages as a visitor sees them (no login)."""
    start(); p = crawl([f"/p47"] if who else []); stop(); return p

WORK_EXTRA = ("page", "post", "question")
def way(name, steps):
    print(f"== way {name}: up", flush=True)
    trail = []
    before = S0
    for i, n in enumerate(steps):
        after = up(n, 75 if n == 47 else 35)
        ch = changed(before["db"], after["db"])
        info(f"{name} .{n}: tables changed (rows gone, rows new): {ch}; running {after['running'].split('-f.')[0]}; kept for rollback: {[x.split('-f.')[0] for x in (after['previous'] or [])]}")
        trail.append((n, before, after))
        before = after
    return trail

# ---- writes on .47, then back, both ways
def day_of_jobs(name, before, pages_before):
    print(f"== way {name}: one more restart on the base program, with every job made due", flush=True)
    k = sqlite3.connect(data / "karb.db")
    past = "2020-01-01T00:00:00.000Z"
    jobs = k.execute("UPDATE job_state SET next_due_at = ?", (past,)).rowcount
    once = k.execute("UPDATE job_once SET run_at = ? WHERE status = 'pending'", (past,)).rowcount
    names = [r[0] for r in k.execute("SELECT name FROM job_state ORDER BY name")]
    k.commit(); k.close()
    info(f"{name}: made due by setting job_state.next_due_at ({jobs} jobs) and job_once.run_at of pending rows ({once}) to {past}: {names}")
    since = (top / "serve.log").stat().st_size
    global before_stamp
    before_stamp = time.strftime("%Y-%m-%dT%H:%M:%S", time.gmtime())
    start(); time.sleep(100); stop()
    after = state_now()
    if PLANT == "job" and name == "jump": plant_sql("UPDATE job_state SET last_started_at = '2020-01-01T00:00:00.000Z' WHERE name = 'subscription.scan'")
    k = sqlite3.connect(data / "karb.db")
    ran = k.execute("SELECT name, last_started_at, last_outcome, failures, paused FROM job_state ORDER BY name").fetchall()
    left = k.execute("SELECT module, command, status FROM job_once WHERE status != 'done'").fetchall()
    k.close()
    info(f"{name}: jobs after: {[(r[0], (r[2] or '')[:30], r[3]) for r in ran]}; one-off jobs not done: {left}")
    check(f"{name}: every timed job ran after being made due (or is paused), none failing", all((r[1] and r[1] > before_stamp) or r[4] for r in ran) and not any(r[3] for r in ran), ran)
    with open(top / "serve.log", "rb") as f:
        f.seek(since); log = f.read().decode("utf-8", "replace")
    bad = [x for x in log.splitlines() if " ERROR" in x or " WARN" in x or "panic" in x]
    check(f"{name}: no error or warning in the log of that run", not bad, bad[:3])
    info(f"{name}: tables the restart and the jobs changed (rows gone, rows new): {changed(before['db'], after['db'])}")
    check(f"{name}: the event chain still verifies", audit(B[BASE_N])[0] == 0, audit(B[BASE_N]))
    if PLANT == "daypage" and name == "jump": plant_sql("UPDATE site_page SET data = replace(data, 'صفحهٔ one', 'صفحهٔ دیگر')")
    d = owner.compare(pages_before, views(True))
    check(f"{name}: the pages are the same after that day", not (d["status"] or d["text"] or d["lines"]), d["status"] + d["text"] or d["lines"][:5])
    return changed(before['db'], after['db'])

def after_up(name, snapshot_dir, trail):
    global cookie
    global before_stamp
    print(f"== way {name}: writes on .47", flush=True)
    writes("47")
    w47 = state_now()
    pages47 = views(True)
    at47 = Path(str(top) + f".{name}w")
    shutil.copytree(top, at47, symlinks=True, ignore=shutil.ignore_patterns("serve.pid")); atexit.register(lambda: shutil.rmtree(at47, True))

    print(f"== way {name}: back with `karb-ctl rollback`", flush=True)
    start()
    check(f"{name}: karb-ctl rollback succeeds", ctl("rollback", "site") == 0)
    stop(); rb = state_now()
    frm = trail[-1][1]
    info(f"{name}: rollback gives program {rb['running'].split('-f.')[0]}; database vs the one before the last upgrade: {changed(frm['db'], rb['db'])}")
    info(f"{name}: rows in the database before `rollback` and not in the one it puts in place (and the reverse): {changed(w47['db'], rb['db'])}")
    info(f"{name}: data/ after rollback: {rb['data_names']}; previous: {rb['previous']}")
    start()
    r = ctl("rollback", "site")
    check(f"{name}: a second rollback is refused", r != 0, r)
    stop()

    rewind(at47)
    print(f"== way {name}: back with `karb-ctl upgrade` to the base program (keeps the writes)", flush=True)
    start()
    check(f"{name}: upgrade to the base program succeeds", ctl("upgrade", "site", B[BASE_N], label[BASE_N]) == 0)
    settle(35)
    back = state_now()
    info(f"{name}: after that upgrade, the rollback record names: {[x.split('-f.')[0] for x in back['previous']]}")
    check(f"{name}: after going back by upgrade, `rollback` would go to .47 again", back["previous"][0].startswith("karb-v0.18.47"), back["previous"])
    info(f"{name}: after going back, tables changed against .47 with the writes: {changed(w47['db'], back['db'])}")
    if PLANT == "seen": plant_sql("UPDATE site_page SET data = replace(data, 'صفحهٔ one', 'صفحهٔ دیگر')")
    pages41 = views(True)
    d = owner.compare(pages47, pages41)
    check(f"{name}: back on the base the pages have the same status, words and files", not (d["status"] or d["text"] or d["lines"]), d["status"] + d["text"] or d["lines"][:5])
    writes("41again")
    if PLANT == "gone": plant_sql("DELETE FROM faq_faq_item WHERE rowid = (SELECT max(rowid) - 1 FROM faq_faq_item)")
    again = state_now()
    kept = ("faq_faq_item", "site_page", "site_post", "shop_shop_order", "leads_lead", "appointments_booking", "storage_object", "redirects_redirects_rule", "document_version")
    check(f"{name}: what .47 wrote is still there after writing on the base", all(t in again["db"] and not (w47["db"][t] - again["db"][t]) for t in kept),
          {t: len(w47["db"].get(t, set()) - again["db"].get(t, set())) if t in again["db"] else "no such table" for t in kept})
    pages_again = views(True)
    g[f"day_{name}"] = day_of_jobs(name, again, pages_again)
    return w47, rb, back, again

# ---- way A: one jump
A = way("jump", [47])
A47 = A[-1][2]
snapA = Path(str(top) + ".jump47")
shutil.copytree(top, snapA, symlinks=True, ignore=shutil.ignore_patterns("serve.pid")); atexit.register(lambda: shutil.rmtree(snapA, True))
# ---- way B: one version at a time
if MODE == "jump":
    after_up("jump", None, A)
    rewind(snap)
    control = day_of_jobs("never-upgraded", S0, views(True))
    info(f"tables the day touched only after the way back, not on a never-upgraded site: {sorted(set(g['day_jump']) - set(control))}")
    print(f"TOTAL {counts}", flush=True); sys.exit(1 if counts["FAIL"] else 0)
rewind(snap)
assert changed(S0["db"], state_now()["db"]) == {}, "the rewind is not exact"
Bt = way("steps", list(range(BASE_N + 1, 48)))
B47 = Bt[-1][2]
if PLANT:
    c = sqlite3.connect(data / "karb.db")
    if PLANT == "row": c.execute("DELETE FROM faq_faq_item WHERE rowid = (SELECT max(rowid) FROM faq_faq_item)")
    if PLANT == "setting": c.execute("UPDATE site_modules SET enabled = 1 - enabled WHERE module = 'faq'")
    if PLANT == "migration": c.execute("INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time) VALUES (99999, 'planted', 1, x'00', 0)")
    if PLANT == "page": c.execute("UPDATE site_page SET data = replace(data, 'صفحهٔ one', 'صفحهٔ دیگر')")
    c.commit(); c.close()
    if PLANT == "file": (data / "storage" / "planted.txt").write_text("x")
    B47 = state_now()
    info(f"PLANTED: {PLANT}")

print("== control: the base program only restarted, no upgrade", flush=True)
keepB = Path(str(top) + ".B47")
shutil.copytree(top, keepB, symlinks=True, ignore=shutil.ignore_patterns("serve.pid")); atexit.register(lambda: shutil.rmtree(keepB, True))
rewind(snap); start(); settle(75); R = state_now()
info(f"restart of .41: tables changed (rows gone, rows new): {changed(S0['db'], R['db'])}")
rewind(keepB)
print("== compare the two arrivals at .47", flush=True)
ma, mb = masked(A47["db"]), masked(B47["db"])
differ = {t: (sorted(set(ma.get(t, [])) - set(mb.get(t, [])))[:2], sorted(set(mb.get(t, [])) - set(ma.get(t, [])))[:2], len(ma.get(t, [])), len(mb.get(t, [])))
          for t in sorted(set(ma) | set(mb)) if ma.get(t) != mb.get(t)}
info(f"tables compared: {len(ma)}; rows: jump {sum(map(len, ma.values()))}, steps {sum(map(len, mb.values()))}")
for t, v in differ.items(): info(f"differs in {t}: only jump {v[0]} only steps {v[1]} counts {v[2]}/{v[3]}"[:900])
check("two ways: the same tables and rows (times and random ids masked)", not differ, list(differ))
check("two ways: the same schema, byte for byte", A47["db"]["(schema)"] == B47["db"]["(schema)"])
check("two ways: the same migrations table", A47["db"].get("_sqlx_migrations") == B47["db"].get("_sqlx_migrations"))
check("no migration was applied on either way", S0["db"]["_sqlx_migrations"] == A47["db"]["_sqlx_migrations"] == B47["db"]["_sqlx_migrations"])
check("two ways: the same files in the data folder", A47["files"] == B47["files"] == S0["files"], (A47["files"], B47["files"]))
check("two ways: the same names in the data folder", A47["data_names"] == B47["data_names"], (A47["data_names"], B47["data_names"]))
check("two ways: the same config files", A47["etc"] == B47["etc"])
for name, st in (("jump", A47), ("steps", B47)):
    info(f"{name}: backups ({len(st['backups'])}): {shape(st['backups'])}")
    info(f"{name}: versions installed: {[v.split('-f.')[0] for v in st['versions']]}; sites/: {st['sites']}; data/: {st['data_names']}")
pa = None
if PLANT and PLANT not in ("seen", "gone", "job", "daypage"):
    print(f"TOTAL {counts}", flush=True); sys.exit(1 if counts["FAIL"] else 0)

# steps first (the current folder), then the jump from its snapshot
rB = after_up("steps", None, Bt)
if PLANT:
    print(f"TOTAL {counts}", flush=True); sys.exit(1 if counts["FAIL"] else 0)
keep = Path(str(top) + ".stepsend")
shutil.copytree(top, keep, symlinks=True, ignore=shutil.ignore_patterns("serve.pid")); atexit.register(lambda: shutil.rmtree(keep, True))
rewind(snapA)
rA = after_up("jump", None, A)

print("== back, both ways side by side", flush=True)
for i, what in enumerate(("writes on .47", "after rollback", "after upgrade to the base", "after writing again on the base")):
    info(f"{what}: rows per table that differ in number (jump, steps): " + str({t: (counts_of(rA[i]).get(t, 0), counts_of(rB[i]).get(t, 0))
         for t in sorted(set(counts_of(rA[i])) | set(counts_of(rB[i]))) if counts_of(rA[i]).get(t) != counts_of(rB[i]).get(t)}))
    info(f"{what}: program jump {rA[i]['running'].split('-f.')[0]}, steps {rB[i]['running'].split('-f.')[0]}; backup files jump {len(rA[i]['backups'])}, steps {len(rB[i]['backups'])}")

print("== restoring the oldest pre-upgrade set", flush=True)
for name, snapshot_, trail in (("jump", snapA, A), ("steps", keep, None)):
    rewind(snapshot_)
    if name == "steps":
        rewind(keep)
    old_sets = [n for n in bdir() if n.endswith(".db")]
    first = backups / old_sets[0]
    tar = Path(str(first)[:-3] + ".files.tar")
    info(f"{name}: database copies {len(old_sets)}, files archives {sum(n.endswith('.files.tar') for n in bdir())}; the first pre-upgrade set has its files archive: {tar.exists()}")
    extra = 0
    while tar.exists() and extra < 12:
        time.sleep(1.1); systemctl("start", "karb-backup@site.service"); extra += 1
    info(f"{name}: the first set's files archive was no longer kept after {extra} further backups (FILES_KEEP unset = 7); its database copy still there: {first.exists()}")

rewind(keep)
pre42 = backups / sorted(n for n in bdir() if n.endswith(".db"))[0]
start()
ctl("upgrade", "site", B[BASE_N], label[BASE_N])
start()
check("steps: restoring the first pre-upgrade copy by name succeeds", ctl("restore", "site", pre42) == 0)
stop(); got = state_now()
info(f"steps: restored {pre42.name}; against the seeded site: {changed(S0['db'], got['db'])}; program {got['running'].split('-f.')[0]}")
print(f"TOTAL {counts}", flush=True)
sys.exit(1 if counts["FAIL"] else 0)
