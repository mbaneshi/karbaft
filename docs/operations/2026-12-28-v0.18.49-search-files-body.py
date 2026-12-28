import copy, pickle, re, subprocess
OUT.mkdir(parents=True, exist_ok=True)
os.environ["NO_PROXY"] = os.environ["no_proxy"] = "127.0.0.1"
def theirs(path): return subprocess.run(["git", "show", path], cwd=ROOT, capture_output=True, check=True).stdout
PACKS = "395f6765a:scripts/there-and-back-packs/bilingual-fa-en/"

# --- the made-up site: the bilingual pack, plus the shop rows of packs/mobile-shop, plus what is to be hidden
pack = json.loads(theirs(PACKS + "pack.json"))
rows_t = json.loads(theirs(PACKS + "translations.json"))
shop = json.loads((ROOT / "packs/mobile-shop/pack.json").read_text())
pack["modules"] = sorted(set(pack["modules"]) | {"shop"})
demo = json.loads((ROOT / "packs/mobile-shop/demo.json").read_text())
model = next(x for x in demo["seed"] if x["type"] == "shop_product")
def product(slug, published=True):
    d = copy.deepcopy(model["data"])
    d.update(slug=slug, code=slug.upper(), published=published)
    if "variants" in d: d["variants"] = [{**v, "code": slug.upper() + str(i)} if "code" in v else v for i, v in enumerate(d["variants"])]
    return {"type": "shop_product", "key": slug, "data": d}
pack["seed"] = pack.get("seed", []) + shop["seed"] + [product("kala-ashkar"), product("kala-nahan"), product("kala-draft", False)]
def page(slug, title, published=True):
    return {"slug": slug, "title": title, "published": published,
            "doc": {"sections": [{"blocks": [{"id": "t", "type": "text", "props": {"markdown": f"متن {title}"}}]}]}}
pack["pages"] += [page("maxfi", "صفحهٔ مخفی"), page("pishnevis", "صفحهٔ پیش‌نویس", published=False), page("team", "گروه & <ما>")]
for slug, title in (("maxfi", "Hidden in search"), ("pishnevis", "A draft"), ("team", "Team & <us>")):
    rows_t.append({"target": f"page:{slug}", "lang": "en", "published": slug != "pishnevis",
                   "fields": {"title": title, "block:t/markdown": f"Text of {title}"}})
def post(slug, title, published=True, at=None, body="سطر نخست & <b> \"نقل\".\n\nبند دوم."):
    p = {"slug": slug, "title": title, "body": body, "published": published}
    if at: p["published_at"] = at
    return p
pack["posts"] += [post("ashkar", "آشکار & <تازه>", at="2026-12-01"), post("nahan", "نوشتهٔ پنهان از جستجو", at="2026-12-02"),
                  post("pishnevis-post", "پیش‌نویس", published=False), post("ayande", "آینده", at="2099-01-01")]
pack["posts_in"]["en"] += [post("visible-en", "Visible & <new>", body="First line & <b>.\n\nMore."),
                           post("hidden-en", "Hidden from search", body="x"), post("draft-en", "Draft", published=False, body="x")]
own = top / "searchpack"
own.mkdir()
if (ROOT / "packs/mobile-shop/media").is_dir(): shutil.copytree(ROOT / "packs/mobile-shop/media", own / "media")
(own / "pack.json").write_text(json.dumps(pack, ensure_ascii=False))
(own / "translations.json").write_text(json.dumps(rows_t, ensure_ascii=False))
# the addresses the owner marks "not in search"; one spelled with a capital and a closing slash
NOINDEX = ["/products/kala-nahan", "/Maxfi/", "/en/maxfi", "/blog/nahan", "/en/blog/hidden-en"]

def use(base):
    """The site's config with this base address."""
    text = f'data_dir = "{data}"\nbind = "127.0.0.1:{PORT}"\nbase_url = "{base}"\ntrust_proxy = true\n'
    cfg.write_text(text)
def restart():
    systemctl("stop", "karb@site.service"); systemctl("start", "karb@site.service")
    assert wait_up(), (top / "serve.log").read_text()[-2000:]
def raw(path, headers=None):
    req = urllib.request.Request(f"http://127.0.0.1:{at_port[0]}{path}", headers=headers or {})
    try: r = opener.open(req, timeout=30)
    except urllib.error.HTTPError as e: r = e
    with r:
        h = sorted((k.lower(), v) for k, v in r.headers.items() if k.lower() not in ("date", "x-request-id"))
        return r.status, h, r.read()
at_port = [PORT]
PATHS = ["/robots.txt", "/sitemap.xml", "/rss.xml", "/en/robots.txt", "/en/sitemap.xml", "/en/rss.xml", "/sub/robots.txt",
         "/sub/sitemap.xml", "/sub/rss.xml"]
