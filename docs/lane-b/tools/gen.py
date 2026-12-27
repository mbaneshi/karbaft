#!/usr/bin/env python3
"""Writes three showcases (pack.json + drawn pictures as SVG) under the repo's showcases/."""
import json, itertools, pathlib, sys
root = pathlib.Path(sys.argv[1])
n = itertools.count()
def b(type_, props=None, style=None, children=None, variant=None, id=None):
    x = {"id": id or f"b{next(n)}", "type": type_, "props": props or {}}
    if style: x["style"] = style
    if variant: x["variant"] = variant
    if children is not None: x["children"] = children
    return x
H = lambda text, level=2, **s: b("heading", {"text": text, "level": level}, s or None)
P = lambda text, variant=None, **s: b("paragraph", {"text": text}, s or None, variant=variant)
BTN = lambda label, href, kind="primary": b("button", {"label": label, "href": href, "kind": kind})
ROW = lambda *c, **s: b("stack", {}, {"direction": "row", "gap": "s", "align": "center", **s}, list(c))
STACK = lambda *c, **s: b("stack", {}, {"gap": "s", **s}, list(c))
GRID = lambda cols, *c, **s: b("grid", {}, {"columns": cols, "gap": "l", **s}, list(c))
BOX = lambda *c, props=None, **s: b("box", props, s, list(c))
IMG = lambda src, alt, variant=None, caption=None: b("image", {"image_src": "media/" + src, "image_alt": alt, **({"caption": caption} if caption else {})}, variant=variant)
def S(*blocks, id=None, **kw):
    s = {"blocks": list(blocks), **kw}
    if id: s["id"] = id; s["anchor"] = id
    return s
def site(name, modules, lang, theme, chrome, sections, title, seed=None):
    t = {"preset": "custom", "derivation_version": 1, **theme}
    p = {"id": name, "version": 1, "layout": True, "modules": modules}
    if lang != "fa": p["languages"] = {"base": lang, "enabled": []}
    p.update({"theme": t, "site": {"show_tagline": True, **title}, "phone": {"fold_menu": True}, "chrome": chrome, "posts": [],
              "pages": [{"slug": "home", "title": {"fa": "خانه", "en": "Home", "ar": "الرئيسية"}[lang], "published": True, "doc": {"sections": sections}}]})
    if seed: p["seed"] = seed
    d = root / name
    (d / "media").mkdir(parents=True, exist_ok=True)
    (d / "pack.json").write_text(json.dumps(p, ensure_ascii=False, indent=1) + "\n")
def svg(name, file, w, h, body):
    d = root / name / "media"; d.mkdir(parents=True, exist_ok=True)
    (d / (file + ".svg")).write_text(f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">{body}</svg>')

exec((pathlib.Path(__file__).with_name('sites.py')).read_text())
