#!/usr/bin/env python3
"""Turn a static course site into a Karbaft pack (NC-17/19, #441/#449/#444).

Built for farzanica.ir: `/library.html` lists courses, `/library/c/<course>/`
holds `index.html` and one `<nnn>.html` per chapter, each chapter being
`<main>` with crumbs, a machine-translation notice, a contents list, an
`<article>` and a pager. Everything is read over public HTTP (or from a folder
of saved pages with `--from-dir`); nothing is written to any server.

What it writes into `--out` (a pack directory for `karb pack apply`):

* one page per chapter, slug `<course>-<nnn>`, the chapter as markdown with a
  `[TOC]`, formulas as MathML (display ones in a ```mathml fence, inline ones
  as `mathml:` code spans), code as fenced blocks, tables as markdown tables,
  and a previous/next/index line;
* one page per course index and one for the library;
* an `alias` row for every original address (so `/library/c/<course>/004.html`
  keeps answering 200 there) and an `seo_meta` row with the original title,
  description and canonical;
* a report (`report.txt`): counts per course, pages skipped, formulas, links
  dropped because their anchor does not exist here.

Atlas pages carry their own scripts and are listed in the report, not imported.
Re-running gives the same pack; `karb pack apply` only adds what is missing.
"""
import argparse
import html
import json
import os
import re
import sys
import urllib.request
from html.parser import HTMLParser
from urllib.parse import urljoin, urlparse, unquote

UA = {"User-Agent": "Mozilla/5.0 (compatible; karbaft-importer)"}


def fetch(url):
    req = urllib.request.Request(url, headers=UA)
    try:
        with urllib.request.urlopen(req, timeout=30) as r:
            return r.status, r.read().decode("utf-8", "replace")
    except Exception as e:  # noqa: BLE001 - report and go on
        return getattr(e, "code", 0), ""


# ---------------------------------------------------------------- markdown

SKIP = {"script", "style", "svg", "noscript"}


def slug_of(text):
    """The same anchor rule as the renderer: alphanumerics of any script,
    other runs as one dash, ZWNJ dropped."""
    out, dash = "", False
    for c in text:
        if c == "‌":
            continue
        if c.isalnum():
            out += c.lower()
            dash = False
        elif not dash and out:
            out += "-"
            dash = True
    out = out.rstrip("-")
    return out or "section"


class MD(HTMLParser):
    def __init__(self, on_link):
        super().__init__(convert_charrefs=True)
        self.out = []
        self.skip = 0
        self.skip_name = None
        self.lists = []
        self.href = []
        self.cell = None
        self.row = None
        self.table = None
        self.pre = False
        self.on_link = on_link
        self.dropped = 0

    def w(self, t):
        (self.cell if self.cell is not None else self.out).append(t)

    def handle_starttag(self, tag, a):
        a = dict(a)
        cls = a.get("class", "")
        if self.skip:
            if tag == self.skip_name:
                self.skip += 1  # the same tag nested inside what is skipped
            return
        if tag in SKIP or "figomit" in cls:
            self.skip, self.skip_name = 1, tag
            return
        if tag in ("h1", "h2", "h3", "h4", "h5", "h6"):
            self.w("\n\n" + "#" * int(tag[1]) + " ")
        elif tag == "p":
            self.w("\n\n")
        elif tag in ("ul", "ol"):
            self.lists.append([tag, 0])
            self.w("\n")
        elif tag == "li":
            lst = self.lists[-1] if self.lists else ["ul", 0]
            lst[1] += 1
            self.w("\n" + "  " * (len(self.lists) - 1) + ("- " if lst[0] == "ul" else f"{lst[1]}. "))
        elif tag == "a":
            self.href.append(a.get("href", ""))
            self.w("\u0001")  # placeholder, resolved at the end tag
        elif tag in ("strong", "b"):
            self.w("**")
        elif tag in ("em", "i"):
            self.w("*")
        elif tag == "code" and not self.pre:
            self.w("`")
        elif tag == "pre":
            self.pre = True
            self.w("\n\n```\n")
        elif tag == "br":
            self.w("  \n")
        elif tag == "table":
            self.table = []
        elif tag == "tr":
            self.row = []
        elif tag in ("td", "th"):
            self.cell = []
        elif tag == "caption":
            self.w("\n\n**")
        elif tag == "blockquote":
            self.w("\n\n> ")
        elif tag in ("div", "section", "article", "figure", "aside"):
            self.w("\n\n")
        elif tag == "span":
            last = (self.cell if self.cell is not None else self.out)
            if last and not last[-1][-1:].isspace():
                self.w(" ")

    def handle_endtag(self, tag):
        if self.skip:
            if tag == self.skip_name:
                self.skip -= 1
                if not self.skip:
                    self.skip_name = None
            return
        if tag in ("ul", "ol"):
            if self.lists:
                self.lists.pop()
            self.w("\n")
        elif tag == "a":
            href = self.href.pop() if self.href else ""
            # find the placeholder and the text since it
            buf = self.cell if self.cell is not None else self.out
            idx = max((i for i, t in enumerate(buf) if t == "\u0001"), default=None)
            text = "".join(buf[idx + 1:]) if idx is not None else ""
            if idx is not None:
                del buf[idx:]
            target = self.on_link(href)
            if target is None:
                self.dropped += 1
                buf.append(text)
            else:
                buf.append(f"[{text}]({target})")
        elif tag in ("strong", "b"):
            self.w("**")
        elif tag in ("em", "i"):
            self.w("*")
        elif tag == "code" and not self.pre:
            self.w("`")
        elif tag == "pre":
            self.pre = False
            self.w("\n```\n\n")
        elif tag == "caption":
            self.w("**")
        elif tag in ("td", "th"):
            if self.row is not None:
                self.row.append(re.sub(r"\s+", " ", "".join(self.cell or [])).strip().replace("|", "\\|"))
            self.cell = None
        elif tag == "tr":
            if self.table is not None and self.row is not None:
                self.table.append(self.row)
            self.row = None
        elif tag == "table":
            rows = self.table or []
            self.table = None
            if rows:
                n = max(len(r) for r in rows)
                rows = [r + [""] * (n - len(r)) for r in rows]
                lines = ["| " + " | ".join(rows[0]) + " |", "|" + "---|" * n]
                lines += ["| " + " | ".join(r) + " |" for r in rows[1:]]
                self.w("\n\n" + "\n".join(lines) + "\n\n")

    def handle_data(self, d):
        if self.skip:
            return
        self.w(d if self.pre else re.sub(r"\s+", " ", d))


