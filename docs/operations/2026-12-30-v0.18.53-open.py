"""2026-12-30-v0.18.53-open.py TREE OUT OLD NEW [PLANT]: things left open across a change of program, both ways:
a wallet payment asked on one side and settled on the other (a stand-in gateway), a booking held for its code that
runs out on the other side, a follow-up asked on one side and sent on the other (a stand-in SMS service). OLD is
.52; with OLDV=35 (and KARB35) v0.18.35. PLANT: log (a line of the log altered) | paid (a wallet line removed) | row (a follow-up's row removed) |
hold (the hold's time not moved on)."""
from pathlib import Path
import sys, os, datetime
plant_ = sys.argv[5] if len(sys.argv) > 5 else None
sys.argv = sys.argv[:5]
for part in ("common", "doors"):
    body = Path(__file__).with_name(f"2026-12-30-v0.18.53-{part}.py")
    exec(compile(body.read_text(), str(body), "exec"))
O = os.environ.get("OLDV", "52")

def table_like(end_):
    return [n for n, in q("SELECT name FROM sqlite_master WHERE type = 'table'") if n.endswith(end_)]
def wallet():
    """Every row of the wallet's tables, whatever their names."""
    return {n: q(f'SELECT * FROM "{n}" ORDER BY rowid') for n, in q("SELECT name FROM sqlite_master WHERE type = 'table' AND (name LIKE 'wallet%' OR name LIKE 'payment%')")}
def balance():
    s, _, b = req("GET", "/v1/wallet", who=cookie)
    assert s == 200, (s, b)
    return b.get("balance_rial", b)
def ask_payment(amount):
    s, _, b = req("POST", "/v1/wallet/topup", {"amount_rial": amount}, who=cookie)
    check(f"a payment of {amount} is asked", s == 200, (s, str(b)[:200]))
    return max(amounts)
def settle(track, where):
    before = balance()
    s, h, _ = http("GET", f"/pay/callback?trackId={track}&success=1&status=2", ip="198.51.100.7")
    after = balance()
    check(f"{where}: the payment settles, and the balance rises by its amount", after - before == amounts[track], (s, h.get("location"), before, after))
    http("GET", f"/pay/callback?trackId={track}&success=1&status=2", ip="198.51.100.7")
    check(f"{where}: told a second time, the balance does not move", balance() == after, (after, balance()))

def hold(where):
    CHOSEN["stop at code"] = True
    ok_, said, _ = send(load("booking", None))
    check(f"{where}: a time is held and its code asked for", ok_ and "code step" in CHOSEN, said)
    step = CHOSEN.pop("code step")
    return step, q("SELECT entity_id FROM event_log WHERE event = 'booking.created' ORDER BY seq DESC LIMIT 1")[0][0]
def status(booking): return must("GET", f"/v1/entities/booking/{booking}", who=cookie)["data"]["status"]
def due_now(command, key_part="", booking=None):
    """The server stopped, the waiting job of this command made due, and started again."""
    down()
    past = (datetime.datetime.now(datetime.timezone.utc) - datetime.timedelta(minutes=5)).strftime("%Y-%m-%dT%H:%M:%S.000Z")
    n = write("UPDATE job_once SET run_at = ? WHERE status = 'pending' AND command = ? AND key LIKE ?", (past, command, f"%{key_part}%"))
    if booking:   # the hold's own end, which the job reads, moved back too
        for t in table_like("_booking"): write(f"UPDATE \"{t}\" SET data = json_set(data, '$.hold_expires_at', ?) WHERE id = ?", (past, booking))
    systemctl("start", "karb@site.service"); assert wait_up()
    return n
def wait_for(test, seconds=90):
    for _ in range(seconds * 2):
        if test(): return True
        time.sleep(0.5)
    return False
def runs_out(booking, step, where):
    check(f"{where}: the held time is still held", status(booking) == "held", status(booking))
    if plant_ == "hold": info("PLANTED: the hold's time left as it is")
    else: info(f"waiting jobs made due: {due_now('appointment.hold.expire', booking, booking)}")
    gone = wait_for(lambda: status(booking) == "expired", 90 if plant_ != "hold" else 20)
    check(f"{where}: the hold runs out", gone, status(booking))
    ok_, said, _ = send_code(step)
    check(f"{where}: its code no longer confirms it", not ok_, said)

def follow_row(lead): return q("SELECT lead, asked_at, sent_at FROM leads_follow_up WHERE lead = ?", (lead,))
def follow_schema(): return q("SELECT sql FROM sqlite_master WHERE name = 'leads_follow_up'")
def ask_follow_up(where):
    ok_, said, lines = send(load("contact", None))
    check(f"{where}: a request is made", ok_, said)
    lead = q("SELECT entity_id FROM event_log WHERE event = 'lead.created' ORDER BY seq DESC LIMIT 1")[0][0]
    r = must("GET", f"/v1/entities/lead/{lead}", who=cookie)   # the form asks for no tick: the owner notes the consent
    must("PUT", f"/v1/entities/lead/{lead}", {"data": {**r["data"], "consent": True}, "version": r["version"]}, cookie)
    time.sleep(13)   # the job that hands the new request on
    n = due_now("lead.followup.due")
    asked = wait_for(lambda: follow_row(lead))
    check(f"{where}: a day later a follow-up is asked for it", asked, (n, q("SELECT command, status, last_error FROM job_once WHERE command = 'lead.followup.due'")[-2:] if "last_error" in [c[1] for c in q("PRAGMA table_info(job_once)")] else n))
    return lead
