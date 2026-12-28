#!/usr/bin/env python3
"""2026-12-28-v0.18.37-check.py TREE OUT: over the pages the capture script kept, for "up" (1) and "direct" (4): a page whose visible words
differ must be /blog or a post, the page without the release's three additions (a day, a summary, the way back
to the list) must show exactly the old words, and every old word must be there in the same order. A summary must
be words of its post. Also says, for "back" (2) and "restore" (3), whether every page is byte for byte the same
(after the normalising there-and-back itself does)."""
import pickle, re, sys
from pathlib import Path
tree, out = Path(sys.argv[1]), Path(sys.argv[2])
sys.dont_write_bytecode = True
sys.path.insert(0, str(tree / "scripts"))
from upgrade_owner import visible

PACKS = "dental dental-leads engineering handicrafts law-office mobile-shop one-page professional restaurant salon showcase".split()
DIGITS = "[۰-۹]"
DAY = rf'(?:<bdi>)?<time datetime="\d{{4}}-\d\d-\d\d">\s*{DIGITS}{{1,2}} [آ-ی]+ {DIGITS}{{4}}\s*</time>(?:</bdi>)?'
IN_LIST = rf'\s*<span class="muted">\s*{DAY}\s*</span>'
SUMMARY = rf'(?:(?<=</time></span>)|(?<=</time></bdi></span>))\s*<p class="muted">([^<]*)</p>(?=\s*</li>)'
ON_POST = rf'\s*<p class="muted">\s*{DAY}\s*</p>'
BACK = r'\s*<p>\s*<a href="/blog">\s*همهٔ نوشته‌ها\s*</a>\s*</p>(?=\s*</article>)'

def in_order(old, new):
    rest = iter(new.split())
    return all(w in rest for w in old.split())

total = {"looked": 0, "same": 0, "added": 0, "other": []}
added_pages, kinds = {}, {"day in list": 0, "summary": 0, "day on post": 0, "way back": 0}
identical = {}
for pack in PACKS:
    for n, name in ((1, "up"), (2, "back"), (3, "restore"), (4, "direct")):
        file = out / f"{pack}-{n}.pickle"
        if not file.exists():
            total["other"].append(f"{pack} {name}: not captured"); continue
        first, second = pickle.loads(file.read_bytes())
        if n in (2, 3):
            identical[pack, name] = (first == second, len(first), len(second))
            continue
        old, new = (first, second) if name == "up" else (second, first)
        for path in sorted(set(old) | set(new)):
            total["looked"] += 1
            where = f"{pack} {name} {path}"
            if path not in old or path not in new or old[path][0] != new[path][0]:
                total["other"].append(where + ": page or status differs"); continue
            a, b = old[path][1], new[path][1]
            if visible(a) == visible(b):
                total["same"] += 1; continue
            if not (path == "/blog" or path.startswith("/blog/")):
                total["other"].append(where + ": words differ outside the blog"); continue
            why, left, found = [], b, {}
            if path == "/blog":
                for summary, post in [(m.group(1), None) for m in re.finditer(SUMMARY, b)]:
                    item = b[:b.find(summary)].rsplit("<li>", 1)[1]
                    href = re.search(r'href="(/blog/[^"]+)"', item).group(1)
                    page = new.get(__import__("urllib.parse").parse.unquote(href))
                    words = summary.removesuffix("…")
                    if not page or visible(f"<p>{words}</p>") not in visible(page[1]):
                        why.append(f"a summary that is not in {href}")
                left, found["summary"] = re.subn(SUMMARY, "", left)
                left, found["day in list"] = re.subn(IN_LIST, "", left)
            else:
                left, found["day on post"] = re.subn(ON_POST, "", left)
                left, found["way back"] = re.subn(BACK, "", left)
            if not in_order(visible(a), visible(b)): why.append("an old word is missing or moved")
            if visible(left) != visible(a): why.append("words besides a day, a summary and the way back")
            if why:
                total["other"].append(where + ": " + "; ".join(why)); continue
            total["added"] += 1
            added_pages.setdefault((name, "/blog (list)" if path == "/blog" else "post"), []).append(where)
            for k, v in found.items(): kinds[k] += v

print(f"up and direct: {total['looked']} pages looked at; {total['same']} with the same words; "
      f"{total['added']} with additions only; {len(total['other'])} with anything else")
for (name, kind), pages in sorted(added_pages.items()): print(f"  additions only, {name}, {kind}: {len(pages)}")
print("  added pieces taken out before comparing: " + ", ".join(f"{k} {v}" for k, v in kinds.items()))
for x in total["other"]: print("  ANYTHING ELSE: " + x)
for name in ("back", "restore"):
    rows = [(p, identical.get((p, name))) for p in PACKS]
    bad = [p for p, r in rows if not r or not r[0]]
    print(f"{name}: identical in {len(PACKS) - len(bad)} of {len(PACKS)} packs ({sum(r[1] for _, r in rows if r)} pages)" + (f"; NOT in {bad}" if bad else ""))
