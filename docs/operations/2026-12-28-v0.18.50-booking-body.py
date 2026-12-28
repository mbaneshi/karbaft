import base64
import pickle
from zoneinfo import ZoneInfo
OUT.mkdir(parents=True, exist_ok=True)
os.environ["NO_PROXY"] = os.environ["no_proxy"] = "127.0.0.1"
UTC = datetime.timezone.utc
START = datetime.datetime.now(UTC)
TODAY = START.astimezone(ZoneInfo("Asia/Tehran")).date()
def day(n): return (TODAY + datetime.timedelta(days=n)).isoformat()
# today's times move with the clock: starts before this moment are left out of every answer alike
CUT = (START + datetime.timedelta(minutes=75)).strftime("%Y-%m-%dT%H:%M:%SZ")

# --- the site, copies of it, the programs ----------------------------------------------------------
link = lib / "sites" / "site"
BIN = {"old": lib / "versions" / "karb-old-bin", "new": lib / "versions" / "karb-new-bin"}
shutil.copy(OLD, BIN["old"]); shutil.copy(NEW, BIN["new"])
SOURCE = {"old": OLD, "new": NEW}
def point(p):
    if link.is_symlink(): link.unlink()
    link.symlink_to(BIN[p])
def up():
    global cookie
    systemctl("start", "karb@site.service"); assert wait_up(); cookie = login(); assert cookie
def down(): systemctl("stop", "karb@site.service")
def keep(name):
    shutil.rmtree(top / name, True); shutil.copytree(data, top / name, symlinks=True)
def restore(name):
    shutil.rmtree(data); shutil.copytree(top / name, data, symlinks=True)
def hand(sql, args=()):
    k = sqlite3.connect(data / "karb.db"); n = k.execute(sql, args).rowcount; k.commit(); k.close(); return n
def cmd(name, js):
    s, _, b = http("POST", f"/v1/commands/{name}", js, cookie=cookie, ip="198.51.100.9")
    try: return s, json.loads(b) if b else None
    except ValueError: return s, b[:300]
def must(name, js):
    s, b = cmd(name, js)
    assert s in (200, 201), (name, js, s, b)
    return b
def make(kind, d): return must(f"{kind}.create", {"data": d})["id"]

# --- the made-up clinics ---------------------------------------------------------------------------
BIG = [("tehran", "Asia/Tehran", []), ("lisbon", "Europe/Lisbon", ["2027-03-28"]),
       ("santiago", "America/Santiago", ["2027-04-04"]), ("auckland", "Pacific/Auckland", ["2027-04-04"])]
SOLO = [("solo", "", [])]
PLACES = BIG if CLINIC == "big" else SOLO
ALLDAYS = ["sat", "sun", "mon", "tue", "wed", "thu", "fri"]
ids = {}
def rule(who, start, end, days=ALLDAYS, **more):
    for d in days: make("availability_rule", {**who, "weekday": d, "start": start, "end": end, **more})