STAMP = re.compile(r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(\.\d+)?(\+00:00|Z)\Z")
def send_follow_up(lead, where):
    before = len(sms)
    s, _, b = req("POST", "/v1/commands/lead.followup.send", {"id": lead, "body": "سلام، درخواست شما رسید. فردا تماس می‌گیریم."}, who=cookie)
    check(f"{where}: the follow-up is sent by the owner", s == 200, (s, str(b)[:200]))
    check(f"{where}: one message reaches the stand-in", wait_for(lambda: len(sms) == before + 1, 30), len(sms) - before)
    row = follow_row(lead)
    check(f"{where}: its row says when it was asked and sent", row and row[0][1] and row[0][2] and all(STAMP.match(x) for x in row[0][1:]), row)
    s2 = req("POST", "/v1/commands/lead.followup.send", {"id": lead, "body": "سلام دوباره."}, who=cookie)[0]
    check(f"{where}: a second send is refused", s2 >= 400, s2)

if O == "35": site("showcase", "35", "v0.18.35")
else: site()
start(O); g["cookie"] = cookie
modules_on("leads", "shop", "appointments", "crm")
def quiet_far_off():
    """The quiet hours set away from the hour it is in Tehran, so the send does not depend on when this runs."""
    hour = (datetime.datetime.now(datetime.timezone.utc) + datetime.timedelta(hours=3, minutes=30)).hour
    s, _, b = req("POST", "/v1/commands/crm.outreach.settings_set", {"quiet_from_hour": (hour + 6) % 24, "quiet_to_hour": (hour + 8) % 24, "optout_line": "لغو۱۱"}, who=cookie)
    info(f"quiet hours set: {s} {str(b)[:200] if s != 200 else ''}")
quiet_far_off()
info("old: " + run(PROG[O], "--version").stdout.strip() + "; new: " + run(PROG["53"], "--version").stdout.strip())
schemas = []
for first_, second_ in ((O, "53"), ("53", O)):
    if cookie is None or link.resolve() != PROG[first_]: switch(first_, "ask"); g["cookie"] = cookie
    where = f"asked on .{first_}, finished on .{second_}"
    track = ask_payment(150000)
    step, booking = hold(where)
    lead = ask_follow_up(where)
    schemas.append(follow_schema())
    chain(f"{where}: after asking", (O, "53"))
    open_wallet, open_row = wallet(), follow_row(lead)
    switch(second_, where); g["cookie"] = cookie
    check(f"{where}: the change of program leaves the wallet's rows and the follow-up's row as they were", wallet() == open_wallet and follow_row(lead) == open_row,
          ([k for k, v in wallet().items() if open_wallet.get(k) != v], follow_row(lead)))
    chain(f"{where}: after the change of program", (O, "53"))
    if plant_ == "row": info(f"PLANTED rows: {write('DELETE FROM leads_follow_up WHERE lead = ?', (lead,))}")
    settle(track, where)
    if plant_ == "paid":
        for name, rows_ in wallet().items():
            if rows_ and name.startswith("wallet"):
                for t, in q("SELECT name FROM sqlite_master WHERE type = 'trigger' AND tbl_name = ?", (name,)): write(f'DROP TRIGGER "{t}"')
                info(f"PLANTED rows: {write(f'DELETE FROM \"{name}\" WHERE rowid = (SELECT max(rowid) FROM \"{name}\")')} from {name}")
                break
        check(f"{where}: the balance still holds the payment", balance() >= amounts[track], balance())
    chain(f"{where}: after the payment", (O, "53"))
    send_follow_up(lead, where)
    chain(f"{where}: after the follow-up", (O, "53"))
    runs_out(booking, step, where)
    schemas.append(follow_schema())
    chain(where, (O, "53"))
if plant_ == "log":
    down()
    for trigger, in q("SELECT name FROM sqlite_master WHERE type = 'trigger' AND tbl_name = 'event_log'"): write(f"DROP TRIGGER {trigger}")   # the plant only
    info(f"PLANTED rows: {write('UPDATE event_log SET cause = ? WHERE seq = (SELECT max(seq) FROM event_log)', ('altered',))}")
    systemctl("start", "karb@site.service"); assert wait_up()
    chain("after the plant", (O, "53"))
check("the follow-up table has the same columns on both sides", len({json.dumps(x) for x in schemas}) == 1, schemas)
check("every message went to the stand-in and every payment call to the stand-in gateway", sms and gateway, (len(sms), len(gateway)))
end()