MATH = re.compile(r"<math\b.*?</math>", re.S | re.I)


def convert(html_text, on_link):
    """(markdown, formula_count, dropped_links) for a fragment of HTML."""
    formulas = []

    def stash(m):
        raw = re.sub(r"<annotation[^>]*>.*?</annotation>", "", m.group(0), flags=re.S)
        raw = re.sub(r"</?semantics[^>]*>", "", raw)  # the TeX source and its wrapper are not shown
        formulas.append(re.sub(r"\s+", " ", raw))
        return f"\u0002{len(formulas) - 1}\u0002"

    t = MATH.sub(stash, html_text)
    p = MD(on_link)
    p.feed(t)
    md = "".join(p.out)
    md = re.sub(r"[ \t]+\n", "\n", md)
    md = re.sub(r"\n{3,}", "\n\n", md)

    def put(m):
        raw = formulas[int(m.group(1))].replace("`", "")
        if re.search(r'display\s*=\s*["\']block["\']', raw, re.I):
            return f"\n\n```mathml\n{raw}\n```\n\n"
        return f"`mathml:{raw}`"

    md = re.sub(r"\u0002(\d+)\u0002", put, md)
    md = re.sub(r"\n{3,}", "\n\n", md).strip()
    return md, len(formulas), p.dropped


# ---------------------------------------------------------------- the site

# The renderer has a fuel limit per block; a very long chapter is split into
# several text blocks at paragraph boundaries (never inside a code fence).
BLOCK_LIMIT = 150_000


def split_markdown(md, limit=BLOCK_LIMIT):
    chunks, cur, size, fenced = [], [], 0, False
    for para in md.split("\n\n"):
        n = len(para.encode("utf-8")) + 2
        if cur and not fenced and size + n > limit:
            chunks.append("\n\n".join(cur))
            cur, size = [], 0
        cur.append(para)
        size += n
        if para.count("```") % 2:
            fenced = not fenced
    if cur:
        chunks.append("\n\n".join(cur))
    return chunks


def text_blocks(md):
    return [{"id": f"body-{i + 1}", "type": "text", "props": {"markdown": c}} for i, c in enumerate(split_markdown(md))]


def between(h, open_re, close):
    m = re.search(open_re, h, re.S)
    if not m:
        return ""
    end = h.find(close, m.end())
    return h[m.end(): end if end >= 0 else len(h)]


