"""2026-12-28-v0.18.50-expiry.py TREE OUT OLD NEW - CASE (old|new|control): a bought feature and a wallet hold run out while the site RUNS; only the
site's own jobs can end them. control: the new program with those two jobs paused must end nothing in the same time."""
import sys
from pathlib import Path
case = sys.argv.pop(); src = Path(sys.argv[1]) / "docs/operations/2026-12-28-v0.18.50-sold-features.py"
text = src.read_text(); text = text[:text.index('print("== the same actions')]
exec(compile(text, str(src), "exec"), globals())
who = "old" if case == "old" else "new"
rewind(seeded)
if who == "new":  # the site comes from the old program by karb-ctl, as on a host
    point("old"); start(); assert ctl("upgrade", "site", NEW, "new") == 0; cookie = login()
else: point("old"); start()
assert cli(who, "wallet", "topup", str(TOPUP), "--ref", "t1")[0] == 0
s, b = buy(); assert s == 200, b
time.sleep(3); assert ask("GET", "/products")[0] == 200
def live(*sql):
    k = sqlite3.connect(data / "karb.db", timeout=20)
    for x in sql: assert k.execute(x).rowcount >= 1, x
    k.commit(); k.close()
TWO = "command IN ('entitlement.expire','wallet.hold.sweep')"
seq = q("SELECT max(seq) FROM event_log")[0][0]
live("UPDATE site_entitlement SET starts_at='2020-01-01T00:00:00.000Z', expires_at='2020-02-01T00:00:00.000Z' WHERE feature='module:shop'",
     "INSERT INTO wallet_hold (at, amount_rial, capability, ref, state, expires_at) VALUES ('2020-01-01T00:00:00.000Z', 100, 'ai', 'stale', 'open', '2020-01-01T01:00:00.000Z')",
     "UPDATE wallet SET held_rial = held_rial + 100",
     f"UPDATE job_state SET next_due_at='2020-01-01T00:00:00.000Z', last_outcome=NULL, last_finished_at=NULL, paused={int(case == 'control')} WHERE {TWO}")
t = time.time()
while time.time() - t < 75:
    if q(f"SELECT count(*) FROM job_state WHERE {TWO} AND last_finished_at IS NOT NULL")[0][0] == 2: time.sleep(2); break
    time.sleep(1)
got = {"jobs": q(f"SELECT command, last_outcome, failures FROM job_state WHERE {TWO} ORDER BY 1"),
       "ended": q("SELECT ended_at IS NOT NULL FROM site_entitlement WHERE feature='module:shop' AND source='purchase'"),
       "module": q("SELECT enabled FROM site_modules WHERE module='shop'"),
       "hold": q("SELECT state FROM wallet_hold WHERE ref='stale'"), "held": q("SELECT held_rial FROM wallet"),
       "events": [tuple(map(str, r)) for r in q("SELECT event, command, actor_kind FROM event_log WHERE seq > ? AND (event LIKE 'entitlement%' OR event LIKE 'wallet%') ORDER BY seq", (seq,))],
       "page": http("GET", "/products")[0]}
info(f"{case} after {int(time.time() - t)} s: {got}")
if case == "control":
    check("control: with the two jobs paused nothing was ended or released", got["ended"] == [(0,)] and got["hold"] == [("open",)] and got["held"] == [(100,)] and not got["events"], got)
else:
    check(f"{case}: both jobs ended ok", [x[1:] for x in got["jobs"]] == [("ok", 0)] * 2, got["jobs"])
    check(f"{case}: the job ended the feature: row ended, shop off, page gone", got["ended"] == [(1,)] and got["module"] == [(0,)] and got["page"] == 404, got)
    check(f"{case}: the job released the stale hold", got["hold"] == [("released",)] and got["held"] == [(0,)], got)
    check(f"{case}: the ending is recorded as the job's own", ("entitlement.ended", "entitlement.expire", "system") in got["events"], got["events"])
print(f"TOTAL {counts}"); sys.exit(1 if counts["FAIL"] else 0)