def fetch():
    got = {}
    for p in PATHS:
        got[p] = raw(p)
        tag = dict(got[p][1]).get("etag")
        if tag: got[p + " if-none-match"] = raw(p, {"If-None-Match": tag})
    return got
ROOT_BASE = f"http://127.0.0.1:{PORT}/"
BASES = {"root": ROOT_BASE, "sub-folder": ROOT_BASE + "sub/", "sub-folder, no closing slash": ROOT_BASE + "sub",
         "two folders": ROOT_BASE + "a/b/"}

def serve_all(step):
    """state -> path -> (status, headers, body)."""
    got = {}
    for name, base in BASES.items():
        use(base if not (PLANT == "base" and step == "new" and name == "sub-folder") else ROOT_BASE + "sub2/"); restart()
        got[name] = fetch()
    use(BASES["sub-folder"]); restart()
    def switch(module, enabled):
        s, _, b = http("POST", "/v1/commands/modules.set_enabled", {"module": module, "enabled": enabled}, cookie=cookie, ip="198.51.100.9")
        assert s == 200, (s, b)
    switch("seo", False); restart(); got["sub-folder, seo switched off"] = fetch(); switch("seo", True)
    # a public sample of the same site (a copy): nothing to index
    sample = top / f"sample-{step}"; shutil.copytree(data, sample)
    sc = top / f"sample-{step}.toml"; port = free_port()
    sc.write_text(f'data_dir = "{sample}"\nbind = "127.0.0.1:{port}"\nbase_url = "{BASES["sub-folder"]}"\ntrust_proxy = true\n')
    program = lib / "sites" / "site"
    r = run(program, "pack", "apply", "--config", str(sc), "--pack", str(own), "--demo", "--public-sample")
    assert r.returncode == 0, r.stderr[-600:]
    log = open(top / "sample.log", "a")
    p = subprocess.Popen([program, "serve", "--config", str(sc)], stdout=log, stderr=log)
    at_port[0] = port
    try:
        for _ in range(200):
            try:
                if raw("/healthz")[0] == 200: break
            except OSError: time.sleep(0.25)
        got["public sample"] = fetch()
    finally:
        p.terminate(); p.wait(30); log.close(); at_port[0] = PORT
    return got

info(f"old {run(OLD, '--version').stdout.strip()}, new {run(NEW, '--version').stdout.strip()}, plant {PLANT or 'none'}")
shutil.copy(OLD, lib / "versions" / "karb-old-bin")
(lib / "sites" / "site").symlink_to(lib / "versions" / "karb-old-bin")
assert run(OLD, "migrate", "--config", str(cfg)).returncode == 0
assert run(OLD, "user", "add", "--username", "owner", "--role", "admin", "--config", str(cfg), inp=PW + "\n").returncode == 0
r = run(OLD, "pack", "apply", "--config", str(cfg), "--pack", str(own)); assert r.returncode == 0, r.stderr[-900:]
r = run(OLD, "translations", "import", "--config", str(cfg), "--file", str(own / "translations.json")); assert r.returncode == 0, (r.stdout + r.stderr)[-900:]
systemctl("start", "karb@site.service"); assert wait_up(); cookie = login()
def must(name, js):
    s, _, b = http("POST", f"/v1/commands/{name}", js, cookie=cookie, ip="198.51.100.9")
    assert s in (200, 201), (name, s, b)
must("modules.set_enabled", {"module": "seo", "enabled": True})
for a in NOINDEX: must("seo_meta.create", {"data": {"address": a, "noindex": True}})
restart()

print("== the old program", flush=True)
old_ = serve_all("old")
print("== the new program (after karb-ctl upgrade)", flush=True)
use(BASES["sub-folder"]); restart()
assert ctl("upgrade", "site", NEW, "new") == 0
if PLANT == "hidden":
    systemctl("stop", "karb@site.service")
    k = sqlite3.connect(data / "karb.db"); assert k.execute("DELETE FROM seo_seo_meta WHERE json_extract(data, '$.address') = '/blog/nahan'").rowcount == 1; k.commit(); k.close()
    info("PLANTED hidden: one address no longer marked")
new_ = serve_all("new")
print("== back: karb-ctl upgrade with the old program", flush=True)
use(BASES["sub-folder"]); restart()
if PLANT == "back":
    k = sqlite3.connect(data / "karb.db"); assert k.execute("UPDATE site_page SET updated_at = '2027-01-05T00:00:00.000Z' WHERE json_extract(data, '$.slug') = 'team'").rowcount == 1; k.commit(); k.close()
    info("PLANTED back: one page dated later")
