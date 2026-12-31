#!/usr/bin/env python3
"""A building's money book by use: rent, charges, payments, expenses and what is taken back, on two programs.

    scripts/by-use <old> <new> --features=charges --dashboard=none -- python3 docs/operations/by-use/charges/charges.py

Every answer, and every row of charges_line, charges_expense and charges_run, column by column with its type. All
data is invented. Ids and times are named in the order they are first seen, and every time is looked at for its
shape. Exit 0: no difference, and the rules at the end hold on both.
"""
import concurrent.futures, difflib, json, os, re, sys, time
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "files"))
from files import Side, owner

BOOK = ("charges_line", "charges_expense", "charges_run")


class Book(Side):
    n = 0
    def do(self, name, who=None, **js): return self.ask(name, "POST", f"/v1/commands/charges.{name}", who=self.boss if who is None else who, js=js)
    def rq(self): self.n += 1; return f"request-{self.n:06d}"
    def make(self, kind, **data): return self.ask(kind, "POST", f"/v1/entities/{kind}", who=self.boss, js={"data": data})[1]["id"]
    def book(self, what):
        for t in BOOK:
            cols = [c[1] for c in self.db(f"PRAGMA table_info({t})")]
            rows = self.db(f"SELECT {', '.join(f'typeof({c}), quote({c})' for c in cols)} FROM {t} ORDER BY id")
            self.say(f"[{what}] {t}: {len(rows)} rows of", *cols)
            for r in rows: self.say("   ", " | ".join(f"{a}:{b}" for a, b in zip(r[::2], r[1::2])))
        self.say(f"[{what}] every time has its shape:", self.db(r"SELECT count(*) FROM (SELECT at FROM charges_line UNION ALL SELECT at FROM charges_expense UNION ALL SELECT posted_at FROM charges_run) WHERE at NOT GLOB '20[0-9][0-9]-[0-9][0-9]-[0-9][0-9]T[0-9][0-9]:[0-9][0-9]:[0-9][0-9].[0-9][0-9][0-9]Z'"), "do not; a run's lines of its own moment:", self.db("SELECT count(*), sum(l.at = r.posted_at AND l.by_user = r.posted_by AND l.building_id = r.building_id AND l.month = r.month) FROM charges_line l JOIN charges_run r ON r.id = l.run_id"))
        for r in self.db("SELECT event, command, actor, actor_kind, entity_type, entity_id, before, after, changed FROM event_log WHERE entity_type LIKE 'charges%' AND seq > ? ORDER BY seq", self.read): self.say(f"[{what}] event", r)
        self.read = self.db("SELECT max(seq) FROM event_log")[0][0]
    read = 0
    def shown(self, building, units, *months):
        for m in months: self.do("month.view", building=building, month=m); self.do("expense.list", building=building, month=m)
        for u in units: self.do("unit.account", unit=u)


