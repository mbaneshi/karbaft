"""2026-12-28-v0.18.52-round.py TREE OUT OLD NEW [PLANT]: old -> .52 -> old -> .52 with a marked request and a marked
booking and edits on both sides; the log chain verified after every step, row counts equal across every change of
program. OLD is .51; with OLDV=35 in the environment (and KARB35) the old side is v0.18.35 on its own pack.
PLANT: row (a row deleted across a change of program) | chain (a line of the log altered) | edit (a marked request
altered behind the programs)."""
from pathlib import Path
import sys, os
plant_ = sys.argv[5] if len(sys.argv) > 5 else None
sys.argv = sys.argv[:5]
for part in ("common", "doors"):
    body = Path(__file__).with_name(f"2026-12-28-v0.18.52-{part}.py")
    exec(compile(body.read_text(), str(body), "exec"))
O = os.environ.get("OLDV", "51")
programs = (O, "52")
VOLATILE = re.compile(r"sessions|job_state|heartbeat|visit_.*|backup_mark|sqlite_.*|rate_.*")
def rows():
    return {n: q(f'SELECT count(*) FROM "{n}"')[0][0] for n, in q("SELECT name FROM sqlite_master WHERE type = 'table' AND sql NOT LIKE 'CREATE VIRTUAL%'") if not VOLATILE.fullmatch(n)}
def verify(where): chain(where, programs)
def change(to, label, planted=False):
    global cookie
    time.sleep(13)   # the ten-second job hands on what was just written, so that it is not counted as the next program's
    down(); before = rows()
    switch(to, label); g["cookie"] = cookie
    down()
    if planted and plant_ == "row":
        info(f"PLANTED rows: {write('DELETE FROM leads_lead WHERE id = (SELECT id FROM leads_lead LIMIT 1)')}")
    after = rows()
    diff = {t: (before[t], after.get(t)) for t in before if before[t] != after.get(t)}
    if diff:
        info(f"{label}: counts that differ {diff}")
        info(f"{label}: new log lines {q('SELECT entity_type, event, cause FROM event_log ORDER BY seq DESC LIMIT ?', (max(0, after.get('event_log', 0) - before.get('event_log', 0)),))}")
        info(f"{label}: new jobs {q('SELECT * FROM job_once ORDER BY rowid DESC LIMIT ?', (max(0, after.get('job_once', 0) - before.get('job_once', 0)),))}")
    check(f"{label}: the same number of rows in each of {len(before)} tables", not diff, diff)
    if set(after) - set(before): info(f"{label}: tables new after this step: {sorted(set(after) - set(before))}")
    systemctl("start", "karb@site.service"); assert wait_up()
    verify(label)
def newest(event): return q("SELECT entity_id FROM event_log WHERE event = ? ORDER BY seq DESC LIMIT 1", (event,))[0][0]
def one(kind, id_): return must("GET", f"/v1/entities/{kind}/{id_}", who=cookie)
def add(word_lead, word_booking, label):
    made = {}
    for door, kind, word in (("contact", "lead", word_lead), ("booking", "booking", word_booking)):
        ok_, said, lines = send(load(door, word))
        check(f"{label}: a {kind} is made", ok_, said)
        made[kind] = newest(f"{kind}.created")
        made[kind + " cause"] = [c for t, e, c, i, *_ in lines if e == f"{kind}.created"]
    return made
def lead_status(id_, status, label):
    r = one("lead", id_)
    s = req("PUT", f"/v1/entities/lead/{id_}", {"data": {**r["data"], "status": status}, "version": r["version"]}, who=cookie)[0]
    check(f"{label}: the request's status is set to {status}", s == 200, s)
def booking_status(id_, status, label):
    s, _, b = req("POST", "/v1/commands/appointment.set_status", {"booking": id_, "status": status}, who=cookie)
    check(f"{label}: the booking is set to {status}", s == 200, (s, str(b)[:200]))
def held(marks): return {(k, i): one(k, i)["data"] for k, i in marks}
def as_left(marks, left, label):
    now = held(marks)
    check(f"{label}: the marked and edited records are as the other program left them", now == left, [k[0] for k in left if now[k] != left[k]])
