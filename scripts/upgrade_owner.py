"""What `scripts/upgrade-check --owner` adds: an owner's own edits, a reading of every public page, and
the comparison of two such readings. Invented data only. Not run by itself (docs/upgrade-check.md)."""
import datetime, difflib, hashlib, html, json, re, sqlite3

# ---- the owner's edits -------------------------------------------------------

def owner_post(http, site):
    when = (datetime.datetime.now(datetime.timezone.utc) - datetime.timedelta(days=1)).strftime("%Y-%m-%dT%H:%M:%S.000Z")
    data = {"title": "نوشتهٔ آزمایشی صاحب کسب‌وکار", "slug": "owner-post", "published": True, "published_at": when,
            "body": "این متن ساختگی است.\n\n- مورد یک\n- مورد **دو**\n\n[تماس](/contact)"}
    s, _, b = http("POST", "/v1/entities/post", js={"data": data}, cookie=site.cookie)
    return s in (200, 201), f"{s} {b[:160]}"

def module_off(http, site):
    """Switches off one module that is on. Returns (module or None, detail)."""
    s, _, b = http("GET", "/v1/modules", cookie=site.cookie)
    if s != 200: return None, f"/v1/modules answered {s}"
    found = json.loads(b); found = found["modules"] if isinstance(found, dict) else found
    on = {m["id"] for m in found if m.get("enabled")}
    choices = ("faq", "knowledge", "crm", "journeys", "redirects", "aliases", "seo")
    for m in choices:
        if m in on:
            s, _, b = http("POST", "/v1/commands/modules.set_enabled", js={"module": m, "enabled": False}, cookie=site.cookie)
            return (m, "") if s == 200 else (None, f"set_enabled {m} answered {s}: {b[:160]}")
    return None, f"none of {', '.join(choices)} is on"

def change_style(http, site):
    """Another accent, roundness and density: what the brand screen saves."""
    s, _, b = http("GET", "/v1/settings/theme", cookie=site.cookie)
    if s != 200: return False, f"reading the theme answered {s}"
    now = json.loads(b); value = dict(now["value"])
    value["roundness"] = "sharp" if value.get("roundness") != "sharp" else "round"
    value["density"] = "compact" if value.get("density") != "compact" else "comfortable"
    value["preset"] = "custom"; value["accent"] = "#2E6B4F"
    value.setdefault("primary", "#1F5F8B")
    s, _, b = http("PUT", "/v1/settings/theme", js={"value": value, "version": now["version"]}, cookie=site.cookie)
    return s == 200, f"{s} {b[:200]}"

# The block style keys a release may read before it writes them (crates/core/src/stored_shapes.rs):
# the key, and a value a person could set.
NEW_STYLE_KEYS = (("stay", "on"), ("span", "2"), ("span_rows", "2"))
READ_ONLY_CODE = "style.not_yet"  # the program's own answer for "read here, written by a later release"

def use_new_style(http, site):
    """On NEW: save each of the style keys that OLD may not have, on the first page that takes it.
    Returns {key: (state, detail)}, the state one of
      "written"    saved; the detail is the page's slug
      "read only"  NEW refuses it as not written yet
      "refused"    NEW refused it for any other reason: NEW writes it, and it was not tried
      "no page"    no page has a block to put it on"""
    result = {}
    for key, value in NEW_STYLE_KEYS:
        result[key] = ("no page", "no page with a block")
        for item in site.entities("page"):
            data = item["data"]; doc = data.get("doc") or {}
            blocks = [b for sec in doc.get("sections", []) for b in sec.get("blocks", [])] or doc.get("blocks", [])
            if not blocks: continue
            for tried in ({"base": value}, value):
                before = blocks[0].get("style")
                blocks[0]["style"] = dict(before or {}, **{key: tried})
                s, _, b = http("PUT", f"/v1/entities/page/{item['id']}", js={"data": data, "version": item["version"]}, cookie=site.cookie)
                if s == 200:
                    result[key] = ("written", data.get("slug")); break
                result[key] = ("read only" if s == 422 and READ_ONLY_CODE in b else "refused", f"{s} {b[:200]}")
                if before is None: del blocks[0]["style"]
                else: blocks[0]["style"] = before
            if result[key][0] != "refused": break
    return result

