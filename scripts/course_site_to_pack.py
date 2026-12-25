#!/usr/bin/env python3
"""Turn a static course site into a Karbaft pack (NC-17/19, #441/#449/#444).

Built for farzanica.ir: `/library.html` lists courses, `/library/c/<course>/`
holds `index.html` and one `<nnn>.html` per chapter, each chapter being
`<main>` with crumbs, a machine-translation notice, a contents list, an
`<article>` and a pager. The site's other plain pages (`/<name>.html`: the
home page, about, concept, place and hub pages) come along as one page each.
Everything is read over public HTTP (or from a folder of saved pages with
`--from-dir`); nothing is written to any server.

What it writes into `--out` (a pack directory for `karb pack apply`):

* one page per chapter, slug `<course>-<nnn>`, the chapter as markdown with a
  `[TOC]`, formulas as MathML (display ones in a ```mathml fence, inline ones
  as `mathml:` code spans), code as fenced blocks, tables as markdown tables,
  and a previous/next/index line;
* one page per course index, one for the library and one per plain page
  (slug = the file name), its `<main>` as markdown without form controls or
  hidden parts;
* the site's name, menu and footer note, read from the home page's header and
  footer (seeded only on a site that never set its own);
* an `alias` row for every original address (so `/library/c/<course>/004.html`
  and `/about.html` keep answering 200 there; a course index also at its
  folder address) and an `seo_meta` row with the original title, description,
  canonical and JSON-LD;
* a report (`report.txt`): counts per course, pages left out, formulas, links
  dropped because their anchor does not exist here, links left pointing at the
  original.

A link to a page that is in the pack becomes a path on the new site. A link to
a page that is not (an atlas page, a page in another language) keeps pointing
at the original site, so nothing answers 404 while the rest is moved.

Atlas pages carry their own scripts and are counted in the report, not
imported. Pages under a language folder (`/en/...`) are not pages of their own:
a translation lives beside its page (ADR 0028). With `--english` they are read
into `translations.json`, to load with `karb translations import`.
Re-running gives the same pack; `karb pack apply` only adds what is missing.
"""
import argparse
import html
import json
import os
import re
import sys
import time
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

# Left out with everything inside: what a page without its scripts cannot
# use (controls), and what the original did not show (`hidden`).
SKIP = {"script", "style", "svg", "noscript", "button", "select", "textarea", "label", "template", "dialog"}
VOID = {"area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track", "wbr"}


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


