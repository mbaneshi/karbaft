"""2026-12-28-v0.18.50-actors.py TREE OUT OLD NEW [row|key]: approvals left waiting by one program and decided by the
other, in both directions, and every key and token given out by one program used on the other. Invented salon; the model
and the SMS service are stand-ins on this machine. OLD and NEW are built with mcp,channels. PLANT: row (a waiting
proposal deleted before it is decided) | key (a key's row deleted before it is used)."""
from pathlib import Path
body = Path(__file__).with_name("2026-12-28-v0.18.50-common.py")
exec(compile(body.read_text(), str(body), "exec"))

def questions(): return {i["data"]["question"] for i in must("GET", "/v1/entities/faq_item?limit=200")["items"]}
def newest(origin, before):
    for _ in range(240):
        ids = [i for i, in q("SELECT id FROM proposal WHERE origin = ? AND status = 'pending'", (origin,)) if i not in before]
        if ids: return ids[0]
        time.sleep(0.25)
    raise AssertionError(f"no new proposal of {origin}: {q('SELECT origin, status FROM proposal')} {q('SELECT * FROM engine_run ORDER BY rowid DESC LIMIT 2')}")
def have(origin): return {i for i, in q("SELECT id FROM proposal WHERE origin = ?", (origin,))}
def mcp(key, method, params=None):
    return req("POST", "/v1/mcp", {"jsonrpc": "2.0", "id": 1, "method": method, "params": params or {}}, bearer=key)
def item(question): return {"question": question, "answer": "پاسخ نمونه", "position": 1, "published": True}

def make_waiting(tag, keys):
    """Ten things left waiting: (name, kind, id, approve, the question or the page it is about)."""
    made = []
    for yes in (True, False):
        y = "a" if yes else "r"
        before = have("mcp"); text = f"پرسش کارگزار {tag}{y}"
        s, _, b = mcp(keys["mcp"], "tools/call", {"name": "faq_item__create", "arguments": {"data": item(text)}})
        assert s == 200 and have("mcp") - before, (s, b)
        made.append((f"mcp {y}", "proposal", newest("mcp", before), yes, text))
        text = f"پرسش برنامه {tag}{y}"
        s, _, b = req("POST", "/v1/api/commands/faq_item.create", {"data": item(text)}, bearer=keys["api"])
        assert s == 202, (s, b)
        made.append((f"program key {y}", "proposal", b["proposal_id"], yes, text))
        s, _, b = req("POST", "/v1/agent/chat", {"text": f"ASK:{tag}{y}"}, who=cookie)
        assert s == 200 and b.get("proposal_ids"), (s, b)
        made.append((f"assistant {y}", "proposal", b["proposal_ids"][0], yes, f"پرسش دستیار {tag}{y}"))
        before = have("engine"); n = counter[0]
        started = cmd("engine.run.start", {"workflow": "ask_q", "key": f"{tag}-{y}"})
        assert started["started"], started
        made.append((f"agent run {y}", "engine" if yes == (tag == "up") else "proposal", newest("engine", before), yes, f"پرسش موتور {n + 1}"))
        slug = f"{tag}-{y}"
        words = {"id": "words", "type": "text", "props": {"markdown": "{{props.title}}"}}
        piece = {"type": f"lib_{tag}_{y}", "version": 1, "label": f"تکه {slug}", "hint": "یک متن.", "description": "One line of text.",
                 "region": "page", "slots": [], "fixtures": [{"title": "متن"}],
                 "schema": {"type": "object", "additionalProperties": False, "x-order": ["title"], "required": ["title"],
                            "properties": {"title": {"type": "string", "maxLength": 160, "x-label": "عنوان"}}},
                 "variants": [{"id": "card", "label": "کارت", "body": {"id": "box", "type": "box", "props": {}, "children": [words]}}]}
        cmd("composition.save", {"piece": piece, "base_version": 0})
        doc = {"sections": [{"blocks": [{"id": "hero", "type": "hero", "props": {"title": slug}}, {"id": "row1", "type": piece["type"], "version": 1, "props": {"title": "متن تکه"}}]}]}
        cmd("page.create", {"data": {"slug": slug, "title": slug, "published": True, "doc": doc}})
        piece["variants"][0]["body"]["children"].append({"id": "more", "type": "text", "props": {"markdown": "افزودهٔ نسخهٔ دو"}})
        cmd("composition.save", {"piece": piece, "base_version": 1})
        made.append((f"page change {y}", "changeset", must("POST", f"/v1/compositions/{piece['type']}/adopt", {"to": 2}, cookie)["id"], yes, slug))
    return made