def seed():
    must("modules.set_enabled", {"module": "appointments", "enabled": True})
    s, _, b = http("GET", "/v1/entities/booking_settings", cookie=cookie)
    have = json.loads(b)["items"]
    v = {"sms_code": True, "min_notice_min": 0, "horizon_days": 120, "max_future_with_code": 50, "max_future_without_code": 50,
         "closed_weekdays": [] if CLINIC == "big" else ["fri"], "owner_alert": "sms"}
    if have:
        must("booking_settings.update", {"id": have[0]["id"], "data": {**have[0]["data"], **v}, "version": have[0]["version"]})
    else:
        make("booking_settings", {"key": "site", **v})
    must("settings.update", {"group": "notify", "version": 0, "value": {"bale_chat_id": None, "sms_phone": "09120000001"}})
    blocks = []
    for name, tz, dst in PLACES:
        p = ids[name] = {"dst": dst, "tz": tz or "Asia/Tehran", "providers": [], "services": {}}
        p["location"] = make("location", {"name": name, "timezone": tz})
        if CLINIC == "solo":
            d = make("provider", {"name": "دکتر نمونه", "location": p["location"]})
            s_ = p["services"]["visit"] = make("service", {"name": "ویزیت", "duration_min": 20, "location": p["location"]})
            make("provider_service", {"provider": d, "service": s_})
            # a second one without the SMS code: the public page offers times only for those on a site with no SMS gateway
            follow = p["services"]["follow-up"] = make("service", {"name": "پیگیری", "duration_min": 15, "location": p["location"], "sms_code": False})
            make("provider_service", {"provider": d, "service": follow})
            rule({"provider": d}, "16:00", "20:00", ["sat", "sun", "mon", "tue", "wed"])
            rule({"provider": d}, "09:00", "12:00", ["thu"])
            p["providers"] = [d]
            continue
        a, b_, c = (make("provider", {"name": f"{name} {i}", "location": p["location"]}) for i in (1, 2, 3))
        p["providers"] = [a, b_, c]
        rule({"provider": a}, "00:00", "06:00"); rule({"provider": a}, "09:00", "13:00")
        rule({"provider": b_}, "09:00", "17:00", ["sat", "sun", "mon", "tue", "wed"])
        rule({"provider": c}, "22:00", "23:55", valid_from=day(3), valid_until=day(100))
        for d_ in dst: rule({"provider": c}, "22:00", "23:55", valid_from=(datetime.date.fromisoformat(d_) - datetime.timedelta(days=3)).isoformat(),
                            valid_until=(datetime.date.fromisoformat(d_) + datetime.timedelta(days=3)).isoformat())
        pool = p["pool"] = make("resource_pool", {"name": f"rooms {name}", "location": p["location"]})
        u1, u2, u3 = (make("resource_unit", {"pool": pool, "label": f"room {i}", "active": i != 3}) for i in (1, 2, 3))
        p["units"] = [u1, u2, u3]
        rule({"unit": u1}, "00:00", "23:55"); rule({"unit": u2}, "00:00", "23:55", ["sun", "mon", "wed"]); rule({"unit": u3}, "00:00", "23:55")
        plain = p["services"]["plain"] = make("service", {"name": f"plain {name}", "duration_min": 30, "location": p["location"], "sms_code": False})
        room = p["services"]["room"] = make("service", {"name": f"room {name}", "duration_min": 45, "location": p["location"],
                                            "buffer_before_min": 10, "buffer_after_min": 5, "start_step_min": 15})
        for d_ in (a, b_, c): make("provider_service", {"provider": d_, "service": plain})
        make("provider_service", {"provider": a, "service": room})
        make("provider_service", {"provider": b_, "service": room, "duration_override_min": 60})
        make("service_requirement", {"service": room, "pool": pool, "quantity": 1})
    for name, tz, dst in PLACES:
        for i, (sv, prov, d_, which) in enumerate(seeded(name)):
            got = find(ids[name]["services"][sv], prov, d_, staff=True)["slots"]
            if len(got) <= which: continue
            must("appointment.book", {"service": ids[name]["services"][sv], **({"provider": prov} if prov != "any" else {}),
                 "start": got[which]["start"], "name": f"بیمار {i}", "mobile": f"0912100{i:04d}", "idempotency_key": f"seed-{name}-{i}", "notify": False})
    make("page", {"slug": "book", "title": "نوبت", "published": True, "doc": {"sections": [{"blocks": [{"id": "b", "type": "booking", "props": {"title": "نوبت"}}]}]}})
def seeded(name):
    p = ids[name]
    if CLINIC == "solo": return [("visit", p["providers"][0], day(n), k) for n, k in ((2, 0), (2, 1), (2, 5), (3, 2), (20, 0))]
    a, b_, c = p["providers"]
    got = [("plain", a, day(2), 0), ("plain", a, day(2), 2), ("room", "any", day(2), 3), ("room", "any", day(2), 3), ("room", b_, day(4), 1),
           ("plain", c, day(5), 0), ("plain", b_, day(7), 4), ("room", a, day(20), 0)]
    for d_ in p["dst"] or ["2027-03-28"]:
        got += [("plain", a, d_, 1), ("plain", a, d_, 4), ("room", a, d_, 6), ("plain", c, d_, 1)]
    return got

# --- what the program answers ----------------------------------------------------------------------
def find(service, provider=None, d=None, page=None, staff=False):
    js = {"service": service, "staff": staff}
    if provider: js["provider"] = provider
    if d: js["day"] = d
    if page is not None: js["page"] = page
    got = must("appointment.find_slots", js)
    got["slots"] = [x for x in got["slots"] if x["start"] >= CUT]
    return got