def cause_of(id_): return q("SELECT cause FROM event_log WHERE entity_id = ? AND event LIKE '%.created'", (id_,))[0][0]

if O == "35": site("showcase", "35", "v0.18.35")
else: site()
start(O); g["cookie"] = cookie
info("old side: " + run(PROG[O], "--version").stdout.strip() + "; new: " + run(PROG["52"], "--version").stdout.strip())
first = add(None, None, f"on .{O}")
verify(f"on .{O}, start")

# control: the same program stopped and started again, so that what a start itself writes is known
down(); before = rows(); start(O); g["cookie"] = cookie; down(); after = rows()
info(f"control, .{O} restarted on its own: counts that differ {({t: (before[t], after.get(t)) for t in before if before[t] != after.get(t)})}")
systemctl("start", "karb@site.service"); assert wait_up()
change("52", "first change to .52")
marked = add("search", "social", "on .52")
check("on .52 the marked request and booking say where they came from", marked["lead cause"] == ["from:search"] and marked["booking cause"] == ["from:social"], (marked["lead cause"], marked["booking cause"]))
for word in (f"post.01a2be86-6cd9-7711-8dfb-23ef5c3d43be", f"notice.01a2be86-6cd9-7711-8dfb-23ef5c3d43be"):
    other = add(word, word, f"on .52, a link of the kind {word.split('.')[0]}")
    check(f"a link of the kind {word.split('.')[0]} is stored as from:unknown on both", other["lead cause"] == ["from:unknown"] and other["booking cause"] == ["from:unknown"], (other["lead cause"], other["booking cause"]))
lead_status(first["lead"], "contacted", "on .52"); booking_status(first["booking"], "confirmed", "on .52")
marks = [("lead", marked["lead"]), ("booking", marked["booking"]), ("lead", first["lead"]), ("booking", first["booking"])]
left = held(marks)
verify("on .52, after its writes")

if plant_ == "edit":
    down(); info(f"PLANTED rows: {write('UPDATE leads_lead SET data = json_set(data, ?, ?) WHERE id = ?', ('$.name', 'دیگر', marked['lead']))}")
    systemctl("start", "karb@site.service"); assert wait_up()
change(O, f"back to .{O}", planted=True)
g["cookie"] = cookie
as_left(marks, left, f"on .{O}")
lead_status(marked["lead"], "contacted", f"on .{O}"); booking_status(marked["booking"], "confirmed", f"on .{O}")
booking_status(first["booking"], "attended", f"on .{O}"); lead_status(first["lead"], "won", f"on .{O}")
second = add(None, None, f"on .{O} after .52")
check(f"what .{O} makes after .52 has no from: cause", not any(str(c).startswith("from:") for c in second["lead cause"] + second["booking cause"]), (second["lead cause"], second["booking cause"]))
marks += [("lead", second["lead"]), ("booking", second["booking"])]
left = held(marks)
verify(f"on .{O}, after its writes")

change("52", "second change to .52"); g["cookie"] = cookie
as_left(marks, left, "on .52 again")
check("the marked records still say where they came from", cause_of(marked["lead"]) == "from:search" and cause_of(marked["booking"]) == "from:social", (cause_of(marked["lead"]), cause_of(marked["booking"])))
lead_status(marked["lead"], "won", "on .52 again"); booking_status(marked["booking"], "attended", "on .52 again")
lead_status(second["lead"], "contacted", "on .52 again")
third = add("message", "site", "on .52 again")
check("a new marked request and booking say where they came from", third["lead cause"] == ["from:message"] and third["booking cause"] == ["from:site"], (third["lead cause"], third["booking cause"]))
if plant_ == "chain":
    down()
    for trigger, in q("SELECT name FROM sqlite_master WHERE type = 'trigger' AND tbl_name = 'event_log'"): write(f"DROP TRIGGER {trigger}")   # the plant only
    info(f"PLANTED rows: {write('UPDATE event_log SET cause = ? WHERE entity_id = ? AND event = ?', ('from:social', marked['lead'], 'lead.created'))}")
    systemctl("start", "karb@site.service"); assert wait_up()
verify("end")
end()
