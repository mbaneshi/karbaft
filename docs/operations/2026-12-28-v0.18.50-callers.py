"""2026-12-28-v0.18.50-callers.py TREE OUT OLD NEW [role|actor]: from one made-up site, (1) the same actions by a person,
an agent, a visitor, a job and the operator's terminal under each program, then the actor and author columns of the
two databases side by side with their types; (2) every command tried by every kind of caller under each program.
PLANT: role (the small role gets every permission on the new side) | actor (one actor cell changed on the new side)."""
from pathlib import Path
import collections
body = Path(__file__).with_name("2026-12-28-v0.18.50-common.py")
exec(compile(body.read_text(), str(body), "exec"))
# the there-and-back script's own booking and shop steps (they read its own `cookie`)
a_, b_ = source.index("\n# --- a booking through the public page"), source.index("\n# --- what a person can see of the four approvals")
exec(compile(source[a_:b_], str(script), "exec"), g)
book, seed_shop, place_order = g["book"], g["seed_shop"], g["place_order"]
OUT = Path(out); OUT.mkdir(parents=True, exist_ok=True)
UUID = re.compile(r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}")
ACTORISH = re.compile(r"(^|_)(actor|actor_kind|author|owner_sub|owner|sub|user_id|user|by|who|asker|command|origin|provenance|kind|cause)($|_)|_by$")

seed()
boot("49"); cookie = login()
modules_on("faq", "mcp", "shop", "licenses")
lang = must("GET", "/v1/settings/languages", who=cookie)
must("PUT", "/v1/settings/languages", {"value": {**lang["value"], "enabled": ["en"]}, "version": lang["version"]}, cookie)
cmd("engine.workflow.set", {"name": "ask_q", "on": True})
def person(n, role):
    added = cmd("users.add", {"username": n, "phone": f"0912111{len(n):02d}{ord(n[0]) % 90 + 10}", "role": role})
    s, h, b = req("POST", "/v1/auth/setup", {"token": added["token"], "password": PW2})
    assert s in (200, 204), (s, b)
    return session(h)
person("helper", "helper")
keys = {"mcp": cmd("mcp.key.create", {"label": "asks"})["key"], "api": cmd("mcp.key.create", {"label": "files", "api": ["faq_item.create"]})["key"]}
NAMES_49 = {u: n for u, n in q("SELECT id, username FROM users")}
down(); keep("base")