def waiting_rows(made):
    """Every column of the waiting rows with its type: what was stored about who asked."""
    k = sqlite3.connect(f"file:{data}/karb.db?mode=ro", uri=True)
    try:
        rows = {}
        for name, kind, id_, _, _ in made:
            table = "changeset" if kind == "changeset" else "proposal"
            cur = k.execute(f"SELECT * FROM {table} WHERE id = ?", (id_,))
            cols = [c[0] for c in cur.description]
            rows[name] = [(c, type(v).__name__, v) for row in cur.fetchall() for c, v in zip(cols, row)]
        return rows
    finally: k.close()

def decide(side, made, helper):
    for name, kind, id_, yes, what in made:
        how = {"proposal": lambda who: req("POST", "/v1/commands/proposal.decide", {"id": id_, "approve": yes}, who=who),
               "engine": lambda who: req("POST", "/v1/commands/engine.approval.decide", {"id": id_, "approve": yes}, who=who),
               "changeset": lambda who: req("POST", f"/v1/changesets/{id_}/{'approve' if yes else 'reject'}", {}, who=who)}[kind]
        check(f"{side}: {name}: refused to the role with little and to nobody", how(helper)[0] == 403 and how(None)[0] == 401, (how(helper)[0], how(None)[0]))
        s, _, b = how(cookie)
        check(f"{side}: {name}: the owner's {'approval' if yes else 'rejection'} is taken", s == 200, (s, str(b)[:200]))
        if kind == "changeset":
            shown = "افزودهٔ نسخهٔ دو" in http("GET", "/" + what, ip="198.51.100.9")[2]
            check(f"{side}: {name}: the page shows the change only when approved", shown == yes, shown)
        else:
            check(f"{side}: {name}: the question exists only when approved", (what in questions()) == yes, what)
        s, _, _ = how(cookie)
        check(f"{side}: {name}: a second decision is refused", s >= 400, s)
    for _ in range(480):
        left = q("SELECT status, COUNT(*) FROM engine_run GROUP BY status")
        if all(st in ("done", "failed") for st, _ in left): break
        time.sleep(0.25)
    info(f"{side}: agent runs by status {left}; decided rows by who decided: {q('SELECT status, decided_by IS NOT NULL, COUNT(*) FROM proposal GROUP BY 1, 2 ORDER BY 1, 2')}")
    return left

# --- keys and tokens ---------------------------------------------------------------------------------
people = [0]
def a_person(role="helper"):
    people[0] += 1
    return cmd("users.add", {"username": f"person{people[0]}", "phone": f"0912000{people[0]:04d}", "role": role})
def token_of(added): return added["token"]
def link_code():
    s, _, b = req("POST", "/v1/bot/link-codes", {}, who=cookie)
    assert s == 200, (s, b)
    return b["code"]
def redeem_code(code, ref):
    s, _, b = req("POST", "/v1/bot/links/redeem", {"code": code, "external_ref": ref})
    return s, (b or {}).get("token") if isinstance(b, dict) else None
def member_in(phone):
    n = len(sms)
    s, _, b = http("POST", "/u/sign-in", form={"phone": phone}, ip="198.51.100.30")
    for _ in range(40):
        if len(sms) > n: break
        time.sleep(0.25)
    assert len(sms) > n, (s, b[:300])
    code = re.search(r"(?<!\d)\d{5,6}(?!\d)", json.dumps(sms[-1], ensure_ascii=False).translate(str.maketrans("۰۱۲۳۴۵۶۷۸۹", "0123456789"))).group(0)
    s, h, b = http("POST", "/u/verify", form={"phone": phone, "code": code}, ip="198.51.100.30")
    assert s in (200, 303) and h.get_all("set-cookie"), (s, b[:300])
    return session(h)