def days_for(p):
    got = [day(n) for n in range(-1, 16)] + [day(n) for n in (20, 45, 60, 101, 119, 120, 121, 200)]
    for d_ in p["dst"] or (["2027-03-28"] if CLINIC == "big" else []):
        x = datetime.date.fromisoformat(d_)
        got += [(x + datetime.timedelta(days=n)).isoformat() for n in (-2, -1, 0, 1)]
    return sorted(set(got))
def views(places=None):
    """(clinic, service, provider, staff, day, page) -> the whole answer of appointment.find_slots, and the public page."""
    got = {("list",): must("appointment.find_slots", {})}
    for name, tz, dst in PLACES:
        if places and name not in places: continue
        p = ids[name]
        for sv, service in p["services"].items():
            got[(name, sv)] = find(service)
            for n, prov in enumerate(["any", *p["providers"]]):
                who = "any" if prov == "any" else f"provider {n}"
                for staff in (False, True):
                    pages = list(range(0, 9)) if not staff else [0, 1, 6, 7, 14, 260]
                    for page in pages: got[(name, sv, who, staff, None, page)] = find(service, prov, page=page, staff=staff)
                    for d_ in days_for(p):
                        got[(name, sv, who, staff, d_, None)] = find(service, prov, d_, staff=staff)
                    # a chosen day outside the page shown
                    got[(name, sv, who, staff, day(45), 0)] = find(service, prov, day(45), page=0, staff=staff)
                    got[(name, sv, who, staff, day(2), 5)] = find(service, prov, day(2), page=5, staff=staff)
                for d_ in (day(2), day(5), *(dst or [])):
                    s, _, b = http("GET", f"/book?s={service}&p={prov}&d={d_}", ip="198.51.100.77")
                    assert s == 200, (s, b[:200])
                    b = re.sub(r'(nonce="|name="(?:k|_csrf|ts)" value=")[^"]*', r"\1X", b)
                    got[(name, sv, who, "public page", d_, None)] = b if d_ != day(0) else ""
    return got
def differ(a, b):
    return [k for k in set(a) | set(b) if a.get(k) != b.get(k)]
def total_slots(v): return sum(len(x["slots"]) for x in v.values() if isinstance(x, dict) and "slots" in x)
def label_of(k): return " / ".join(str(x) for x in k if x is not None)
def same_views(what, a, b):
    d = differ(a, b)
    check(f"{what}: {len(a)} answers and {total_slots(a)} offered times, the same", not d and total_slots(a) > 0,
          [(label_of(k), str(a.get(k))[:120], str(b.get(k))[:120]) for k in d[:3]])

# --- the rows ---------------------------------------------------------------------------------------
TABLES = ["appointments_booking", "appointments_occupancy", "appointments_hold_code", "appointments_slot_alert", "outbox"]
def rows(masked=True, db=None):
    """Every row as ((column, type, quoted value)) and every field of `data` with its type. Masked by name: the ids of
    rows made during the run and their times."""
    c = sqlite3.connect(f"file:{db or data / 'karb.db'}?mode=ro", uri=True)
    seeded_ids = seed_ids
    TIMES = {"appointments_booking": {"created_at", "updated_at", "data.hold_expires_at"}, "appointments_occupancy": {"expires_at"},
             "appointments_slot_alert": {"sent_at"}, "outbox": {"created_at", "next_at", "sent_at"}}
    IDS = {"appointments_booking": {"id", "data.tracking_code"}, "appointments_occupancy": {"booking_id"}, "appointments_hold_code": {"booking_id", "code_hash"},
           "outbox": {"id"}}
    got = {}
    for t in TABLES:
        cols = [r[1] for r in c.execute(f'PRAGMA table_info("{t}")')]
        out_ = []
        for r in c.execute(f'SELECT {", ".join(f"typeof({chr(34)}{x}{chr(34)}), quote({chr(34)}{x}{chr(34)})" for x in cols)} FROM "{t}"'):
            row = [(x, r[2 * i], r[2 * i + 1]) for i, x in enumerate(cols) if x != "data"]
            if "data" in cols:
                i = cols.index("data")
                raw = r[2 * i + 1][1:-1].replace("''", "'")
                row += [(f"data.{k}", type(v).__name__, json.dumps(v, ensure_ascii=False, sort_keys=True)) for k, v in sorted(json.loads(raw).items())]
            if masked:
                new_row = []
                for x, ty, v in row:
                    if v not in ("NULL", "null"):
                        if x in TIMES.get(t, ()): v = re.sub(r"\d", "9", v)
                        elif x in IDS.get(t, ()) and v.strip("'\"") not in seeded_ids: v = re.sub(r"[0-9A-Za-z]", "x", v)
                        elif t == "outbox" and x == "body": v = re.sub(r"https?://\S+", "<link>", v)
                        if x in ("search_key", "body"):   # the random tracking code, where a row made in the run repeats it
                            v = re.sub(r"(?i)n-\d{4}-\d{5}", lambda m: m[0] if m[0].upper() in seeded_ids else "n-9999-99999", v)
                    new_row.append((x, ty, v))
                row = new_row
            out_.append(tuple(row))
        got[t] = sorted(out_)
    c.close()
    return got