def fill_form(page_html, slug, block, n):
    """The fields of the public form as a visitor would fill them, read from the page itself (a pack's
    form may ask its own required questions)."""
    m = re.search(rf'(?is)<form[^>]*action="/f/{re.escape(slug)}/{re.escape(block)}"[^>]*>(.*?)</form>', page_html)
    if not m: return None
    fields = {}
    for tag in re.finditer(r"(?is)<input\b([^>]*)>|<textarea\b([^>]*)>|<select\b([^>]*)>(.*?)</select>", m.group(1)):
        attrs = tag.group(1) or tag.group(2) or tag.group(3) or ""
        at = dict(re.findall(r'([a-z-]+)="([^"]*)"', attrs))
        name = at.get("name")
        if not name: continue
        if tag.group(3) is not None:
            options = [html.unescape(o) for o in re.findall(r'<option value="([^"]+)"', tag.group(4))]
            fields[name] = options[0] if options else ""
        elif at.get("type") == "hidden": fields[name] = html.unescape(at.get("value", ""))
        else: fields[name] = "آزمایش"
    fields.update({"website": "", "name": f"مریم {n}", "phone": f"0912000{n:04d}"})
    if "consent" in fields: fields["consent"] = "1"
    return fields

# ---- every public page -------------------------------------------------------

SEEDS = ["/", "/blog", "/privacy", "/products", "/licenses", "/roadmap", "/sitemap.xml", "/robots.txt",
         "/feed.xml", "/llms.txt", "/manifest.webmanifest", "/no-such-page"]
ASSET = re.compile(r"\.(css|js|woff2?|svg|png|jpe?g|webp|ico)$|^/media/|^/assets/|^/static/")

def normal(body):
    body = re.sub(r"(?s)/\*.*?\*/", "", body)  # a CSS comment changes nothing a visitor sees
    body = re.sub(r"\?v=[0-9A-Za-z._-]+", "?v=X", body)
    body = re.sub(r'(name="(?:token|qv|key|_csrf)" value=")[^"]*', r"\1X", body)
    body = re.sub(r'(nonce=")[^"]*', r"\1X", body)
    return body

def crawl(http, seeds, base):
    """path -> (status, normalised body) for every public page reachable from the seeds by links, and
    path -> (status, digest, text) for every file those pages load."""
    pages, assets, queue = {}, {}, list(dict.fromkeys(SEEDS + seeds))
    while queue and len(pages) < 250:
        path = queue.pop(0)
        if path in pages: continue
        status, headers, body = http("GET", path, ip="198.51.100.9")
        where = (headers.get("location") or "") if headers else ""
        pages[path] = (status, normal(body) if not where else f"-> {where}")
        refs = re.findall(r'(?:href|src)="([^"]+)"', body) + re.findall(r"<loc>([^<]+)</loc>", body)
        for srcset in re.findall(r'srcset="([^"]+)"', body): refs += [p.split()[0] for p in srcset.split(",") if p.split()]
        if where: refs.append(where)
        for ref in refs:
            ref = html.unescape(ref)
            if ref.startswith(base): ref = ref[len(base):] or "/"
            if not ref.startswith("/") or ref.startswith(("//", "/admin", "/v1/", "/f/", "/b/")): continue
            ref = ref.split("#")[0]
            clean = ref.split("?")[0]
            if ASSET.search(clean):
                if clean not in assets:
                    s, _, b = http("GET", ref, ip="198.51.100.9")
                    text = b if clean.endswith((".css", ".js", ".svg")) else ""
                    assets[clean] = (s, hashlib.sha256(b.encode("utf-8", "replace")).hexdigest()[:12], text)
            elif clean not in pages: queue.append(clean)
    return pages, assets

def pieces(body):
    # Tags, and CSS rules too: the theme's styles are written into each page.
    return [x.strip() for x in re.split(r"(?<=[>}])\s*", body) if x.strip()]

def visible(body):
    t = re.sub(r"(?is)<(script|style|head)\b.*?</\1>|<!--.*?-->", " ", body)
    return re.sub(r"\s+", " ", html.unescape(re.sub(r"(?s)<[^>]+>", " ", t))).strip()

def hunks(a, b):
    left, right = pieces(a), pieces(b)
    out = []
    for op, i, j, k, l in difflib.SequenceMatcher(None, left, right, autojunk=False).get_opcodes():
        if op != "equal": out.append((" ".join(left[i:j])[:220], " ".join(right[k:l])[:220]))
    return out

