"""2026-12-28-v0.18.52-stamp-one.py TREE OUT OLD NEW [PLANT]: a database made by .52, stamps put in by hand on records
of three types, the old program started on it: one record edited, one deleted and one made through the dashboard's
API, then .52 again. The stamps are compared exactly, row for row. OLD is .51; with OLDV=35 (and KARB35) v0.18.35.
PLANT: gone (the stamp of a record nobody wrote removed) | kept (the edited record's stamp put back)."""
from pathlib import Path
import sys, os
plant_ = sys.argv[5] if len(sys.argv) > 5 else None
sys.argv = sys.argv[:5]
for part in ("common", "doors"):
    body = Path(__file__).with_name(f"2026-12-28-v0.18.52-{part}.py")
    exec(compile(body.read_text(), str(body), "exec"))
O = os.environ.get("OLDV", "51")
KINDS = ("lead", "shop_product", "post")
def stamps(): return {(k, i): s for k, i, s in q("SELECT kind, id, shape FROM record_shape")}
def same(where, want):
    have = stamps()
    check(f"{where}: the stamps are exactly the {len(want)} expected, each with its own number", have == want,
          {"gone": [k[0] for k in want if k not in have], "extra": [k[0] for k in have if k not in want], "changed": [k[0] for k in want if k in have and have[k] != want[k]]})
def items(kind): return must("GET", f"/v1/entities/{kind}?limit=50", who=cookie)["items"]

seed("showcase", "52"); boot("52"); cookie = login(); g["cookie"] = cookie
modules_on("leads", "shop")
why = seed_shop(); assert why is None, why
g["cookie"] = cookie
info(f"the database is made by {run(PROG['52'], '--version').stdout.strip()}; the old program: {run(PROG[O], '--version').stdout.strip()}")
category = items("shop_category")[0]["id"]
for n in (1, 2, 3):
    ok_, said, _ = send(load("contact", None)); check(f"request {n} is made", ok_, said)
    cmd("shop_product.create", {"data": {"name": f"کالای ساختگی {n}", "slug": f"extra-{n}", "code": f"X{n}", "category": category, "price_rial": 1000, "in_stock": True, "photos": [], "description": "", "attributes": [], "published": True}})
    cmd("post.create", {"data": {"slug": f"one-{n}", "title": f"نوشتهٔ {n}", "published": True, "published_at": "2026-01-01T00:00:00.000Z", "body": "ساختگی"}})
chosen = {kind: [i["id"] for i in items(kind)][:3] for kind in KINDS}
assert all(len(v) == 3 for v in chosen.values()), chosen
down()
want = {}
for n, (kind, id_) in enumerate(((k, i) for k in KINDS for i in chosen[k]), 3):
    write("INSERT INTO record_shape (kind, id, shape) VALUES (?, ?, ?)", (kind, id_, n)); want[kind, id_] = n
same("stamps put in by hand", want)

switch(O, f"start .{O} on it"); g["cookie"] = cookie
same(f"after .{O} started", want)
edited = ("shop_product", chosen["shop_product"][0])
r = must("GET", f"/v1/entities/shop_product/{edited[1]}", who=cookie)
s = req("PUT", f"/v1/entities/shop_product/{edited[1]}", {"data": {**r["data"], "name": "ویرایش‌شده"}, "version": r["version"]}, who=cookie)[0]
check(f".{O}: one record is edited through the dashboard's API", s == 200 and must("GET", f"/v1/entities/shop_product/{edited[1]}", who=cookie)["data"]["name"] == "ویرایش‌شده", s)
del want[edited]
same(f".{O} after the edit", want)
gone = ("post", chosen["post"][0])
r = must("GET", f"/v1/entities/post/{gone[1]}", who=cookie)
s = req("DELETE", f"/v1/entities/post/{gone[1]}?version={r['version']}", who=cookie)[0]
check(f".{O}: one record is deleted", s in (200, 204), s)
del want[gone]
made = cmd("post.create", {"data": {"slug": "made-by-old", "title": "تازه", "published": True, "published_at": "2026-01-01T00:00:00.000Z", "body": "ساختگی"}})
check(f".{O}: one record is made, and has no stamp", made["id"] and ("post", made["id"]) not in stamps())
same(f".{O} after the delete and the new record", want)
if plant_ == "gone":
    k = ("lead", chosen["lead"][1]); info(f"PLANTED rows: {write('DELETE FROM record_shape WHERE kind = ? AND id = ?', k)}")
if plant_ == "kept":
    info(f"PLANTED rows: {write('INSERT INTO record_shape (kind, id, shape) VALUES (?, ?, 4)', edited)}")
down(); chain(f"on .{O}", (O, "52"))

switch("52", "back to .52"); g["cookie"] = cookie
same(".52 again", want)
check(".52 again: the edit, the deletion and the new record are there",
      must("GET", f"/v1/entities/shop_product/{edited[1]}", who=cookie)["data"]["name"] == "ویرایش‌شده" and req("GET", f"/v1/entities/post/{gone[1]}", who=cookie)[0] == 404 and req("GET", f"/v1/entities/post/{made['id']}", who=cookie)[0] == 200)
chain("end", (O, "52"))
end()