def same_rows(what, a, b):
    for t in TABLES:
        x, y = a[t], b[t]
        check(f"{what}: {t}, {len(x)} row(s), column by column with types", x == y, (len(x), len(y), [r for r in x if r not in y][:1], [r for r in y if r not in x][:1]))

# --- holds ------------------------------------------------------------------------------------------
def token(service, provider, d, k):
    got = find(service, provider, d)["slots"]
    return got[k] if len(got) > k else None
def hold(tok, mobile, key):
    s, b = cmd("appointment.hold", {"token": tok, "name": "مراجع", "mobile": mobile, "idempotency_key": key})
    if s == 200: return (200, b["status"], b.get("code") is not None)
    return (s, json.dumps(b.get("codes") if isinstance(b, dict) else b, sort_keys=True))
def busy_day(): return next(day(n) for n in range(2, 12) if TODAY.fromordinal(TODAY.toordinal() + n).weekday() in (6, 0, 2))
def whom(name): return "any" if CLINIC == "big" else ids[name]["providers"][0]
def holds(results):
    """The same holds by either program; what each answered and how the offered times changed."""
    mob = iter(f"09123{n:06d}" for n in range(1, 60))
    for name, tz, dst in PLACES:
        p = ids[name]
        if name not in ("tehran", "lisbon", "solo"): continue
        sv = p["services"]["visit" if CLINIC == "solo" else "room"]
        d_ = day(9) if CLINIC == "solo" else busy_day()
        t = token(sv, whom(name), d_, 8 if CLINIC == "big" else 2)
        assert t, (name, d_)
        offered = lambda who: t["start"] in [x["start"] for x in find(sv, who, d_)["slots"]]
        first = whom(name)
        tries = []
        for n in range(4):
            got = hold(t["token"], next(mob), f"{name}-{n}")
            tries.append((got, offered(first), [offered(x) for x in p["providers"]]))
        results[(name, "holds of one time", d_, t["start"])] = tries
        check(f"{name}: a held time leaves the offer, and further holds of it are refused once nobody or no room is left",
              tries[0][0][0] == 200 and tries[0][0][1] == "held" and tries[-1][0][0] != 200 and tries[-1][1] is False, tries)
        results[(name, "replay")] = hold(t["token"], "09123000001", f"{name}-0")
    return results
def lapse():
    past = "2020-01-01T00:00:00.000Z"
    a = hand("UPDATE appointments_booking SET data = json_set(data, '$.hold_expires_at', ?) WHERE json_extract(data, '$.status') = 'held'", (past,))
    b = hand("UPDATE appointments_occupancy SET expires_at = ? WHERE expires_at IS NOT NULL", (past,))
    return a, b