def head_of(h):
    t = re.search(r"<title>(.*?)</title>", h, re.S)
    d = re.search(r'<meta name="description" content="([^"]*)"', h)
    c = re.search(r'<link rel="canonical" href="([^"]*)"', h)
    return {
        "title": html.unescape(t.group(1)).strip() if t else "",
        "description": html.unescape(d.group(1)).strip() if d else "",
        "canonical": c.group(1) if c else "",
    }


def heading_ids(md):
    ids, seen = set(), {}
    for line in md.split("\n"):
        m = re.match(r"^#{1,6} (.+)$", line)
        if m:
            base = slug_of(re.sub(r"[*`\[\]]|\([^)]*\)", "", m.group(1)))
            seen[base] = seen.get(base, 0) + 1
            ids.add(base if seen[base] == 1 else f"{base}-{seen[base]}")
    return ids


class Site:
    def __init__(self, base):
        self.base = base.rstrip("/")
        self.host = urlparse(self.base).netloc

    def path_of(self, page_path, href):
        """A link as a site path: relative links resolve against the page,
        links to this host become paths, others stay as they are."""
        if href.startswith(("http://", "https://")):
            u = urlparse(href)
            if u.netloc != self.host:
                return href
            return unquote(u.path) + (f"#{u.fragment}" if u.fragment else "")
        if href.startswith(("mailto:", "tel:")):
            return href
        full = urljoin(f"https://{self.host}{page_path}", href)
        u = urlparse(full)
        return unquote(u.path) + (f"#{u.fragment}" if u.fragment else "")


def chapter_page(site, path, h):
    """The page dict, its seo row data and a report line for one chapter."""
    course, name = re.match(r"^/library/c/([^/]+)/([^/]+)\.html$", path).groups()
    main = between(h, r"<main[^>]*>", "</main>")
    article = between(main, r"<article[^>]*>", "</article>") or main
    notice = between(main, r'<aside class="notice"[^>]*>', "</aside>")
    h1 = re.search(r"<h1[^>]*>(.*?)</h1>", main, re.S)
    title = html.unescape(re.sub(r"<[^>]+>", "", h1.group(1))).strip() if h1 else name
    own_ids = set()

    def link(href):
        if href.startswith("#"):
            return href if href[1:] in own_ids else None
        return site.path_of(path, href)

    # headings first, so anchors can be checked against what will exist
    pre_md, _, _ = convert(article, lambda href: href)
    own_ids = heading_ids(pre_md)
    md, formulas, dropped = convert(article, link)
    parts = []
    crumbs = between(main, r'<p class="crumbs"[^>]*>', "</p>")
    if crumbs.strip():
        c_md, _, _ = convert(crumbs, link)
        parts.append(c_md.replace("\n", " "))
    h1_md, _, rest_md = md.partition("\n\n") if md.startswith("# ") else ("", "", md)
    if h1_md:
        parts.append(h1_md)
    if notice.strip():
        note, _, _ = convert(notice, link)
        parts.append("> [!NOTE]\n> " + note.replace("\n", "\n> "))
    parts.append("[TOC]")
    parts.append(rest_md)
    # previous / index / next from the pager
    pager = between(main, r'<nav class="pager"[^>]*>', "</nav>")
    nav = []
    for href, text in re.findall(r'<a href="([^"]+)">(.*?)</a>', pager, re.S):
        nav.append(f"[{html.unescape(re.sub(r'<[^>]+>', '', text)).strip()}]({site.path_of(path, href)})")
    if nav:
        parts.append(" · ".join(nav))
    slug = f"{course}-{name}"
    page = {
        "slug": slug[:60],
        "title": title[:200],
        "published": True,
        "doc": {"sections": [{"blocks": text_blocks("\n\n".join(parts))}]},
    }
    return page, head_of(h), {"formulas": formulas, "dropped_links": dropped, "course": course}


def simple_page(site, path, slug, h):
    main = between(h, r"<main[^>]*>", "</main>") or h
    h1 = re.search(r"<h1[^>]*>(.*?)</h1>", main, re.S)
    title = html.unescape(re.sub(r"<[^>]+>", "", h1.group(1))).strip() if h1 else slug
    md, formulas, dropped = convert(main, lambda href: None if href.startswith("#") else site.path_of(path, href))
    page = {
        "slug": slug[:60],
        "title": title[:200],
        "published": True,
        "doc": {"sections": [{"blocks": text_blocks(md)}]},
    }
    return page, head_of(h), {"formulas": formulas, "dropped_links": dropped, "course": "-"}