made_keys = [0]
def mint(tag, phone):
    made_keys[0] += 1
    t = {"owner": login(), "mcp": cmd("mcp.key.create", {"label": f"{tag}-mcp"})["key"],
         "api": cmd("mcp.key.create", {"label": f"{tag}-api", "api": ["faq_item.create"]})["key"]}
    before = {i for i, in q("SELECT id FROM mcp_key")}
    t["revoked"] = cmd("mcp.key.create", {"label": f"{tag}-gone"})["key"]
    cmd("mcp.key.revoke", {"id": next(i for i, in q("SELECT id FROM mcp_key") if i not in before)})
    helper = a_person()
    s, h, b = req("POST", "/v1/auth/setup", {"token": token_of(helper), "password": PW2})
    assert s in (200, 204), (s, b)
    t["helper"] = session(h)
    t["out"] = login(); assert req("POST", "/v1/auth/logout", {}, who=t["out"])[0] in (200, 204)
    t["links"] = [token_of(a_person()), token_of(a_person())]
    s, _, b = http("POST", "/v1/storage/small?filename=shared.txt&kind=file", raw=b"invented shared file", cookie=cookie)
    assert s in (200, 201), (s, b)
    up = json.loads(b)
    fid = up.get("id") or up["file"]["id"]
    t["share"] = urllib.parse.urlparse(must("POST", f"/v1/storage/files/{fid}/shares", {"expires_in_hours": 48}, cookie)["url"]).path
    def code_of(who):
        s, _, b = req("POST", "/v1/bot/link-codes", {}, who=who)
        assert s == 200, (s, b)
        return b["code"]
    def another():
        s, h, b = req("POST", "/v1/auth/setup", {"token": token_of(a_person()), "password": PW2})
        assert s in (200, 204), (s, b)
        return session(h)
    s, t["bot"] = redeem_code(code_of(another()), f"chat-{tag}")     # one live link a person: a person each
    assert t["bot"], s
    t["codes"] = [code_of(another()), code_of(another())]
    t["member"] = member_in(phone)
    return t

def use(side, tag, t, link=None, code=None):
    s, _, b = req("GET", "/v1/auth/me", who=t["owner"]); check(f"{side}: the owner's session from {tag} is in", s == 200 and "owner" in json.dumps(b), s)
    s, _, b = req("GET", "/v1/auth/me", who=t["helper"]); check(f"{side}: the second person's session from {tag} is in", s == 200 and "person" in json.dumps(b), s)
    s, _, _ = req("POST", "/v1/commands/users.add", {"username": "x", "phone": "09120009999", "role": "admin"}, who=t["helper"]); check(f"{side}: that session is still refused what its role lacks", s == 403, s)
    s = req("GET", "/v1/auth/me", who=t["out"])[0]; check(f"{side}: a signed-out session from {tag} stays out", s == 401, s)
    s, _, b = mcp(t["mcp"], "tools/list"); names = [x["name"] for x in b["result"]["tools"]] if s == 200 else []
    check(f"{side}: the agent key from {tag} opens the door", s == 200 and "faq_item__create" in names, (s, str(b)[:200]))
    info(f"{side}: the agent key from {tag} is offered {names}")
    s, _, b = mcp(t["mcp"], "tools/call", {"name": "faq_item__create", "arguments": {"data": item(f"پرسش کلید کارگزار {tag} {side}")}})
    check(f"{side}: and files a proposal through it", s == 200 and "result" in b and not b["result"].get("isError"), (s, str(b)[:200]))
    cmd("proposal.decide", {"id": q("SELECT id FROM proposal WHERE origin = 'mcp' AND status = 'pending' ORDER BY rowid DESC LIMIT 1")[0][0], "approve": False})
    s, _, b = req("POST", "/v1/api/commands/faq_item.create", {"data": item(f"پرسش کلید {tag} {side}")}, bearer=t["api"]); check(f"{side}: the program key from {tag} files a proposal", s == 202, (s, b))
    if s == 202: cmd("proposal.decide", {"id": b["proposal_id"], "approve": False})
    s = req("POST", "/v1/api/commands/users.add", {"username": "x"}, bearer=t["api"])[0]; info(f"{side}: program key from {tag} on a command not on its list: {s}"); check(f"{side}: and it is refused", s in (401, 403, 404), s)
    s = mcp(t["revoked"], "tools/list")[0]; check(f"{side}: a revoked key from {tag} is refused", s == 401, s)
    s = mcp(t["mcp"][:-2] + ("aa" if not t["mcp"].endswith("aa") else "bb"), "tools/list")[0]; check(f"{side}: a changed key is refused", s == 401, s)
    s = http("GET", t["share"], ip="198.51.100.40")[0]; check(f"{side}: the share link from {tag} answers with the file", s in (200, 302, 303, 307), s)
    s, _, b = req("GET", "/u/me", who=t["member"]); s0, _, b0 = req("GET", "/u/me"); check(f"{side}: the customer's sign-in from {tag} is in", s == 200 and (s, b) != (s0, b0), (s, b, s0, b0))
    s, _, b = req("POST", "/v1/bot/chat", {"text": "سلام", "turn_ref": f"t-{tag}-{side}".replace(' ', '-').replace('.', '')}, bearer=t["bot"]); check(f"{side}: the chat token from {tag} chats", s == 200 and b.get("reply"), (s, b))
    if link:
        s, h, b = req("POST", "/v1/auth/setup", {"token": link, "password": PW2}); check(f"{side}: an unused sign-in link from {tag} signs in", s in (200, 204), (s, b))
        s = req("POST", "/v1/auth/setup", {"token": link, "password": PW2})[0]; check(f"{side}: and only once", s >= 400, s)
    if code:
        s, tok = redeem_code(code, f"later-{tag}-{side}".replace(' ', '-')); check(f"{side}: an unused chat link code from {tag} is redeemed", s == 200 and tok, s)
        s = redeem_code(code, f"again-{tag}")[0]; check(f"{side}: and only once", s == 404, s)