# --- the run ----------------------------------------------------------------------------------------
info(f"old {run(OLD, '--version').stdout.strip()}, new {run(NEW, '--version').stdout.strip()}, clinic {CLINIC}, today {TODAY}")
point("old")
assert run(OLD, "migrate", "--config", str(cfg)).returncode == 0
assert run(OLD, "user", "add", "--username", "owner", "--role", "admin", "--config", str(cfg), inp=PW + "\n").returncode == 0
up()
seed()
down()
keep("seed")
seed_ids = {r[0] for r in q("SELECT id FROM appointments_booking")}
seed_ids |= {r[0] for r in q("SELECT json_extract(data, '$.tracking_code') FROM appointments_booking")}
info(f"seeded bookings: {len(q('SELECT id FROM appointments_booking'))}, occupied cells: {len(q('SELECT 1 FROM appointments_occupancy'))}")
NEAR = ["tehran", "lisbon"] if CLINIC == "big" else None

got = {}
for p in ("old", "new"):
    print(f"== the {p} program on a copy of the site", flush=True)
    restore("seed"); point(p); up()
    v = got[p] = {}
    v["start"] = views()
    buttons = sum(x.count('name="token"') for x in v["start"].values() if isinstance(x, str))
    check(f"{p}: the public booking page offers times ({buttons} buttons on the pages compared)", buttons > 0)
    v["holds"] = holds({})
    v["held"] = views(NEAR)
    v["held rows"] = rows()
    down(); info(f"{p}: lapsed by hand (bookings, cells): {lapse()}"); up()
    v["lapsed"] = views(NEAR)
    again = {}
    for key, tries in v["holds"].items():
        if key[1] != "holds of one time": continue
        name, _, d_, start = key
        sv = ids[name]["services"]["visit" if CLINIC == "solo" else "room"]
        t = next((x for x in find(sv, whom(name), d_)["slots"] if x["start"] == start), None)
        again[name] = hold(t["token"], "09129999999" if name != "lisbon" else "09129999998", f"again-{name}") if t else "not offered"
    check(f"{p}: after a hold lapses the time is offered again and can be held", again and all(x[0] == 200 for x in again.values()), again)
    v["again"] = again
    v["again rows"] = rows()
    # moves and cancellations of seeded bookings
    moved = []
    for bid, start, service, version in q("SELECT id, json_extract(data, '$.start_at'), json_extract(data, '$.service'), version FROM appointments_booking "
                                          "WHERE json_extract(data, '$.status') = 'booked' ORDER BY json_extract(data, '$.idempotency_key') LIMIT 4"):
        if len(moved) < 2:
            later = find(service, "any" if CLINIC == "big" else ids["solo"]["providers"][0], day(12), staff=True)["slots"]
            s, b = cmd("appointment.reschedule", {"booking": bid, "start": later[len(moved) * 3]["start"], "idempotency_key": f"move-{len(moved)}"})
            moved.append(("moved", s))
        else:
            s, b = cmd("appointment.set_status", {"booking": bid, "status": "cancelled", "version": version})
            if s != 200: s, b = cmd("appointment.set_status", {"id": bid, "status": "cancelled", "version": version})
            moved.append(("cancelled", s, "" if s == 200 else str(b)[:200]))
    info(f"{p}: moves and cancellations: {moved}")
    check(f"{p}: two bookings moved and two cancelled", [x[1] for x in moved] == [200] * 4, moved)
    # staff bookings made by this program (a room is picked where the service needs one)
    booked = []
    for name in (NEAR or ["solo"]):
        service = ids[name]["services"]["visit" if CLINIC == "solo" else "room"]
        t = find(service, whom(name), day(12), staff=True)["slots"][5]
        s, b = cmd("appointment.book", {"service": service, **({} if CLINIC == "big" else {"provider": whom(name)}), "start": t["start"],
                                        "name": "حضوری", "mobile": "09127777777", "idempotency_key": f"desk-{name}", "notify": False})
        booked.append(s)
    check(f"{p}: staff bookings are made", booked and set(booked) == {200}, (booked, b))
    v["moved"] = views(NEAR)
    # closures and extra openings
    for name, tz, dst in PLACES:
        pl = ids[name]
        def over(kind, a, b, **more): make("availability_override", {"location": pl["location"], "kind": kind, "from": a, "until": b, **more})
        first = pl["providers"][0]
        over("closed", day(5), day(6))                               # the whole clinic
        over("closed", day(8), day(8), provider=first)               # one doctor
        over("open", day(10), day(10), provider=pl["providers"][-1], start="14:00", end="20:00")  # an extra opening
        if "units" in pl:
            over("closed", day(9), day(9), unit=pl["units"][0])      # one room
        for d_ in dst: over("closed", d_, d_, provider=pl["providers"][1])
    v["overrides"] = views()
    any_ = whom(PLACES[0][0])
    some = ids[PLACES[0][0]]; sv0 = list(some["services"].values())[0]
    check(f"{p}: a day the clinic is closed offers nothing, the day after does",
          find(sv0, any_, day(5))["slots"] == [] and find(sv0, any_, day(7))["slots"] + find(sv0, any_, day(12))["slots"] != [], None)
    # a whole first page closed: the answer has to look past it
    last = ids["lisbon" if CLINIC == "big" else "solo"]
    make("availability_override", {"location": last["location"], "kind": "closed", "from": day(-1), "until": day(20)})
    v["first page closed"] = views(["lisbon"] if CLINIC == "big" else None)
    sv1 = list(last["services"].values())[0]
    any_ = whom("lisbon" if CLINIC == "big" else "solo")
    page0 = find(sv1, any_, page=0)
    check(f"{p}: with the first page closed, its days are not free and the clinic still says there are times later",
          not any(x["free"] for x in page0["days"]) and page0["empty_note"] is False, page0)
    make("availability_override", {"location": last["location"], "kind": "closed", "from": day(21), "until": day(365)})
    page0 = find(sv1, any_, page=0)
    check(f"{p}: closed to the end of the horizon, it says there is nothing", page0["empty_note"] is True, page0)
    v["all closed"] = page0
    # the owner's "free times are running short" alert counts with the changed code
    restore_alert = q("SELECT id, data, version FROM appointments_booking_settings")[0]
    must("booking_settings.update", {"id": restore_alert[0], "version": restore_alert[2],
         "data": {**json.loads(restore_alert[1]), "low_slots_alert": True, "low_slots_threshold": 500, "low_slots_days": 7 if CLINIC == "big" else 30}})
    hand("DELETE FROM appointments_availability_override WHERE json_extract(data, '$.until') IN (?, ?)", (day(20), day(365)))
    s, b = cmd("appointment.low_slots", {})
    text = q("SELECT body FROM outbox WHERE body LIKE '%' AND recipient LIKE '%9120000001' ORDER BY created_at DESC, id DESC LIMIT 1")
    info(f"{p}: low_slots answered {s} {b}; the last text to the owner: {text}")
    check(f"{p}: the low-times alert is queued once", s == 200 and b.get("slot_alerts") == 1 and len(q("SELECT day FROM appointments_slot_alert")) == 1, (s, b))
    v["alert"] = (s, b, text)
    v["end rows"] = rows()
    check(f"{p}: audit verify", audit(SOURCE[p])[0] == 0, audit(SOURCE[p]))
    down(); keep(f"after-{p}")