def walk(s):
    say = lambda t: s.say(f"##### {t}")
    s.boss, s.writer = owner(s, "owner", "admin"), owner(s, "writer", "writer")
    s.ask("on", "POST", "/v1/commands/modules.set_enabled", who=s.boss, js={"module": "charges", "enabled": True})
    say("a building, its units, tenants and leases")
    home, other = s.make("charges_building", title="ساختمان ساختگی", note="کارت به کارت"), s.make("charges_building", title="ساختمان دوم", note="")
    s.do("setup.units", building=home, **{"from": 1, "to": 6}); s.do("setup.units", building=other, **{"from": 1, "to": 2})
    s.do("setup.leases", building=home, rows=[{"unit": str(i), "name": f"مستأجر ساختگی {i}", "phone": f"0912000100{i}", "rent_rial": rent, "from": "2026-01-01", "until": until} for i, rent, until in ((1, 100_000_000, ""), (2, 85_500_001, "2027-06-01"), (3, 0, ""), (4, 999_999_999_999, ""))])
    s.do("setup.leases", building=other, rows=[{"unit": "1", "name": "مستأجر دیگر", "phone": "", "rent_rial": 7, "from": "2026-01-01"}])
    units = [r[0] for r in s.db("SELECT id FROM charges_charges_unit WHERE json_extract(data, '$.building') = ? ORDER BY json_extract(data, '$.label')", home)]
    lease = [s.db("SELECT id, json_extract(data, '$.tenant') FROM charges_charges_lease WHERE json_extract(data, '$.unit') = ?", u) for u in units]; lease = [l[0] for l in lease if l]
    far = s.db("SELECT l.id FROM charges_charges_lease l JOIN charges_charges_unit u ON u.id = json_extract(l.data, '$.unit') WHERE json_extract(u.data, '$.building') = ?", other)[0][0]
    L = [l[0] for l in lease]; s.book("begun")

    say("a month's run")
    post = lambda month, building=home, id=None, **k: s.do("month.post", building=building, month=month, request_id=id or s.rq(), **k)
    s.do("month.preview", building=home, month="1405-08", shared_total_rial=1000)
    first = s.rq(); post("1405-08", id=first, shared_total_rial=1000); post("1405-08", id=first, shared_total_rial=1000); post("1405-09", id=first); post("1405-08", shared_total_rial=5); s.book("one month")
    post("۱۴۰۵-۰۹", per_unit_rial={units[0]: 1, units[2]: 250_000, units[5]: 9}); post("1405-10"); post("1405-7", shared_total_rial=0); post("1405-08", other, shared_total_rial=3)
    for bad in ({"month": "1405-13"}, {"month": "x"}, {"shared_total_rial": -1}, {"shared_total_rial": 1, "per_unit_rial": {}}, {"per_unit_rial": {"nobody": 1}}, {"building": "nobody"}, {"id": "short"}, {"shared_total_rial": 10**17}): post(**{"month": "1405-11", **bad})
    s.book("months")

    say("one more amount, and payments")
    def charge(l=0, rial=1_250_000, title="تعمیر شیر آب", month="1405-09", id=None, **k): return s.do("charge.add", lease=L[l], month=month, amount_rial=rial, title=title, request_id=id or s.rq(), **k)[1].get("line")
    def pay(l=0, rial=50_000_000, id=None, day="2026-12-04", **k): return s.do("payment.record", lease=L[l], amount_rial=rial, paid_on=day, request_id=id or s.rq(), **{"method": "card", **k})[1].get("line")
    a = charge(); charge(1, 1, "۱"); charge(2, 10**9, "  نام مستأجر ساختگی ۳ در شرح  ", "۱۴۰۵-۱۰"); again = s.rq(); charge(3, id=again); charge(3, id=again); charge(3, 2, id=again)
    p = pay(); pay(1, 1, method="cash"); pay(1, 85_500_000, method="transfer", tracking="رهگیری ۹۸۷۶ به نام مستأجر"); pay(2, 3, method="cheque", tracking="  12-34  ", month="1405-08"); again = s.rq(); pay(3, 700, again); pay(3, 700, again); pay(3, 701, again); charge(3, 700, id=again); pay(0, 9, day="2026-03-20"); pay(0, 9, day="2026-03-21")
    for bad in ({"rial": 0}, {"rial": -5}, {"rial": 10**16}, {"rial": 1.5}, {"title": ""}, {"title": "کارت ۶۲۱۹ ۸۶۱۰ ۱۲۳۴ ۵۶۷۸"}, {"title": "ا" * 500}, {"month": "1405-00"}, {"id": "bad id!"}, {"extra": 1}): charge(**bad)
    for bad in ({"rial": 0}, {"day": "2030-01-01"}, {"day": "2026-2-3"}, {"method": "crypto"}, {"tracking": "9" * 16}, {"tracking": "1" * 41}, {"month": "1405-14"}): pay(**bad)
    s.do("payment.record", lease="nobody", amount_rial=1, paid_on="2026-12-04", method="card", request_id=s.rq()); s.do("payment.record", lease=far, amount_rial=7, paid_on="2026-12-04", method="card", request_id=s.rq())
    s.book("amounts and payments")

    say("expenses")
    def spend(rial=3_000_000, title="نظافت راه‌پله", category="cleaning", day="2026-12-05", id=None, building=home): return s.do("expense.add", building=building, category=category, title=title, amount_rial=rial, spent_on=day, request_id=id or s.rq())[1].get("expense")
    e = [spend(rial=n + 1, category=c, title=f"هزینهٔ {c}", day=d) for n, (c, d) in enumerate(zip(("cleaning", "utilities", "lift", "repair", "insurance", "other"), ("2026-12-05", "2026-11-21", "2026-11-22", "2026-03-20", "2026-03-21", "2025-01-01")))]
    again = s.rq(); spend(id=again); spend(id=again); spend(4, id=again); spend(building=other); spend(10**15); spend(10**15 + 1); spend(0); spend(-1); spend(title=""); spend(category="gift"); spend(day="2030-01-01"); spend(building="nobody"); s.book("expenses")

    say("taken back once; a second time refused")
    back = lambda line, reason="اشتباه وارد شد": s.do("line.reverse", line=line, reason=reason)[1].get("line")
    unspend = lambda x, reason="دو بار ثبت شده بود": s.do("expense.reverse", expense=x, reason=reason)[1].get("expense")
    rent, share = s.db("SELECT min(id) FROM charges_line WHERE kind = 'rent'")[0][0], s.db("SELECT min(id) FROM charges_line WHERE kind = 'charge' AND run_id IS NOT NULL")[0][0]
    for line in (a, p, rent, share): r = back(line); back(line, "دوباره"); back(r, "برگشتِ برگشت")
    x = unspend(e[0]); unspend(e[0], "دوباره"); unspend(x, "برگشتِ برگشت")
    for bad in ((10**9,), (-1,), (e[0] + 0, ""), (p, "ا" * 201), (p, "6219861012345678")): back(*bad)
    unspend(10**9); unspend(e[1], ""); unspend(e[1], "ا" * 101); charge(0, 1_250_001, "درستِ همان"); pay(0, 40_000_000); s.book("taken back")
    say("two takings-back at the same moment")
    q, w = pay(1, 123_456, tracking="هم‌زمان"), spend(77, "هم‌زمان", "lift")
    for name, key, id in (("line.reverse", "line", q), ("expense.reverse", "expense", w)):
        for n in (2, 8):
            with concurrent.futures.ThreadPoolExecutor(n) as pool: got = sorted(pool.map(lambda _: s.raw("POST", f"/v1/commands/charges.{name}", json.dumps({key: id, "reason": "هم‌زمان"}).encode(), [("cookie", s.boss), ("content-type", "application/json"), ("sec-fetch-site", "same-origin")])[::2], range(n)))
            s.say(f"{n} times {name} at once:", *(f"{a} {b.decode()}" for a, b in got))
    ids = s.rq()
    with concurrent.futures.ThreadPoolExecutor(8) as pool: got = sorted(pool.map(lambda _: s.raw("POST", "/v1/commands/charges.payment.record", json.dumps({"lease": L[1], "amount_rial": 11, "paid_on": "2026-12-04", "method": "cash", "request_id": ids}).encode(), [("cookie", s.boss), ("content-type", "application/json"), ("sec-fetch-site", "same-origin")])[0], range(8)))
    s.say("one payment sent eight times at once:", got); s.book("at once")

    say("who may")
    for who, name in ((s.writer, "a writer"), ("", "nobody")):
        s.say(name)
        for c, js in (("charge.add", dict(lease=L[0], month="1405-09", amount_rial=1, title="x", request_id=s.rq())), ("payment.record", dict(lease=L[0], amount_rial=1, paid_on="2026-12-04", method="card", request_id=s.rq())), ("line.reverse", dict(line=q, reason="x")), ("expense.reverse", dict(expense=w, reason="x")), ("month.post", dict(building=home, month="1405-12", request_id=s.rq())), ("tenant.erase", dict(tenant=lease[2][1]))): s.do(c, who, **js)
    s.book("who may")

    say("a tenant erased: the amount stays, the words go")
    say_of = lambda: s.db("SELECT id, amount_rial FROM charges_line ORDER BY id")
    was = say_of()
    for l in (0, 2): s.do("tenant.erase", tenant=lease[l][1])
    s.do("tenant.erase", tenant=lease[0][1]); s.do("tenant.erase", tenant="nobody"); s.say("no amount moved:", was == say_of())
    s.book("erased"); r = charge(0, 5, "پس از پاک شدن"); back(r); post("1405-11", shared_total_rial=600); s.book("after the erasing")
    say("two years after the last lease ended")
    old = s.make("charges_unit", label="قدیمی", building=home, active=False); gone, owes = (s.make("charges_tenant", name=f"رفته {n}", phone=f"0912000200{n}") for n in (1, 2))
    o1 = s.make("charges_lease", unit=old, tenant=gone, **{"from": "2022-01-01", "until": "2022-12-31"}, rent_rial=1000); o2 = s.make("charges_lease", unit=old, tenant=owes, **{"from": "2023-01-01", "until": "2023-12-31"}, rent_rial=1000)
    for o, amounts in ((o1, (60, 60)), (o2, (60, 10))): s.do("charge.add", lease=o, month="1401-05", amount_rial=amounts[0], title="به نام رفته", request_id=s.rq()); s.do("payment.record", lease=o, amount_rial=amounts[1], paid_on="2022-08-01", method="cash", tracking="به نام رفته", month="1401-05", request_id=s.rq())
    s.db("UPDATE job_state SET next_due_at = '2026-01-01T00:00:00.000Z' WHERE command = 'charges.retention'")
    for _ in range(90):
        if s.db("SELECT json_extract(data, '$.phone') FROM charges_charges_tenant WHERE id = ?", gone)[0][0] is None: break
        time.sleep(1)
    s.book("two years after")

    say("what is shown")
    s.shown(home, units + [old], "1405-08", "1405-09", "1405-10", "1405-11", "1401-05"); s.shown(other, [], "1405-08")
    s.do("leases.ending", days=365); s.do("reminder.send", lease=L[1]); s.ask("the building goes", "DELETE", f"/v1/entities/charges_unit/{units[1]}", who=s.boss)
    say("the database keeps them")
    for sql in ("UPDATE charges_line SET amount_rial = 1", "DELETE FROM charges_line", "UPDATE charges_expense SET amount_rial = 1", "DELETE FROM charges_expense", "UPDATE charges_run SET month = 'x'", "DELETE FROM charges_run"):
        try: s.db(sql); s.say(sql, "-> done")
        except Exception as x: s.say(sql, "->", x)
    s.book("the end")
    return {"no line taken back twice": s.db("SELECT count(*) FROM (SELECT 1 FROM charges_line WHERE reverses IS NOT NULL GROUP BY reverses HAVING count(*) > 1)")[0][0] == 0,
            "what is taken back is the exact opposite": s.db("SELECT count(*) FROM charges_line r JOIN charges_line o ON o.id = r.reverses WHERE r.amount_rial + o.amount_rial <> 0")[0][0] + s.db("SELECT count(*) FROM charges_expense r JOIN charges_expense o ON o.id = r.reverses WHERE r.amount_rial + o.amount_rial <> 0")[0][0] == 0,
            "a payment lowers, a charge raises": s.db("SELECT count(*) FROM charges_line WHERE (kind = 'payment' AND amount_rial > 0) OR (kind IN ('rent', 'charge') AND amount_rial < 0)")[0][0] == 0,
            "no typed word left on a line written before its tenant was erased": s.db("SELECT count(*) FROM charges_line l JOIN (SELECT entity_id, min(at) AS at FROM event_log WHERE event = 'charges_tenant.erased' GROUP BY entity_id) e ON e.entity_id = l.tenant_id WHERE l.at < e.at AND (l.tracking <> '' OR l.title NOT IN ('پاک‌شده', 'پرداخت', 'اجاره', 'شارژ مشترک'))")[0][0] == 0,
            "the settled one of long ago is blanked, the one who owes is not": [s.db("SELECT count(*) FROM charges_line WHERE tenant_id = ? AND (tracking <> '' OR title = 'به نام رفته')", t)[0][0] for t in (gone, owes)] == [0, 2]}