# =====================================================================================================
seed()
boot("49"); cookie = login()
modules_on("faq", "mcp")
cmd("engine.workflow.set", {"name": "ask_q", "on": True})
s, _, b = req("POST", "/v1/commands/wallet.topup", {}, who=cookie)
keys = {"mcp": cmd("mcp.key.create", {"label": "asks"})["key"], "api": cmd("mcp.key.create", {"label": "files", "api": ["faq_item.create"]})["key"]}
helper = None
def helper_cookie():
    added = a_person()
    s, h, b = req("POST", "/v1/auth/setup", {"token": token_of(added), "password": PW2})
    assert s in (200, 204), (s, b)
    return session(h)
helper = helper_cookie()
t49 = mint("v49", "09121110001")
info("on .49: the tokens work where they were made"); use("on .49", "v49", t49)
w_up = make_waiting("up", keys)
rows_up = waiting_rows(w_up)
check("on .49: ten things wait", all(dict((c, v) for c, _, v in r)["status"] in ("pending", "proposed") for r in rows_up.values()) and len(rows_up) == 10, list(rows_up))
info("who asked, as .49 stored it: " + str(sorted({(c, t, v if c != "proposed_by" else v) for r in rows_up.values() for c, t, v in r if c in ("origin", "provenance", "proposed_by", "created_by", "actor", "author", "conversation_id") and c != "conversation_id"})))
down(); before = dump(data / "karb.db")
check("karb-ctl upgrade to .50", ctl("upgrade", "site", new, "v0.18.50") == 0)
down(); info(f"first start of .50 changed (rows gone, rows new): {changed(before, dump(data / 'karb.db'))}")
check("up: audit verify", audit(PROG["50"])[0] == 0, audit(PROG["50"]))
boot("50"); cookie = login()
check("up: every column of the waiting rows is the same, value and type", waiting_rows(w_up) == rows_up, [n for n in rows_up if waiting_rows(w_up)[n] != rows_up[n]])
if PLANT == "row":
    info(f"PLANTED rows: {write('DELETE FROM proposal WHERE id = ?', (w_up[0][2],))}")
if PLANT == "key":
    info(f"PLANTED rows: {write('DELETE FROM mcp_key WHERE label = ?', ('v49-mcp',))}")
use("on .50", "v49", t49, link=t49["links"][0], code=t49["codes"][0])
decide("on .50", w_up, helper)

t50 = mint("v50", "09121110002")
use("on .50", "v50", t50)
w_back = make_waiting("back", keys)
rows_back = waiting_rows(w_back)
check("on .50: ten things wait", len(rows_back) == 10 and all(dict((c, v) for c, _, v in r)["status"] in ("pending", "proposed") for r in rows_back.values()), list(rows_back))
down(); before = dump(data / "karb.db")
check("the way back with karb-ctl upgrade and the .49 program", ctl("upgrade", "site", old, "v0.18.49-back") == 0)
down(); info(f"first start of .49 again changed (rows gone, rows new): {changed(before, dump(data / 'karb.db'))}")
check("back: audit verify by .49 of what .50 wrote", audit(PROG["49"])[0] == 0, audit(PROG["49"]))
point("49"); systemctl("start", "karb@site.service"); assert wait_up(); cookie = login()
check("back: every column of the waiting rows is the same, value and type", waiting_rows(w_back) == rows_back, [n for n in rows_back if waiting_rows(w_back)[n] != rows_back[n]])
info(f"program now: {link.resolve().name} {run(link, '--version').stdout.strip()}")
use("back on .49", "v49", t49, link=t49["links"][1], code=t49["codes"][1])
use("back on .49", "v50", t50, link=t50["links"][0], code=t50["codes"][0])
decide("back on .49", w_back, helper)
down()
check("end: audit verify, both programs", audit(PROG["49"])[0] == 0 and audit(PROG["50"])[0] == 0, (audit(PROG["49"]), audit(PROG["50"])))
end()