print("== the old program against the new program", flush=True)
o, n = got["old"], got["new"]
for k, words in (("start", "free hours at the start"), ("held", "with times held"), ("lapsed", "with the holds lapsed"), ("moved", "after moves and cancellations"),
                 ("overrides", "with closures and an extra opening"), ("first page closed", "with the first page closed")):
    same_views(words, o[k], n[k])
    if k != "start" and k != "first page closed":
        prev = {"held": "start", "lapsed": "held", "moved": "lapsed", "overrides": "moved"}[k]
        changed_ = [x for x in o[k] if o[k][x] != o[prev].get(x)]
        check(f"{words}: the state did change the answers ({len(changed_)} differ from the state before)", bool(changed_))
check("the holds were answered the same, one by one", o["holds"] == n["holds"] and o["again"] == n["again"], (o["holds"], n["holds"]))
check("closed to the end: the same answer", o["all closed"] == n["all closed"])
check("the low-times alert: the same answer and the same text", o["alert"] == n["alert"], (o["alert"], n["alert"]))
for k in ("held rows", "again rows", "end rows"): same_rows(k, o[k], n[k])

# offered times per day across the clock change, for the record
for name, tz, dst in PLACES:
    p_ = ids[name]
    for d_ in dst or (["2027-03-28"] if CLINIC == "big" else []):
        x = datetime.date.fromisoformat(d_)
        line = []
        for k_ in (-2, -1, 0, 1):
            dd = (x + datetime.timedelta(days=k_)).isoformat()
            line.append((dd, [len(o["start"][(name, "plain", f"provider {i}", True, dd, None)]["slots"]) for i in (1, 3)]))
        info(f"clock change, {p_['tz']}: offered starts of providers 1 and 3 (plain, staff) per day {line}")
