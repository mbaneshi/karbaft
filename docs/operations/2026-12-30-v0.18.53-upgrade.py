"""2026-12-30-v0.18.53-upgrade.py TREE OUT OLD NEW [PLANT]: somebody upgrades a site in an unusual state: CASE=site
(the module `site` switched off) | country (a stored country that is neither IR nor PT) | plain. The same requests
on OLD, on NEW and on OLD again; records compared row for row. What NEW answers differently is printed; the checks
are that it starts, changes no record, and that the way back answers and holds as before. OLD is .52; with OLDV=35
(and KARB35) v0.18.35. PLANT: record (a record removed behind the programs) | page (a page unpublished)."""
from pathlib import Path
import sys, os
plant_ = sys.argv[5] if len(sys.argv) > 5 else None
sys.argv = sys.argv[:5]
for part in ("common", "doors"):
    body = Path(__file__).with_name(f"2026-12-30-v0.18.53-{part}.py")
    exec(compile(body.read_text(), str(body), "exec"))
O = os.environ.get("OLDV", "52")
CASE = os.environ.get("CASE", "plain")
def records():
    out = {}
    for n, sql in q("SELECT name, sql FROM sqlite_master WHERE type = 'table'"):
        if any(c[1] == "search_key" for c in q(f'PRAGMA table_info("{n}")')) or n in ("settings", "site_modules", "leads_follow_up"):
            out[n] = sorted(map(repr, q(f'SELECT * FROM "{n}"')))
            if CASE == "country" and n == "settings":   # that one row is the start's own, judged by its own check
                out[n] = [r for r in out[n] if not r.startswith("('country'")]
    return out
GETS = ["/", "/about", "/contact", "/blog", "/products", "/nobat", "/cart", "/sitemap.xml", "/robots.txt", "/rss.xml", "/healthz"]
APIS = ["/v1/site/info", "/v1/modules", "/v1/entities/lead?limit=1", "/v1/entities/page?limit=1", "/v1/entities/shop_order?limit=1", "/v1/settings/country", "/v1/settings/site", "/v1/settings/currency", "/v1/wallet"]
def probe():
    """door -> status (and for a few, what was said)."""
    got = {}
    for p in GETS: got["page " + p] = http("GET", p, ip="198.51.100.20")[0]
    for p in APIS:
        s, _, b = req("GET", p, who=cookie)
        got["api " + p] = s if s == 200 else (s, str(b.get("code") if isinstance(b, dict) else b)[:60])
    for door in ("contact", "order", "booking"):
        try:
            ok_, said, _ = send(load(door, None)); got["form " + door] = "taken" if ok_ else ("not taken", said[0])
        except (Exception, SystemExit) as e: got["form " + door] = ("no form", str(e)[:70] if isinstance(e, SystemExit) else type(e).__name__)
    return got
def country_row(): return q("SELECT value FROM settings WHERE \"group\" = 'country'")
def put_country(code="DE"):
    write("INSERT INTO settings (\"group\", value, version) VALUES ('country', ?, 1) ON CONFLICT(\"group\") DO UPDATE SET value = excluded.value", (json.dumps({"code": code, "sms": True}),))
def info_body(): return req("GET", "/v1/site/info", who=cookie)[2]

if O == "35": site("showcase", "35", "v0.18.35")
else: site()
start(O); g["cookie"] = cookie
down()
systemctl("start", "karb@site.service"); assert wait_up()
if CASE == "site":
    s, _, b = req("POST", "/v1/commands/modules.set_enabled", {"module": "site", "enabled": False}, who=cookie)
    info(f"switching the module `site` off on .{O}: {s} {str(b)[:200]}")
info(f"case {CASE}; old: {run(PROG[O], '--version').stdout.strip()}; new: {run(PROG['53'], '--version').stdout.strip()}")
old_probe, old_info = probe(), info_body()
time.sleep(13); down(); before = records(); systemctl("start", "karb@site.service"); assert wait_up()

if CASE == "country":
    put_country()
    info(f"the stored row, written while .{O} runs: {country_row()}")
    with_de = probe()
    info(f"  .{O} with it answers differently at: {sorted(k for k in set(with_de) | set(old_probe) if with_de.get(k) != old_probe.get(k)) or 'no door'}")
    time.sleep(13); down(); before = records(); systemctl("start", "karb@site.service"); assert wait_up()
    put_country()
