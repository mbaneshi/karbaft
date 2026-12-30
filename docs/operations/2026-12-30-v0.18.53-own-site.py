"""2026-12-30-v0.18.53-own-site.py TREE OUT OLD NEW [PLANT]: the public site pack of sites/karbaft.ir, there and back
(.52, .53, .52) on programs built with production's feature list: pages, records and the request form. No demo data
and nothing from a real site. PLANT: record (a record removed behind the programs) | page (a page unpublished)."""
from pathlib import Path
import sys, os
plant_ = sys.argv[5] if len(sys.argv) > 5 else None
sys.argv = sys.argv[:5]
for part in ("common", "doors"):
    body = Path(__file__).with_name(f"2026-12-30-v0.18.53-{part}.py")
    exec(compile(body.read_text(), str(body), "exec"))
point("52")
for a, inp in ((("migrate",), None), (("user", "add", "--username", "owner", "--role", "admin"), PW + "\n")):
    rc, said = cli("52", *a, inp=inp); assert rc == 0, said[-300:]
packs = top / "site-pack"; packs.mkdir()
subprocess.run(["tar", "-x", "-C", str(packs)], input=subprocess.run(["git", "archive", "HEAD", "sites/karbaft.ir"], cwd=ROOT, capture_output=True, check=True).stdout, check=True)
rc, said = cli("52", "pack", "apply", "--pack", str(packs / "sites" / "karbaft.ir"))
check("the site pack is applied by .52", rc == 0, said.replace(str(top), "<folder>")[-300:])
boot("52"); cookie = login(); g["cookie"] = cookie
def listed(kind): return must("GET", f"/v1/entities/{kind}?limit=100", who=cookie)["items"]
slugs = [i["data"]["slug"] for i in listed("page")]
seeds = ["/sitemap.xml", "/rss.xml", "/robots.txt", "/blog"] + ["/" if s == "home" else "/" + s for s in slugs]
def crawl(): return owner.crawl(http, seeds, BASE)
def records():
    out = {}
    for n, in q("SELECT name FROM sqlite_master WHERE type = 'table'"):
        if any(c[1] == "search_key" for c in q(f'PRAGMA table_info("{n}")')) or n in ("settings", "site_modules"):
            out[n] = sorted(map(repr, q(f'SELECT * FROM "{n}"')))
    return out
def request_form(where):
    ok_, said, _ = send(load("contact", None)); check(f"{where}: the request form is taken", ok_, said)
def compare(where, a, b):
    d = owner.compare(a, b)
    for line in d["lines"][:6]: info("  differs: " + line.replace(str(top), "<folder>")[:200])
    check(f"{where}: {d['pages']} pages and {d['files']} files, the same status, words and markup", d["pages"] > 3 and not d["lines"], len(d["lines"]))
info(f"{len(slugs)} pages in the pack; old: {run(PROG['52'], '--version').stdout.strip()}; new: {run(PROG['53'], '--version').stdout.strip()}")
request_form("on .52")
pages52 = crawl()
for to, label in (("53", "up"), ("52", "back")):
    time.sleep(13); down(); before = records()
    switch(to, label); g["cookie"] = cookie
    down()
    if plant_ == "record" and label == "back": info(f"PLANTED rows: {write('DELETE FROM site_page WHERE rowid = (SELECT max(rowid) FROM site_page)')}")
    after = records()
    check(f"{label}: no record and no setting changed by the change of program", before == after, [t for t in before if before[t] != after.get(t)])
    systemctl("start", "karb@site.service"); assert wait_up()
    if plant_ == "page" and label == "up":
        i = next(x for x in listed("page") if x["data"]["slug"] != "home" and x["data"].get("published"))
        must("PUT", f"/v1/entities/page/{i['id']}", {"data": {**i["data"], "published": False}, "version": i["version"]}, cookie)
        info("PLANTED rows: one page unpublished")
    compare(label, pages52, crawl())
    request_form(label)
    chain(label)
end()