assert ctl("upgrade", "site", OLD, "back") == 0
back = serve_all("back")
(OUT / "served.pickle").write_bytes(pickle.dumps((old_, new_, back)))

def diff(a, b): return [(s, p) for s in a for p in a[s] if a[s][p] != b[s].get(p)] + [(s, p) for s in b for p in b[s] if p not in a[s]]
n = sum(map(len, old_.values()))
# v0.18.49's release note announces changes to the sitemap, robots.txt and the feed: exactly those are allowed.
NOSLASH = "sub-folder, no closing slash"
SECOND_SLUGS = [x["slug"] for x in pack["posts_in"]["en"]]
def without_second(feed):
    drop = lambda m: "" if any(f"/blog/{w}</link>" in m[0] for w in SECOND_SLUGS) else m[0]
    return re.sub(r"<item>.*?</item>\s*", drop, feed, flags=re.S)
bare = lambda h: [(k, v) for k, v in h if k not in ("etag", "content-length")]
wrong, changed, other = [], {"sitemap/robots": 0, "feed": 0}, 0
for s in old_:
    for p in old_[s]:
        a, b_ = old_[s][p], new_[s].get(p)
        if a == b_: other += 1; continue
        ok = False
        if b_ is None: pass
        elif p in ("/rss.xml",) and a[0] == b_[0] == 200:
            ok = without_second(a[2].decode()) == b_[2].decode() and bare(a[1]) == bare(b_[1]); changed["feed"] += ok
        elif s == NOSLASH and p in ("/robots.txt", "/sitemap.xml") and a[0] == b_[0]:
            ok = b_[2] == new_["sub-folder"][p][2] and bare(a[1]) == bare(b_[1]); changed["sitemap/robots"] += ok
        elif p == "/rss.xml if-none-match" and a[0] == b_[0] == 304:
            ok = a[2] == b_[2] == b"" and bare(a[1]) == bare(b_[1])
        if not ok: wrong.append((s, p, a[0], b_ and b_[0], a[2][:300], b_ and b_[2][:300]))
info(f"answers: {n}; same to the byte {other}; changed as announced {changed}; changed otherwise {len(wrong)}")
info("answers that differ, old against new: " + str(diff(old_, new_)))
check("new serves what the old served, except exactly the two announced changes", not wrong, wrong)
check("both announced changes are there to be seen", changed["feed"] > 0 and changed["sitemap/robots"] > 0, changed)
check(f"back serves what the old served, status, headers and bytes ({n} answers)", not diff(old_, back), diff(old_, back))
# the site really has what the comparison is about: the marked and unpublished records, the base address is in the lines
for side, got in (("old", old_), ("new", new_)):
    f = lambda state, path: got[state][path][2].decode()
    sm, feed = f("sub-folder", "/sitemap.xml"), f("sub-folder", "/rss.xml")
    base = BASES["sub-folder"]
    want = ["", "team", "en", "en/team", "blog", "blog/ashkar", "en/blog", "en/blog/visible-en", "en/blog/sample-note", "products", "products/kala-ashkar"]
    missing = [w for w in want if f"<loc>{base}{w}</loc>" not in sm]
    leaked = [w for w in ("maxfi", "en/maxfi", "blog/nahan", "en/blog/hidden-en", "pishnevis", "en/pishnevis", "blog/pishnevis-post", "en/blog/draft-en", "products/kala-nahan", "products/kala-draft")
              if f"<loc>{base}{w}</loc>" in sm]
    check(f"{side}: the sitemap lists both languages under the sub-folder and nothing hidden", not missing and not leaked, (missing, leaked))
    check(f"{side}: the feed has the dated post and leaves out blog/nahan, the draft and the future one",
          "blog/ashkar" in feed and not any(w in feed for w in ("blog/nahan", "pishnevis-post", "ayande")), feed[:900])
    check(f"{side}: robots names the sitemap under the sub-folder", f"Sitemap: {base}sitemap.xml" in f("sub-folder", "/robots.txt"), f("sub-folder", "/robots.txt"))
    off = f("sub-folder, seo switched off", "/sitemap.xml")
    check(f"{side}: with seo off the marked addresses are listed", all(f"<loc>{base}{w}</loc>" in off for w in ("maxfi", "blog/nahan")), off[-900:])
    check(f"{side}: the public sample has an empty sitemap and no feed",
          "<url>" not in f("public sample", "/sitemap.xml") and got["public sample"]["/rss.xml"][0] == 404, got["public sample"]["/rss.xml"][0])
info(f"sitemap entries under the sub-folder: {old_['sub-folder']['/sitemap.xml'][2].count(b'<url>')}, feed items: {old_['sub-folder']['/rss.xml'][2].count(b'<item>')}")
sys.exit(1 if counts["FAIL"] else 0)