down()
rc = ctl("upgrade", "site", SOURCE["53"], "v0.18.53-up")
info(f"karb-ctl upgrade to .53 ended {rc}")
check("karb-ctl upgrade to .53 succeeds and the site starts", rc == 0)
if rc != 0:
    info("its log: " + " | ".join(l for l in (top / "serve.log").read_text().replace(str(top), "<folder>").splitlines()[-6:])[-900:])
else:
    down(); point("53")
    if plant_ == "record": info(f"PLANTED rows: {write('DELETE FROM leads_lead WHERE rowid = (SELECT min(rowid) FROM leads_lead)')}")
    after = records()
    changed_ = sorted(t for t in before if before[t] != after.get(t))
    check("the upgrade and first start change no record and no setting", not changed_, changed_)
    systemctl("start", "karb@site.service"); assert wait_up(); cookie = login(); g["cookie"] = cookie
    new_probe, new_info = probe(), info_body()
    for k in sorted(set(old_probe) | set(new_probe)):
        if old_probe.get(k) != new_probe.get(k): info(f"  on .53 differs: {k}: .{O} {old_probe.get(k)} -> .53 {new_probe.get(k)}")
    for l in [l for l in (top / "serve.log").read_text().replace(str(top), "<folder>").splitlines() if "ERROR" in l or "country" in l][-4:]: info("  log: " + l[-240:])
    if isinstance(old_info, dict) and isinstance(new_info, dict):
        info(f"  /v1/site/info fields new on .53: {sorted(set(new_info) - set(old_info))}")
        check("/v1/site/info keeps every field it had, with the same value", all(new_info.get(k) == v for k, v in old_info.items()), [k for k, v in old_info.items() if new_info.get(k) != v])
    if CASE == "country":
        info(f"the stored row after .53 started: {country_row()}")
        check("the start on .53 writes the country again from the config: no stored row is left", not country_row(), country_row())
        put_country()
        de = probe()
        for k in sorted(set(de) | set(new_probe)):
            if de.get(k) != new_probe.get(k): info(f"  written while .53 runs, refused or different: {k}: {new_probe.get(k)} -> {de.get(k)}")
        for l in [l for l in (top / "serve.log").read_text().replace(str(top), "<folder>").splitlines() if "country" in l][-3:]: info("  log: " + l[-200:])
        check("with it stored while .53 runs the site still serves its home page", de.get("page /") == 200, de.get("page /"))
        down(); systemctl("start", "karb@site.service"); assert wait_up(); cookie = login(); g["cookie"] = cookie
        again = probe()
        check("one restart and .53 answers as before", again == new_probe and not country_row(), {k: (new_probe.get(k), again.get(k)) for k in again if again.get(k) != new_probe.get(k)})
    time.sleep(13); down(); on_new = records(); systemctl("start", "karb@site.service"); assert wait_up()

switch(O, "the way back"); g["cookie"] = cookie
if plant_ == "page":
    about = next(i for i in must("GET", "/v1/entities/page?limit=50", who=cookie)["items"] if i["data"]["slug"] == "about")
    must("PUT", f"/v1/entities/page/{about['id']}", {"data": {**about["data"], "published": False}, "version": about["version"]}, cookie)
    info("PLANTED rows: one page unpublished")
if rc == 0:
    down(); back = records(); systemctl("start", "karb@site.service"); assert wait_up()
    lost = sorted(t for t in on_new if set(on_new[t]) - set(back.get(t, [])) and t != "page")
    check("on the way back every record and setting .53 left is still there", not lost, lost)
last = probe()
diff = {k: (old_probe.get(k), last.get(k)) for k in set(old_probe) | set(last) if old_probe.get(k) != last.get(k)}
check(f"after the way back .{O} answers as before the upgrade", not diff, diff)
chain("end", (O, "53") if rc == 0 else (O,))
if CASE == "country":
    down(); cfg.write_text('country = "DE"\n' + cfg.read_text())
    for v in (O, "53"):
        rc_, said = cli(v, "migrate")
        info(f"a config naming country DE: .{v} ends {rc_}: {' '.join(said.replace(str(top), '<folder>').split())[-200:]}")
        check(f"a config naming another country is refused by .{v}, so no site runs with it", rc_ != 0, rc_)
end()