def compare(before, after):
    """Lines that say what differs between two crawls, identical changes on many pages said once; and the
    lists of pages whose status, visible text or markup differ."""
    (pa, aa), (pb, ab) = before, after
    lines, seen, status, text, markup = [], {}, [], [], []
    for p in sorted(set(pa) | set(pb)):
        if p not in pa: lines.append(f"page {p}: only after (status {pb[p][0]})"); status.append(p); continue
        if p not in pb: lines.append(f"page {p}: only before (status {pa[p][0]})"); status.append(p); continue
        if pa[p][0] != pb[p][0]: status.append(p); lines.append(f"page {p}: status {pa[p][0]} -> {pb[p][0]}")
        if pa[p][1] == pb[p][1]: continue
        (text if visible(pa[p][1]) != visible(pb[p][1]) else markup).append(p)
        for h in hunks(pa[p][1], pb[p][1]): seen.setdefault(h, {})[p] = None
    for p in sorted(set(aa) | set(ab)):
        if p not in aa: lines.append(f"file {p}: only after ({ab[p][0]})")
        elif p not in ab: lines.append(f"file {p}: only before ({aa[p][0]})")
        elif aa[p][:2] != ab[p][:2]:
            lines.append(f"file {p}: content differs (status {aa[p][0]} -> {ab[p][0]})")
            found = hunks(aa[p][2], ab[p][2])
            lines += [f"    - «{x}»  + «{y}»" for x, y in found[:12]]
            if len(found) > 12: lines.append(f"    ... {len(found) - 12} more changes in this file")
    for (x, y), where in sorted(seen.items(), key=lambda kv: -len(kv[1])):
        lines.append(f"on {len(where)} page(s), e.g. {next(iter(where))}: - «{x}»  + «{y}»")
    return {"lines": lines, "status": status, "text": text, "markup": markup, "pages": len(set(pa) | set(pb)),
            "files": len(set(aa) | set(ab))}

# ---- settings and modules, from the database ----------------------------------

def rows(path, query):
    c = sqlite3.connect(f"file:{path}?mode=ro", uri=True)
    try: return c.execute(query).fetchall()
    finally: c.close()

def settings(path):
    return {g: (v, json.loads(x)) for g, v, x in rows(path, 'SELECT "group", version, value FROM settings')}

def modules(path):
    return dict(rows(path, "SELECT module, enabled FROM site_modules"))

def settings_changes(before, after):
    out = []
    for g in sorted(set(before) | set(after)):
        if g not in before: out.append(f"settings group `{g}` is new: {json.dumps(after[g][1], ensure_ascii=False)[:120]}")
        elif g not in after: out.append(f"settings group `{g}` is gone")
        elif before[g] != after[g]:
            a, b = before[g][1], after[g][1]
            keys = sorted(k for k in set(a) | set(b) if a.get(k) != b.get(k)) if isinstance(a, dict) and isinstance(b, dict) else ["value"]
            out.append(f"settings group `{g}` changed: {', '.join(keys) or 'only its version'}")
    return out

def module_changes(before, after):
    out = []
    for m in sorted(set(before) | set(after)):
        if m not in before: out.append(f"module `{m}` is new and {'ON' if after[m] else 'off'}")
        elif m not in after: out.append(f"module `{m}` is gone")
        elif before[m] != after[m]: out.append(f"module `{m}` went {'ON' if after[m] else 'off'}")
    return out

def read_api(http, site):
    """Every record list and settings group, as the dashboard reads them: what cannot be read."""
    broken = []
    s, _, b = http("GET", "/v1/modules", cookie=site.cookie)
    if s != 200: return [f"/v1/modules answered {s}"], 0
    found = json.loads(b); found = found["modules"] if isinstance(found, dict) else found
    types = [e["type"] for m in found if m.get("enabled") for e in m.get("entities", [])]
    s, _, b = http("GET", "/v1/schema", cookie=site.cookie)
    if s != 200: return [f"/v1/schema answered {s}"], 0
    schema = json.loads(b)
    paths = [f"/v1/settings/{g['group']}" for g in schema.get("groups", [])]
    paths += [f"/v1/entities/{t}?limit=200" for t in types if t]
    for p in paths:
        s, _, b = http("GET", p, cookie=site.cookie)
        if s != 200: broken.append(f"{p} answered {s}: {b[:160]}")
    return broken, len(paths)