def build(site, pages_html):
    """`pages_html`: {path: html}. Returns the pack dict and a report text."""
    pages, seed, rep = [], [], {}
    skipped_atlas = [p for p in pages_html if re.match(r"^/atlas-", p)]
    n_alias = 0
    for path in sorted(pages_html):
        h = pages_html[path]
        m = re.match(r"^/library/c/([^/]+)/([^/]+)\.html$", path)
        if m and m.group(2) != "index":
            page, head, info = chapter_page(site, path, h)
        elif m:
            page, head, info = simple_page(site, path, f"{m.group(1)}-index", h)
        elif re.match(r"^/library/[rk]/[^/]+\.html$", path):
            fam, name = re.match(r"^/library/([rk])/([^/]+)\.html$", path).groups()
            page, head, info = simple_page(site, path, f"{fam}-{re.sub(r'[^a-z0-9]+', '-', name.lower()).strip('-')}", h)
        elif path == "/library.html":
            page, head, info = simple_page(site, path, "library", h)
        elif path in ("/", "/index.html"):
            page, head, info = simple_page(site, path, "home", h)
        else:
            continue
        pages.append(page)
        r = rep.setdefault(info["course"], {"pages": 0, "formulas": 0, "dropped_links": 0})
        r["pages"] += 1
        r["formulas"] += info["formulas"]
        r["dropped_links"] += info["dropped_links"]
        key = "meta-" + page["slug"]
        data = {"address": path, "title": head["title"], "description": head["description"]}
        if head["canonical"]:
            data["canonical"] = head["canonical"]
        seed.append({"type": "seo_meta", "key": key, "data": data})
        if path not in ("/", "/index.html"):
            seed.append({"type": "alias", "key": "alias-" + page["slug"],
                         "data": {"path": normal(path), "kind": "page", "target": page["slug"]}})
            n_alias += 1
    pack = {
        "id": "course-site", "version": 1,
        "modules": ["seo", "aliases"],
        "theme": {"preset": "custom", "primary": "#1F3A5F", "accent": "#C8553D", "type_pair": "vazirmatn",
                  "roundness": "soft", "density": "comfortable", "motion": "subtle", "derivation_version": 1},
        "pages": pages, "posts": [], "seed": seed,
    }
    lines = [f"pages {len(pages)}, aliases {n_alias}, atlas pages left out {len(skipped_atlas)}"]
    for c, r in sorted(rep.items()):
        lines.append(f"{c}: {r['pages']} pages, {r['formulas']} formulas, {r['dropped_links']} links dropped")
    return pack, "\n".join(lines) + "\n"


def normal(path):
    """The stored form of an alias path: readable, lower-case, no trailing slash."""
    p = unquote(path).lower()
    return p.rstrip("/") or "/"


def discover(base):
    status, xml = fetch(base + "/sitemap.xml")
    paths = sorted({urlparse(u).path for u in re.findall(r"<loc>(.*?)</loc>", xml)})
    return [p for p in paths if p.startswith(("/library", "/atlas-")) or p in ("/", "/index.html")]


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--base", default="https://farzanica.ir")
    ap.add_argument("--out", required=True)
    ap.add_argument("--from-dir", help="read saved pages from this folder (path with / as __)")
    ap.add_argument("--limit", type=int, default=0)
    ap.add_argument("--cache", help="keep fetched pages in this folder and reuse them")
    a = ap.parse_args(argv)
    site = Site(a.base)
    pages_html = {}
    if a.from_dir:
        for f in os.listdir(a.from_dir):
            if f.endswith(".html"):
                pages_html["/" + f[:-5].replace("__", "/") + ".html"] = open(os.path.join(a.from_dir, f), encoding="utf-8").read()
    else:
        paths = discover(a.base)
        if a.limit:
            paths = paths[: a.limit]
        if a.cache:
            os.makedirs(a.cache, exist_ok=True)
        for p in paths:
            cached = os.path.join(a.cache, p.strip("/").replace("/", "__") + ".html") if a.cache else None
            if cached and os.path.exists(cached):
                pages_html[p] = open(cached, encoding="utf-8").read()
                continue
            s, h = fetch(a.base + p)
            if s == 200:
                pages_html[p] = h
                if cached:
                    open(cached, "w", encoding="utf-8").write(h)
    pack, report = build(site, pages_html)
    os.makedirs(a.out, exist_ok=True)
    with open(os.path.join(a.out, "pack.json"), "w", encoding="utf-8") as f:
        json.dump(pack, f, ensure_ascii=False, indent=1)
    with open(os.path.join(a.out, "report.txt"), "w", encoding="utf-8") as f:
        f.write(report)
    sys.stdout.write(report)


if __name__ == "__main__":
    main()