# Characters markdown would read as syntax; text from a page is plain text.
ESC = re.compile(r"([\\`*_\[\]<>&~])")
LIST_MARK = re.compile(r"^\n *(- |\d+\. )$")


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
        self.code = False
        self.fresh = False  # an emphasis mark was just opened, no text yet
        self.depth = {"**": 0, "*": 0}  # emphasis inside the same emphasis is written once
        self.on_link = on_link
        self.dropped = 0

    def buf(self):
        return self.cell if self.cell is not None else self.out

    def w(self, t):
        self.buf().append(t)
        self.fresh = False

    def after_marker(self):
        """Right after a list marker: the item's first text belongs on its line."""
        buf = self.buf()
        return bool(buf and LIST_MARK.match(buf[-1]))

    def open_mark(self, mark):
        self.depth[mark] += 1
        if self.depth[mark] > 1:
            return
        buf = self.buf()
        if buf and buf[-1] == mark:
            buf.pop()  # right after the same emphasis: one run, not `*a**b*`
            self.fresh = False
            return
        self.w(mark)
        self.fresh = True

    def close_mark(self, mark):
        """Markdown ends emphasis only right after text: a space before the
        closing mark moves behind it, an empty pair is dropped, and a pair
        around a formula is dropped too."""
        self.depth[mark] = max(0, self.depth[mark] - 1)
        if self.depth[mark]:
            return
        buf, space = self.buf(), False
        while buf and buf[-1] != mark and buf[-1][-1:].isspace():
            buf[-1], space = buf[-1].rstrip(), True
            if buf[-1]:
                break
            buf.pop()
        opened = max((i for i, t in enumerate(buf) if t == mark), default=None)
        inner = "".join(buf[opened + 1:]) if opened is not None else ""
        if buf and buf[-1] == mark:
            buf.pop()
        elif opened is not None and ("\u0002" in inner or "\n" in inner or not any(ch.isalnum() for ch in inner)):
            # a formula may become a fenced block and a block cannot sit inside
            # emphasis; marks around a symbol alone do not close next to a letter
            del buf[opened]
        else:
            buf.append(mark)
        if space:
            buf.append(" ")
        self.fresh = False

    def handle_starttag(self, tag, a):
        a = dict(a)
        cls = a.get("class", "")
        if self.skip:
            if tag == self.skip_name:
                self.skip += 1  # the same tag nested inside what is skipped
            return
        if tag in VOID and tag != "br":
            return
        if tag in SKIP or "figomit" in cls or "hidden" in a:
            self.skip, self.skip_name = 1, tag
            return
        if tag in ("h1", "h2", "h3", "h4", "h5", "h6"):
            if self.after_marker():
                self.buf().pop()  # a card in a list: its heading starts a block, not a bullet
            self.w("\n\n" + "#" * int(tag[1]) + " ")
        elif tag in ("p", "div"):
            if not self.after_marker():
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
            self.open_mark("**")
        elif tag in ("em", "i"):
            self.open_mark("*")
        elif tag == "code" and not self.pre:
            self.w("`")
            self.code = True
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
        elif tag in ("section", "article", "figure", "aside", "details"):
            if self.after_marker():
                self.buf().pop()  # the item is a container of blocks, not a line of text
            self.w("\n\n")
        elif tag in ("summary", "dt"):
            self.w("\n\n")
            self.open_mark("**")
        elif tag == "span":
            last = self.buf()
            if last and not last[-1][-1:].isspace() and not self.fresh:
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
        elif tag == "li":
            if self.after_marker():
                self.buf().pop()  # an item with nothing in it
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
            self.close_mark("**")
        elif tag in ("em", "i"):
            self.close_mark("*")
        elif tag == "code" and not self.pre:
            self.code = False
            self.w("`")
        elif tag == "pre":
            self.pre = False
            self.w("\n```\n\n")
        elif tag == "caption":
            self.w("**")
        elif tag == "summary":
            self.close_mark("**")
            self.w("\n\n")
        elif tag == "dt":
            self.close_mark("**")
            self.w(": ")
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
        if self.pre:
            self.w(d)
            return
        d = re.sub(r"\s+", " ", d)
        if self.fresh and d.startswith(" "):
            # markdown opens emphasis only right before text: the space goes in front of the mark
            buf = self.buf()
            mark, d = buf.pop(), d.lstrip()
            if buf and not buf[-1][-1:].isspace():
                buf.append(" ")
            buf.append(mark)
            if not d:
                return
        self.w(d if self.code else ESC.sub(r"\\\1", d))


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


# The seo module's limit for an owner's JSON-LD (bytes here, to stay inside it).
JSONLD_MAX = 20_000


def tag_attr(tag, name):
    m = re.search(r"\b" + name + r'\s*=\s*"([^"]*)"', tag or "")
    return re.sub(r"\s+", " ", html.unescape(m.group(1))).strip() if m else ""


def jsonld_of(h):
    """The page's JSON-LD as one compact text (an object, or a list when the
    page has several); empty when there is none, or it is broken or too long."""
    items = []
    for raw in re.findall(r'<script\b[^>]*type="application/ld\+json"[^>]*>(.*?)</script>', h, re.S):
        try:
            v = json.loads(raw)
        except ValueError:
            return ""
        vs = v if isinstance(v, list) else [v]
        if not vs or not all(isinstance(x, dict) for x in vs):
            return ""
        items += vs
    if not items:
        return ""
    text = json.dumps(items[0] if len(items) == 1 else items, ensure_ascii=False, separators=(",", ":"))
    return text if len(text.encode("utf-8")) <= JSONLD_MAX else ""


