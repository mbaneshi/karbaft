"""2026-12-28-v0.18.52-pages.py TREE OUT OLD NEW [PLANT]: (c) a page read on one program and sent on the other, every
public door, both directions, with and without the word in the link; the code step of a booking across the change;
pages with no word the same on both. OLD (.51), NEW (.52): programs built with mcp. PLANT: reject (a form is sent on
the old program without a field it needs) | page (a page unpublished before the pages are compared)."""
from pathlib import Path
import sys
plant_ = sys.argv[5] if len(sys.argv) > 5 else None
sys.argv = sys.argv[:5]
for part in ("common", "doors"):
    body = Path(__file__).with_name(f"2026-12-28-v0.18.52-{part}.py")
    exec(compile(body.read_text(), str(body), "exec"))

def shape(lines): return sorted(collections.Counter((t, e) for t, e, *_ in lines).items())
site()
start("51")
native = {}
for v in ("51", "52"):
    switch(v, "native"); g["cookie"] = cookie
    for door in DOORS:
        ok_, said, lines = send(load(door, None))
        native[v, door] = (said, shape(lines))
        check(f"read and sent on .{v}: {door} is taken", ok_, (said, shape(lines)))
    ok_, said, lines = send(load("booking", "search")); check(f"read and sent on .{v}, link with a word: booking is taken", ok_, said)

for page_from, sent_on in (("52", "51"), ("51", "52"), ("52", "51")):
    for word in (None, "search", "notice.01a2be86-6cd9-7711-8dfb-23ef5c3d43be"):
        switch(page_from, "read"); g["cookie"] = cookie
        held = [load(door, word) for door in DOORS]
        carried = [h[0] for h in held if "from" in h[2]]
        info(f"read on .{page_from}, word {word and word[:6]}: the forms holding the extra field: {carried}")
        switch(sent_on, "send"); g["cookie"] = cookie
        for loaded in held:
            drop = "name" if plant_ == "reject" and sent_on == "51" and loaded[0] == "contact" else None
            if drop: info("PLANTED: the name left out of one form")
            ok_, said, lines = send(loaded, drop)
            check(f"read on .{page_from}, sent on .{sent_on}, word {word and word[:6]}: {loaded[0]} is taken", ok_, (said, shape(lines)))
            if ok_: check(f"read on .{page_from}, sent on .{sent_on}, word {word and word[:6]}: {loaded[0]} leaves the log lines a form of .{sent_on} leaves", shape(lines) == native[sent_on, loaded[0]][1], (shape(lines), native[sent_on, loaded[0]][1]))
            info(f"  from: causes: {froms(lines)}")

# the code step of a booking: asked for on one program, typed on the other
for first_, second_ in (("52", "51"), ("51", "52")):
    for word in (None, "search"):
        switch(first_, "hold"); g["cookie"] = cookie
        CHOSEN["stop at code"] = True
        ok_, said, lines = send(load("booking", word))
        check(f"held on .{first_}, word {word}: the code is asked for", ok_ and "code step" in CHOSEN, said)
        step = CHOSEN.pop("code step")
        info(f"held on .{first_}: the code form holds the extra field: {'from' in step[1]}; causes {froms(lines)}")
        switch(second_, "code"); g["cookie"] = cookie
        ok_, said, lines = send_code(step)
        check(f"held on .{first_}, code typed on .{second_}, word {word}: the booking is confirmed", ok_, (said, shape(lines)))

# pages: with no word the same on both; with a word only the site's own links and forms differ
def crawl(): return owner.crawl(http, ["/sitemap.xml", "/rss.xml", "/robots.txt", "/products", "/nobat", "/blog", "/contact", "/about", "/cart"], BASE)
def same(where, a, b):
    d = owner.compare(a, b)
    for line in d["lines"][:10]: info("  differs: " + line.replace(str(top), "<folder>")[:300])
    check(f"{where}: {d['pages']} pages and {d['files']} files, the same status, words and markup", not d["lines"], d["status"] + d["text"] or len(d["lines"]))
switch("51", "pages"); old_pages = crawl()
switch("52", "pages")
if plant_ == "page":
    about = next(i for i in must("GET", "/v1/entities/page?limit=50", who=cookie)["items"] if i["data"]["slug"] == "about")
    must("PUT", f"/v1/entities/page/{about['id']}", {"data": {**about["data"], "published": False}, "version": about["version"]}, cookie)
    info("PLANTED rows: one page unpublished")
same("no word in the link, .51 against .52", old_pages, crawl())
def plain(path, v):
    s, _, b = http("GET", path, ip="198.18.9.9")
    return s, b
def stripped(body): return re.sub(r'<input type="hidden" name="from" value="[^"]*">', "", re.sub(r'(\?|&amp;)from=[^"#&]*', "", body))
differ, outside = [], []
for path in [p for p, v in old_pages[0].items() if v[0] == 200 and "?" not in p and not p.endswith((".xml", ".txt"))]:
    s0, b0 = plain(path, "52"); s1, b1 = plain(path + "?from=search", "52")
    if s0 != s1 or owner.normal(stripped(b1)) != owner.normal(b0): differ.append(path)
    outside += [(path, u) for u in re.findall(r'(?:href|src|action)="([^"]*from=[^"]*)"', b1) if not u.startswith("/") or u.startswith(("//", "/admin", "/v1/", "/media/", "/assets/"))]
check("with a word in the link, a page differs from the page without only by the word on links and forms", not differ, differ)
check("and the word is on no address outside the site's pages", not outside, outside[:5])
for path in ("/sitemap.xml", "/rss.xml", "/robots.txt"):
    check(f"{path} is the same with a word in the link", plain(path, "52")[1] == plain(path + "?from=search", "52")[1])
chain("end")
end()
