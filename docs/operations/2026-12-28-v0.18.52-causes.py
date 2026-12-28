"""2026-12-28-v0.18.52-causes.py TREE OUT OLD NEW [PLANT]: (b) what may stand as a from: cause. Every word and some
junk on the two doors that may get one (contact request, booking); a word on every other door leaves none; .51 reads
and verifies .52's lines and back; approvals keep their own cause; erasure. PLANT: order (a from: cause put on an
order's line) | free (free text put as a lead's cause) | job (another job with a from: word) | word (a booking's job with
another word than the booking)."""
from pathlib import Path
import sys
plant_ = sys.argv[5] if len(sys.argv) > 5 else None
sys.argv = sys.argv[:5]
for part in ("common", "doors"):
    body = Path(__file__).with_name(f"2026-12-28-v0.18.52-{part}.py")
    exec(compile(body.read_text(), str(body), "exec"))
ID = "01a2be86-6cd9-7711-8dfb-23ef5c3d43be"
GOOD = {"search": "from:search", "social": "from:social", "site": "from:site", "message": "from:message", "unknown": "from:unknown",
        f"post.{ID}": "from:unknown", f"notice.{ID}": "from:unknown", None: "from:unknown"}
JUNK = ["09121234567", "a" * 400, "مریم", "notice.123", f"notice.{ID.upper()}", f"notice.{ID}x", "Search", "post.", "x' OR '1'='1", "<b>", "from:search"]
ALLOWED = {"lead", "booking", "appointment"}
CLOSED = re.compile(r"from:(unknown|site|search|social|message)\Z")
site()
start("51"); switch("52"); g["cookie"] = cookie
for door in ("contact", "booking"):
    for word in list(GOOD) + JUNK:
        ok_, said, lines = send(load(door, word))
        got = sorted({c for t, e, c, *_ in lines if e == f"{t}.created" and t in ALLOWED})
        want = GOOD.get(word, "from:unknown")
        check(f"{door}, word {str(word)[:24]!r}: taken, and the created line says {want[:24]}", ok_ and got == [want], (said, got))
for door in [d for d in DOORS if d not in ("contact", "booking")]:
    for word in ("search", f"notice.{ID}"):
        ok_, said, lines = send(load(door, word))
        check(f"{door}, word {word[:6]}: taken, and no line of it has a from: cause", ok_ and not froms(lines), (said, froms(lines)))
if plant_:
    down()
    for trigger, in q("SELECT name FROM sqlite_master WHERE type = 'trigger' AND tbl_name = 'event_log'"): write(f"DROP TRIGGER {trigger}")   # the plant only
    if plant_ == "order": info(f"PLANTED rows: {write('UPDATE event_log SET cause = ? WHERE seq = (SELECT max(seq) FROM event_log WHERE event = ?)', ('from:search', 'shop_order.created'))}")
    if plant_ in ("job", "word"):
        seq, after, cause = q("SELECT seq, after, cause FROM event_log WHERE event = 'job_once.scheduled' AND cause = 'from:search' ORDER BY seq DESC LIMIT 1")[0]
        if plant_ == "job": info(f"PLANTED rows: {write('UPDATE event_log SET after = ? WHERE seq = ?', (json.dumps({**json.loads(after), 'command': 'appointment.run_due', 'key': 'other'}), seq))} (another job carries the word)")
        else: info(f"PLANTED rows: {write('UPDATE event_log SET cause = ? WHERE seq = ?', ('from:social', seq))} (the booking's own job says another word)")
    if plant_ == "free": info(f"PLANTED rows: {write('UPDATE event_log SET cause = ? WHERE seq = (SELECT max(seq) FROM event_log WHERE event = ?)', ('from:free text', 'lead.created'))}")
    systemctl("start", "karb@site.service"); assert wait_up()
rows = q("SELECT entity_type, event, cause, entity_id, after FROM event_log WHERE cause LIKE 'from:%'")
info(f"from: lines by record type and event: {sorted(collections.Counter((t, e) for t, e, *_ in rows).items())}")
books = {i: c for i, c in q("SELECT entity_id, cause FROM event_log WHERE event = 'booking.created'")}
def own_hold_job(t, e, c, after):
    """The job that lets a booking's own hold run out, tied to the booking by its id, with the same word."""
    if (t, e) != ("job_once", "job_once.scheduled"): return False
    job = json.loads(after or "{}")
    key = str(job.get("key"))
    return job.get("command") == "appointment.hold.expire" and key.startswith("hold:") and books.get(key[5:]) == c
jobs = [r for r in rows if own_hold_job(r[0], r[1], r[2], r[4])]
other = sorted({(t, e) for t, e, c, i, after in rows if t not in ALLOWED and not own_hold_job(t, e, c, after)})
info(f"of them {len(jobs)} are a booking's own hold-expiry job with that booking's word")
check(f"of {len(rows)} from: causes in the whole log, every one is on a line of a contact request, of a booking, or of that booking's own hold-expiry job", rows and not other, other)
check("every one is one of the five words", all(CLOSED.match(c) for t, e, c, *_ in rows), sorted({c[:40] for t, e, c, *_ in rows if not CLOSED.match(c)}))
chain("over the lines .52 wrote")
switch("51", "back"); g["cookie"] = cookie
ok_, said, lines = send(load("contact", "search")); check("on .51 after .52: a request is taken and has no from: cause", ok_ and not froms(lines), froms(lines))
chain("after .51 wrote on top")
switch("52", "again"); g["cookie"] = cookie
# a command with a cause of its own keeps it
modules_on("faq", "mcp")
key = cmd("mcp.key.create", {"label": "p", "api": ["faq_item.create"]})["key"]
s, _, b = req("POST", "/v1/api/commands/faq_item.create", {"data": {"question": "پرسش", "answer": "پاسخ", "position": 1, "published": False}}, bearer=key)
at_ = mark(); s2 = req("POST", "/v1/commands/proposal.decide", {"id": b["proposal_id"], "approve": True}, who=cookie)[0] if s == 202 else 0
lines = lines_since(at_)
own = sorted({c for t, e, c, *_ in lines if e == "faq_item.created"}, key=str)
check("an approval keeps its own cause", s2 == 200 and own and all(c and not c.startswith("from:") for c in own), (s, s2, own))
info(f"  its cause: {[str(c).split(':')[0] for c in own]}")
s3 = req("POST", "/v1/commands/proposal.decide", {"id": b["proposal_id"], "approve": True}, who=cookie)[0]
check("and is settled once", s3 >= 400, s3)
lid, = q("SELECT entity_id FROM event_log WHERE event = 'lead.created' AND cause = 'from:search' ORDER BY seq DESC LIMIT 1")[0]
lead = must("GET", f"/v1/entities/lead/{lid}", who=cookie)
secret = [str(v) for k, v in lead["data"].items() if k in ("name", "phone", "message") and v]
s = req("POST", "/v1/commands/lead.erase", {"id": lead["id"]}, who=cookie)[0]
left = q("SELECT seq, cause FROM event_log WHERE entity_id = ?", (lead["id"],))
text = json.dumps(q("SELECT cause, before, after FROM event_log WHERE entity_id = ?", (lead["id"],)), ensure_ascii=False)
check("erasure: the request is gone and its lines hold no name, number or message", s == 200 and left and not any(v in text for v in secret), (s, [v for v in secret if v in text]))
info(f"erased record's causes: {sorted({c for _, c in left if c})}")
chain("end")
end()