def head_of(h):
    t = re.search(r"<title\b[^>]*>(.*?)</title>", h, re.S)
    d = re.search(r'<meta\b[^>]*\bname="description"[^>]*>', h, re.S)
    c = re.search(r'<link\b[^>]*\brel="canonical"[^>]*>', h, re.S)
    return {
        "title": re.sub(r"\s+", " ", html.unescape(t.group(1))).strip() if t else "",
        "description": tag_attr(d.group(0), "content") if d else "",
        "canonical": tag_attr(c.group(0), "href") if c else "",
        "jsonld": jsonld_of(h),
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
        # `build` fills these: the addresses the pack answers, and how many
        # links went to an address outside them.
        self.known = None
        self.outside = 0

    def path_of(self, page_path, href):
        """A link as a site path: relative links resolve against the page,
        links to this host become paths, others stay as they are. Once `known`
        is set, a link to an address the pack does not hold keeps pointing at
        the original site."""
        if href.startswith(("mailto:", "tel:")):
            return href
        if href.startswith(("http://", "https://")):
            u = urlparse(href)
            if u.netloc != self.host:
                return href
        else:
            u = urlparse(urljoin(f"https://{self.host}{page_path}", href))
        path = unquote(u.path) or "/"
        frag = f"#{u.fragment}" if u.fragment else ""
        if self.known is not None and normal(path) not in self.known:
            self.outside += 1
            return f"https://{self.host}{u.path or '/'}{'?' + u.query if u.query else ''}{frag}"
        return path + frag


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


def plain(fragment):
    return re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", "", fragment))).strip()


def header_of(h):
    """The page's own header (what stands before `<main>`) without the site
    menu: where some sites keep a page's headline and lead."""
    cut = re.search(r"<main\b", h)
    lead = between(h[: cut.start()] if cut else "", r"<header\b[^>]*>", "</header>")
    return re.sub(r"<nav\b.*?</nav>", "", lead, flags=re.S)


def chrome_of(site, h, primary):
    """The pack's `site` and `chrome` from the home page: the name on the
    brand link, the menu beside it, the footer's text and its link lines.
    `(None, None)` when the page has no such menu."""
    cut = re.search(r"<main\b", h)
    nav = between(h[: cut.start()] if cut else h, r"<nav\b[^>]*>", "</nav>")
    brand, menu = "", []
    for attrs, text in re.findall(r"<a\b([^>]*)>(.*?)</a>", nav, re.S):
        label, href = plain(text), tag_attr(attrs, "href")
        if re.search(r'\bclass="[^"]*\bbrand\b', attrs):
            brand = label
        elif label and href and len(label) <= 40 and len(menu) < 12:
            menu.append({"label": label, "href": site.path_of("/", href)})
    if not brand or not menu:
        return None, None
    end = h.find("</main>")
    foot = between(h[end:] if end >= 0 else "", r"<footer\b[^>]*>", "</footer>")
    note, links = [], []
    for para in re.findall(r"<p\b[^>]*>(.*?)</p>", foot, re.S):
        only_link = re.fullmatch(r"\s*<a\b([^>]*)>(.*?)</a>\s*", para, re.S)
        if only_link and tag_attr(only_link.group(1), "href") and len(links) < 8:
            links.append({"label": plain(only_link.group(2))[:40], "href": site.path_of("/", tag_attr(only_link.group(1), "href"))})
        elif plain(para) and len(" ".join(note + [plain(para)])) <= 300:
            note.append(plain(para))
    chrome = {"menu": menu, "footer_links": links}
    if note:
        chrome["footer_note"] = " ".join(note)
    return {"name": brand[:120], "tagline": "", "primary_color": primary, "show_tagline": False}, chrome


def simple_page(site, path, slug, h, rewrite=None):
    main = between(h, r"<main[^>]*>", "</main>") or h
    if not re.search(r"<h1\b", main) and re.search(r"<h1\b", header_of(h)):
        main = header_of(h) + main
    h1 = re.search(r"<h1[^>]*>(.*?)</h1>", main, re.S)
    title = html.unescape(re.sub(r"<[^>]+>", "", h1.group(1))).strip() if h1 else slug
    own_ids = heading_ids(convert(main, lambda href: href)[0])

    def link(href):
        if href.startswith("#"):
            return href if href[1:] in own_ids else None
        to = site.path_of(path, href)
        return rewrite(to) if rewrite else to

    md, formulas, dropped = convert(main, link)
    page = {
        "slug": slug[:60],
        "title": title[:200],
        "published": True,
        "doc": {"sections": [{"blocks": text_blocks(md)}]},
    }
    return page, head_of(h), {"formulas": formulas, "dropped_links": dropped, "course": "-"}


def ascii_slug(name):
    return re.sub(r"[^a-z0-9]+", "-", name.lower()).strip("-")


def plan(path):
    """What becomes of one address: `("chapter" | "page", slug)` when it is
    imported, `("atlas" | "language" | "other", None)` when it is left out."""
    m = re.match(r"^/library/c/([^/]+)/([^/]+)\.html$", path)
    if m:
        return ("page", f"{m.group(1)}-index") if m.group(2) == "index" else ("chapter", f"{m.group(1)}-{m.group(2)}")
    m = re.match(r"^/library/([rk])/([^/]+)\.html$", path)
    if m:
        return "page", f"{m.group(1)}-{ascii_slug(m.group(2))}"
    if path in ("/", "/index.html"):
        return "page", "home"
    if re.match(r"^/atlas(-|\.html$)", path):
        return "atlas", None
    if re.match(r"^/[a-z]{2}(/|$)", path):
        return "language", None
    m = re.match(r"^/([^/]+)\.html$", path)
    if m and ascii_slug(m.group(1)):
        return "page", ascii_slug(m.group(1))
    return "other", None


PRIMARY = "#1F3A5F"


def folder_of(path):
    """`/a/b` for `/a/b/index.html`: the address a folder's index also has."""
    return path[: -len("/index.html")] if path.endswith("/index.html") and path != "/index.html" else None


def fit_parts(parts, count):
    """The same text as `count` parts, cut and joined at paragraphs only, or
    `None` when there are too few paragraphs to cut."""
    parts = list(parts)
    while len(parts) > count:
        i = min(range(len(parts) - 1), key=lambda i: len(parts[i]) + len(parts[i + 1]))
        parts[i:i + 2] = [parts[i] + "\n\n" + parts[i + 1]]
    while len(parts) < count:
        longest = max(range(len(parts)), key=lambda i: len(parts[i]))
        size = len(parts[longest].encode("utf-8"))
        halves = split_markdown(parts[longest], size // 2)
        if len(halves) < 2:
            return None
        parts[longest:longest + 1] = [halves[0], "\n\n".join(halves[1:])]
    return parts


def english_path(path):
    """Where the English copy of an imported plain page stands, or `None`:
    the library has no English copy."""
    return None if path.startswith("/library/") else "/en" + path


def translations_of(site, pages_html, pages, slug_at, chrome):
    """Rows for `karb translations import`: each plain page that has an
    English copy, then the name, menu and footer of the English home page.
    Returns the rows, the slugs left out because the two copies do not split
    into the same number of blocks, and how many menu and footer links keep
    their Persian label."""

    def by_slug(to):
        # The language prefix is added to a page's own address (`/about`), not
        # to the old `.html` one, so English links name the page.
        address, _, frag = to.partition("#")
        slug = slug_at.get(normal(address)) if address.startswith("/") else None
        if slug is None:
            return to
        return ("/" if slug == "home" else "/" + slug) + ("#" + frag if frag else "")

    rows, uneven, home_en = [], [], None
    lists = (("menu", "menu"), ("footer_link", "footer_links"))
    unlabelled = sum(len(chrome[key]) for _, key in lists) if chrome else 0
    for path, slug, page in pages:
        other = english_path(path)
        h = pages_html.get(other) if other else None
        if not h:
            continue
        if slug == "home":
            home_en = h
        en = simple_page(site, path, slug, h, rewrite=by_slug)[0]
        base = page["doc"]["sections"][0]["blocks"]
        blocks = fit_parts([b["props"]["markdown"] for b in en["doc"]["sections"][0]["blocks"]], len(base))
        if blocks is None:
            uneven.append(slug)
            continue
        fields = {"title": en["title"]}
        for a, b in zip(base, blocks):
            fields[f"block:{a['id']}/markdown"] = b
        rows.append({"target": "page:" + page["slug"], "lang": "en", "published": True, "fields": fields})
    if home_en and chrome:
        settings, en_chrome = chrome_of(site, home_en, PRIMARY)
        if settings:
            rows.append({"target": "settings:site", "lang": "en", "published": True,
                         "fields": {"name": settings["name"]}})
            fields = {}
            for kind, key in lists:
                if len(chrome[key]) == len(en_chrome[key]):
                    unlabelled -= len(chrome[key])
                    for a, b in zip(chrome[key], en_chrome[key]):
                        fields[f"{kind}:{a['href']}/label"] = b["label"]
            if chrome.get("footer_note") and en_chrome.get("footer_note"):
                fields["footer_note"] = en_chrome["footer_note"]
            rows.append({"target": "settings:chrome", "lang": "en", "published": True, "fields": fields})
    return rows, uneven, unlabelled


def build(site, pages_html, english=False):
    """`pages_html`: {path: html}. Returns the pack dict and a report text.
    With `english`, the pack also switches English on and carries the rows of
    a translations file under `translations`."""
    pages, seed, rep = [], [], {}
    plans = {path: plan(path) for path in pages_html}
    left = {k: sum(1 for kind, _ in plans.values() if kind == k) for k in ("atlas", "language", "other")}
    wanted = sorted(p for p, (kind, _) in plans.items() if kind in ("chapter", "page"))
    known = set()
    for path in wanted:
        known.add(normal(path))
        if folder_of(path):
            known.add(normal(folder_of(path)))
        if plans[path][1] == "home":
            known.update(("/", "/index.html"))
    site.known, site.outside = known, 0
    slugs, taken, n_alias = set(), 0, 0
    home_html, settings, chrome = None, None, None
    built, slug_at, rows, uneven, unlabelled = [], {}, [], [], 0
    try:
        for path in wanted:
            h = pages_html[path]
            kind, slug = plans[path]
            if slug[:60] in slugs:
                taken += 1
                continue
            slugs.add(slug[:60])
            if kind == "chapter":
                page, head, info = chapter_page(site, path, h)
            else:
                page, head, info = simple_page(site, path, slug, h)
                if not path.startswith("/library/") and slug != "home":
                    info["course"] = "site pages"
            pages.append(page)
            built.append((path, slug, page))
            slug_at[normal(path)] = page["slug"]
            if folder_of(path):
                slug_at[normal(folder_of(path))] = page["slug"]
            if slug == "home":
                slug_at["/"] = slug_at["/index.html"] = "home"
            r = rep.setdefault(info["course"], {"pages": 0, "formulas": 0, "dropped_links": 0})
            r["pages"] += 1
            r["formulas"] += info["formulas"]
            r["dropped_links"] += info["dropped_links"]
            data = {"address": path, "title": head["title"], "description": head["description"]}
            for field in ("canonical", "jsonld"):
                if head[field]:
                    data[field] = head[field]
            seed.append({"type": "seo_meta", "key": "meta-" + page["slug"], "data": data})
            if slug == "home":
                home_html = h
                continue
            old = [("alias-" + page["slug"], normal(path))]
            if folder_of(path):
                old.append(("alias-" + page["slug"] + "-folder", normal(folder_of(path))))
            for key, alias_path in old:
                seed.append({"type": "alias", "key": key,
                             "data": {"path": alias_path, "kind": "page", "target": page["slug"]}})
                n_alias += 1
        if home_html:
            settings, chrome = chrome_of(site, home_html, PRIMARY)
        outside = site.outside
        if english:
            rows, uneven, unlabelled = translations_of(site, pages_html, built, slug_at, chrome)
    finally:
        site.known, site.outside = None, 0
    pack = {
        "id": "course-site", "version": 1,
        "modules": ["seo", "aliases"],
        "theme": {"preset": "custom", "primary": PRIMARY, "accent": "#C8553D", "type_pair": "vazirmatn",
                  "roundness": "soft", "density": "comfortable", "motion": "subtle", "derivation_version": 1},
        "pages": pages, "posts": [], "seed": seed,
    }
    if settings:
        pack["site"], pack["chrome"] = settings, chrome
    if english:
        pack["languages"], pack["translations"] = {"base": "fa", "enabled": ["en"]}, rows
        # An alias cannot stand under a language prefix, so each old English
        # address is sent on to the translated page.
        pack["modules"].append("redirects")
        translated = {r["target"].removeprefix("page:") for r in rows}
        for path, slug, page in built:
            if page["slug"] in translated:
                old, new = ("/en/index.html", "/en") if slug == "home" else (english_path(path), "/en/" + page["slug"])
                seed.append({"type": "redirects_rule", "key": "en-" + page["slug"],
                             "data": {"from": normal(old), "to": new, "kind": "moved"}})
        left["language"] -= sum(1 for r in rows if r["target"].startswith("page:"))
    lines = [f"pages {len(pages)}, aliases {n_alias}, atlas pages left out {left['atlas']}",
             f"pages in another language left out {left['language']}",
             f"other addresses left out {left['other']}, pages left out because their slug was taken {taken}",
             f"links left pointing at the original {outside}"]
    for c, r in sorted(rep.items()):
        lines.append(f"{c}: {r['pages']} pages, {r['formulas']} formulas, {r['dropped_links']} links dropped")
    if english:
        lines.append(f"English pages {sum(1 for r in rows if r['target'].startswith('page:'))}, "
                     f"left out because the two copies split differently {len(uneven)}")
        lines.append(f"menu labels left in Persian: {unlabelled}")
    return pack, "\n".join(lines) + "\n"


def normal(path):
    """The stored form of an alias path: readable, lower-case, no trailing slash."""
    p = unquote(path).lower()
    return p.rstrip("/") or "/"


def discover(base):
    """Every address of the sitemap; `build` says which ones it imports."""
    status, xml = fetch(base + "/sitemap.xml")
    return sorted({urlparse(u).path or "/" for u in re.findall(r"<loc>(.*?)</loc>", xml)})


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--base", default="https://farzanica.ir")
    ap.add_argument("--out", required=True)
    ap.add_argument("--from-dir", help="read saved pages from this folder (path with / as __)")
    ap.add_argument("--limit", type=int, default=0)
    ap.add_argument("--cache", help="keep fetched pages in this folder and reuse them")
    ap.add_argument("--english", action="store_true",
                    help="also read /en/ copies and write translations.json for `karb translations import`")
    ap.add_argument("--delay", type=float, default=0.3, help="seconds to wait after each page fetched")
    a = ap.parse_args(argv)
    site = Site(a.base)
    pages_html = {}
    if a.from_dir:
        for f in os.listdir(a.from_dir):
            if f.endswith(".html"):
                name = f[:-5].replace("__", "/")
                pages_html[f"/{name}.html" if name else "/"] = open(os.path.join(a.from_dir, f), encoding="utf-8").read()
    else:
        paths = discover(a.base)
        if a.limit:
            paths = paths[: a.limit]
        if a.cache:
            os.makedirs(a.cache, exist_ok=True)
        wanted_en = {english_path(p) for p in paths if plan(p)[0] == "page"} if a.english else set()
        for p in paths:
            if plan(p)[0] not in ("chapter", "page") and p not in wanted_en:
                pages_html[p] = ""  # counted in the report, never fetched
                continue
            cached = os.path.join(a.cache, p.strip("/").replace("/", "__") + ".html") if a.cache else None
            if cached and os.path.exists(cached):
                pages_html[p] = open(cached, encoding="utf-8").read()
                continue
            s, h = fetch(a.base + p)
            if s == 200:
                pages_html[p] = h
                if cached:
                    open(cached, "w", encoding="utf-8").write(h)
            else:
                sys.stderr.write(f"not fetched ({s}): {p}\n")
            time.sleep(a.delay)
    pack, report = build(site, pages_html, english=a.english)
    rows = pack.pop("translations", None)
    os.makedirs(a.out, exist_ok=True)
    with open(os.path.join(a.out, "pack.json"), "w", encoding="utf-8") as f:
        json.dump(pack, f, ensure_ascii=False, indent=1)
    if rows is not None:
        with open(os.path.join(a.out, "translations.json"), "w", encoding="utf-8") as f:
            json.dump(rows, f, ensure_ascii=False, indent=1)
    with open(os.path.join(a.out, "report.txt"), "w", encoding="utf-8") as f:
        f.write(report)
    sys.stdout.write(report)


if __name__ == "__main__":
    main()