info("offered today and on day 2: " + str([total_slots({k: v_ for k, v_ in o['start'].items() if len(k) > 4 and k[4] == d_}) for d_ in (day(0), day(2))]))

# planted differences: the new program on a copy with one change
def planted(what, sql):
    restore("seed"); point("new")
    n_ = hand(sql)
    up(); v_ = views(NEAR); down()
    d = differ(o["start"] if NEAR is None else {k: o["start"][k] for k in v_ if k in o["start"]}, v_)
    check(f"plant: {what} ({n_} row) is seen ({len(d)} answers differ)", n_ >= 1 and len(d) > 0)
planted("the taken cells of one booking removed", "DELETE FROM appointments_occupancy WHERE booking_id = (SELECT o.booking_id FROM appointments_occupancy o JOIN appointments_booking b ON b.id = o.booking_id "
        f"WHERE json_extract(b.data, '$.location') = '{ids[PLACES[0][0]]['location']}' ORDER BY o.cell_start LIMIT 1)")
planted("one working hour shortened", "UPDATE appointments_availability_rule SET data = json_set(data, '$.start', '09:30') WHERE rowid = (SELECT min(rowid) FROM appointments_availability_rule WHERE json_extract(data, '$.start') IN ('09:00', '16:00'))")
restore("seed"); point("new"); up()
open_day = next(day(n) for n in range(3, 10) if datetime.date.fromisoformat(day(n)).weekday() != 4)   # not a Friday: the small clinic is shut then
make("availability_override", {"location": ids[PLACES[0][0]]["location"], "kind": "closed", "from": open_day, "until": open_day})
v_ = views(NEAR); down()
d = [k for k in v_ if o["start"].get(k) != v_[k]]
check(f"plant: one day's closure added is seen ({len(d)} answers differ)", len(d) > 0)
bad = dict(n["end rows"]); bad["appointments_occupancy"] = bad["appointments_occupancy"][1:]
check("plant: a row taken out of the compared rows is seen", bad != o["end rows"])

def carried(frm, to, tag):
    what = {"old": "update", "new": "way back"}[frm]
    print(f"== {what}: the {frm} program's bookings, read by the {frm} program and by the {to} one after karb-ctl upgrade", flush=True)
    restore(f"after-{frm}"); point(frm); up(); a = views(); ra = rows(False); down()
    restore(f"after-{frm}"); point(frm)
    assert ctl("upgrade", "site", SOURCE[to], tag) == 0
    down(); up()
    b = views()
    same_views(f"{what}: the other program's holds, moves and closures", a, b)
    rb = rows(False)
    for t in ("appointments_booking", "appointments_occupancy", "appointments_hold_code", "appointments_slot_alert"):
        check(f"{what}: {t} rows untouched by the change of program", ra[t] == rb[t], (len(ra[t]), len(rb[t])))
    # a time the other program booked is refused
    row = q("SELECT json_extract(data, '$.service'), json_extract(data, '$.provider'), json_extract(data, '$.start_at') FROM appointments_booking "
            "WHERE json_extract(data, '$.status') = 'booked' AND json_extract(data, '$.start_at') > ? ORDER BY json_extract(data, '$.start_at') LIMIT 1", (CUT,))[0]
    tok = base64.urlsafe_b64encode(f"{row[0]}|{row[1]}|{row[2][:19]}Z".encode()).decode().rstrip("=")
    s, b_ = cmd("appointment.hold", {"token": tok, "name": "مراجع", "mobile": "09128888888", "idempotency_key": f"over-{tag}"})
    check(f"{what}: a time the {frm} program booked cannot be held on the {to} one", s != 200 and "slot" in json.dumps(b_), (s, b_))
    check(f"{what}: audit verify", audit(SOURCE[to])[0] == 0, audit(SOURCE[to]))
    down()
carried("old", "new", "up")
carried("new", "old", "back")
(OUT / f"{CLINIC}.pickle").write_bytes(pickle.dumps(got))
info(f"checks: {counts}")
sys.exit(1 if counts["FAIL"] else 0)