def item(t): return {"question": t, "answer": "پاسخ نمونه", "position": 1, "published": True}
ran = collections.OrderedDict()
def note(name, result): ran[name] = result
def act(v):
    """The same actions under program v. Each records what came back (status or exit)."""
    global cookie
    ran.clear(); counter[0] = 0
    (top / "d.jsonl").write_text('{"licenses": [], "derive": true}\n')
    (top / "p.toml").write_text('min_charge_rial = 1\n')
    (top / "tr.json").write_text(json.dumps([{"target": "settings:site", "lang": "en", "published": False, "fields": {"name": "Invented", "tagline": "Invented"}}]))
    boot(v); cookie = login()
    helper = sign_in("helper", PW2)
    s, _, page = req("POST", "/v1/commands/page.create", {"data": {"slug": "by-owner", "title": "صفحهٔ مالک", "published": True, "doc": {"sections": [{"blocks": [{"id": "h", "type": "hero", "props": {"title": "عنوان"}}]}]}}}, who=cookie); note("person: page.create", s)
    s, _, f = req("POST", "/v1/commands/faq_item.create", {"data": item("پرسش مالک")}, who=cookie); note("person: faq_item.create", s)
    note("person: record update", req("PUT", f"/v1/entities/faq_item/{f['id']}", {"data": item("پرسش مالک دوباره"), "version": f["version"]}, who=cookie)[0])
    note("person: record delete", req("DELETE", f"/v1/entities/page/{page['id']}?version={page['version']}", who=cookie)[0])
    note("second person: faq_item.create", req("POST", "/v1/commands/faq_item.create", {"data": item("پرسش دوم")}, who=helper)[0])
    for yes in (True, False):
        s, _, b = req("POST", "/v1/mcp", {"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "faq_item__create", "arguments": {"data": item(f"کارگزار {yes}")}}}, bearer=keys["mcp"]); note(f"agent files {yes}", s)
        pid = q("SELECT id FROM proposal WHERE origin = 'mcp' AND status = 'pending'")[-1][0]
        note(f"person decides agent's {yes}", req("POST", "/v1/commands/proposal.decide", {"id": pid, "approve": yes}, who=cookie)[0])
    s, _, b = req("POST", "/v1/api/commands/faq_item.create", {"data": item("برنامه")}, bearer=keys["api"]); note("program key files", s)
    note("person decides program's", req("POST", "/v1/commands/proposal.decide", {"id": b["proposal_id"], "approve": True}, who=cookie)[0])
    note("agent reads", req("POST", "/v1/mcp", {"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {"name": "faq_item__find", "arguments": {}}}, bearer=keys["mcp"])[0])
    s, _, b = req("POST", "/v1/agent/chat", {"text": "ASK:one"}, who=cookie); note("assistant turn", s)
    note("person decides assistant's", req("POST", "/v1/commands/proposal.decide", {"id": b["proposal_ids"][0], "approve": True}, who=cookie)[0])
    s, _, b = req("POST", "/v1/commands/engine.run.start", {"workflow": "ask_q", "key": "one"}, who=cookie); note("agent run started", s)
    for _ in range(600):
        p = q("SELECT id FROM proposal WHERE origin = 'engine' AND status = 'pending'")
        if p: break
        time.sleep(0.25)
    assert p, (q("SELECT status, waiting_on, error FROM engine_run") if False else q("SELECT * FROM engine_run"), q("SELECT origin, status FROM proposal"), (top / "serve.log").read_text()[-2000:])
    note("person decides run's", req("POST", "/v1/commands/engine.approval.decide", {"id": p[0][0], "approve": True}, who=cookie)[0])
    g["cookie"] = cookie
    why = book(); note("visitor: booking", why or "booked")
    why = seed_shop()
    if not why: note("visitor: order", place_order(10) or "ordered");
    else: note("shop", why)
    down()
    for label, a, inp in (("topup", ("wallet", "topup", "5000000", "--ref", "r1"), None), ("prices", ("wallet", "prices", "set", "--file", str(top / "p.toml"), "--off-modules", "grant"), None),
                          ("grant", ("entitlement", "grant", "--feature", "module:shop", "--note", "made up"), None), ("revoke-free user add", ("user", "add", "--username", "second", "--role", "admin"), PW2 + "\n"),
                          ("data import", ("data", "import", "--command", "licenses.import", "--input", str(top / "d.jsonl")), None),
                          ("data put", ("data", "put", "--table", "faq_faq_item", "--key", q("SELECT id FROM faq_faq_item ORDER BY rowid LIMIT 1")[0][0], "--set", "data=" + json.dumps(item("changed by the operator"), ensure_ascii=False), "--backup-dir", str(top / "bk")), None),
                          ("translations", ("translations", "import", "--file", str(top / "tr.json")), None),
                          ("pack again", ("pack", "apply", "--pack", str(top / "old-tag" / "packs" / "salon")), None)):
        rc, said = cli(v, *a, inp=inp); note(f"operator: {label}", rc)
        if rc: info(f"operator {label} under .{v}: exit {rc}: {said.strip().splitlines()[-1][:200]}")
    boot(v); time.sleep(3); down()
    return dict(ran)

def who(names, value):
    if not isinstance(value, str): return value
    return UUID.sub(lambda m: names.get(m.group(0), "<id>"), value)
def columns():
    """Every column of every table that names an actor or an author, with the type of each value, ids made plain."""
    names = {u: f"user:{n}" for u, n in q("SELECT id, username FROM users")}
    got = {}
    for t, in q("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' AND name NOT LIKE '%_fts%' AND name NOT LIKE '\\_%' ESCAPE '\\'"):
        cols = [c[1] for c in q(f'PRAGMA table_info("{t}")') if ACTORISH.search(c[1])]
        if not cols: continue
        if t == "event_log": cols += ["entity_type", "event", "changed"]
        sel = ", ".join(f'"{c}", typeof("{c}")' for c in cols)
        rows = collections.Counter()
        for r in q(f'SELECT {sel} FROM "{t}"'):
            rows[tuple((c, who(names, r[2 * i]), r[2 * i + 1]) for i, c in enumerate(cols))] += 1
        got[t] = rows
    return got

sides, acted = {}, {}
for v in ("49", "50"):
    restore("base")
    acted[v] = act(v)
    if PLANT == "actor" and v == "50":
        for trigger, in q("SELECT name FROM sqlite_master WHERE type = 'trigger' AND tbl_name = 'event_log'"): write(f"DROP TRIGGER {trigger}")   # the plant only
        changed_ = write("UPDATE event_log SET actor_kind = 'visitor' WHERE seq = (SELECT max(seq) FROM event_log WHERE actor_kind <> 'visitor')")
        info(f"PLANTED rows: {changed_}")
    sides[v] = columns()
    rc49, rc50 = audit(PROG["49"]), audit(PROG["50"])
    check(f"written by .{v}: audit verify holds under both programs", rc49[0] == 0 and rc50[0] == 0, (rc49, rc50))
    info(f".{v} actions: {acted[v]}")
    info(f".{v} event rows: {sum(sides[v]['event_log'].values())}; by (actor kind): {sorted(collections.Counter(dict((c, x) for c, x, _ in k).get('actor_kind') for k in sides[v]['event_log'].elements()).items(), key=str)}")
check("the same actions came back the same way", acted["49"] == acted["50"], {k: (acted["49"].get(k), acted["50"].get(k)) for k in set(acted["49"]) | set(acted["50"]) if acted["49"].get(k) != acted["50"].get(k)})
differ = 0
for t in sorted(set(sides["49"]) | set(sides["50"])):
    a, b = sides["49"].get(t, collections.Counter()), sides["50"].get(t, collections.Counter())
    if a != b:
        differ += 1
        for k in list((a - b).items())[:6]: info(f"only .49 {t} x{k[1]}: {[(c, x, y) for c, x, y in k[0]]}"[:500])
        for k in list((b - a).items())[:6]: info(f"only .50 {t} x{k[1]}: {[(c, x, y) for c, x, y in k[0]]}"[:500])
    check(f"actor and author columns of {t}: {sum(a.values())} rows under .49, {sum(b.values())} under .50, the same values and types", a == b)

# --- every command, every kind of caller ----------------------------------------------------------
src = subprocess.run(["git", "grep", "-h", "-o", "const NAME: &'static str = \"[a-z_0-9]*\\.[a-z_0-9.]*\"", "HEAD", "--", "crates/*/src/*"], cwd=ROOT, capture_output=True, text=True).stdout
from_source = set(re.findall(r'"([^"]+)"', src))
CALLERS = ("owner", "second person", "nobody", "agent key", "program key")
def matrix(v):
    global cookie
    restore("base"); boot(v); cookie = login()
    helper = sign_in("helper", PW2)
    if PLANT == "role" and v == "50":
        info(f"PLANTED rows: {write('UPDATE roles SET perms = ? WHERE name = ?', (json.dumps([chr(42) + ':' + chr(42)]), 'helper'))}")
        down(); boot(v); cookie = login(); helper = sign_in("helper", PW2)
    lists = {}
    for label, c in (("owner", cookie), ("second person", helper)):
        lists[label] = sorted(x["name"] for x in must("GET", "/v1/commands", who=c))
    s, _, b = req("POST", "/v1/mcp", {"jsonrpc": "2.0", "id": 1, "method": "tools/list"}, bearer=keys["mcp"])
    lists["agent key"] = sorted(x["name"] for x in b["result"]["tools"])
    names = sorted(from_source | set(lists["owner"]))
    return lists, names
def tries(v, names):
    global cookie
    got = {}
    for caller in CALLERS:
        restore("base"); boot(v); cookie = login()
        if PLANT == "role" and v == "50":
            write("UPDATE roles SET perms = ? WHERE name = 'helper'", (json.dumps(["*:*"]),)); down(); boot(v); cookie = login()
        helper = sign_in("helper", PW2)
        for n, name in enumerate(names):
            if name == "users.set_active" or name.startswith("mcp.key.revoke"): pass
            ip = f"198.51.{n % 200}.{CALLERS.index(caller) + 1}"
            if caller == "agent key":
                if n and n % 100 == 0: down(); boot(v)
                s, _, b = req("POST", "/v1/mcp", {"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": name.replace(".", "__"), "arguments": {}}}, bearer=keys["mcp"], ip=ip)
                if isinstance(b, dict) and "error" in b and s == 200: s = f"200 error {b['error'].get('code')}: {UUID.sub('<id>', str(b['error'].get('message')))[:80]}"
                elif s == 200: s = "200 refused" if b["result"].get("isError") else "200 ran"
            elif caller == "program key":
                if n and n % 100 == 0: down(); boot(v)
                s = req("POST", f"/v1/api/commands/{name}", {}, bearer=keys["api"], ip=ip)[0]
            else:
                c = {"owner": cookie, "second person": helper, "nobody": None}[caller]
                s = req("POST", f"/v1/commands/{name}", {}, who=c, ip=ip)[0]
            got[(caller, name)] = s
        down()
    return got

lists, names_all = {}, set()
for v in ("49", "50"):
    lists[v], names = matrix(v); down(); names_all |= set(names)
names_all = sorted(names_all)
res = {v: tries(v, names_all) for v in ("49", "50")}
(OUT / "callers.tsv").write_text("".join(f"{c}\t{n}\t{res['49'][(c, n)]}\t{res['50'][(c, n)]}\n" for c, n in res["49"]))
info(f"commands tried: {len(names_all)} by {len(CALLERS)} kinds of caller = {len(res['49'])} calls under each program")
for c in CALLERS:
    info(f"{c}: under .49 {dict(sorted(collections.Counter(str(res['49'][(c, n)])[:10] for n in names_all).items()))}")
def let_in(s): return (isinstance(s, int) and s < 300) or s == "200 ran"
diff = {k: (res["49"][k], res["50"][k]) for k in res["49"] if res["49"][k] != res["50"][k]}
wider = {k: v for k, v in diff.items() if let_in(v[1]) and not let_in(v[0]) or v[0] in (401, 403, 404) and v[1] not in (401, 403, 404)}
for k, v in sorted(diff.items()): info(f"differs: {k[0]} | {k[1]}: .49 {v[0]} -> .50 {v[1]}")
check(f"no call that .49 refused is let further by .50 ({len(wider)} of {len(res['49'])})", not wider, wider)
info(f"calls answered differently: {len(diff)}")
for label in lists["49"]:
    more, less = sorted(set(lists["50"][label]) - set(lists["49"][label])), sorted(set(lists["49"][label]) - set(lists["50"][label]))
    info(f"listed to {label}: {len(lists['49'][label])} under .49, {len(lists['50'][label])} under .50; no longer listed: {less}")
    check(f"nothing new is listed to {label}", not more, more)
end()