def main():
    top, sides = Path(os.environ["RECORD"]).parent, [Book("OLD"), Book("NEW")]
    try:
        with concurrent.futures.ThreadPoolExecutor(2) as pool: rules = list(pool.map(walk, sides))
    finally: [(top / f"charges-{s.name.lower()}.log").write_text("\n".join(s.log) + "\n") for s in sides]
    logs = [s.log for s in sides]
    differ = [x for x in difflib.unified_diff(*logs, "old", "new", lineterm="", n=0) if not x.startswith(("---", "+++", "@@"))]
    rows = [[s.db(f"SELECT count(*) FROM {t}")[0][0] for t in BOOK] for s in sides]
    said = f"{sides[0].count} and {sides[1].count} requests, {len(logs[0])} and {len(logs[1])} lines written down, {len(differ)} differ; rows of {', '.join(BOOK)}: {rows[0]} and {rows[1]}"
    print(said)
    for s, r in zip(sides, rules): [print(s.name, "holds" if ok else "DOES NOT HOLD", "|", what) for what, ok in r.items()]
    for x in differ[:40]: print(x[:400])
    with open(os.environ["RECORD"], "a") as f: f.write(said + "\n")
    return 1 if differ or not all(all(r.values()) for r in rules) else 0


if __name__ == "__main__": sys.exit(main())
