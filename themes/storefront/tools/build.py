#!/usr/bin/env python3
"""Compose a deployable theme from the generic package plus one site overlay.

  build.py --engine-themes <karbaft>/themes/default --site <site dir> --out <dir>

Writes <out>/active/ (a ready `themes/active`), <out>/pack/ (the site's pack, if any),
<out>/MANIFEST.json (sha256 of every file) and <out>/<theme>-<site>-<version>.tar.gz.
Fails if the generic package contains any term listed in <site>/leakcheck.txt.
"""
import argparse, hashlib, json, pathlib, re, shutil, sys, tarfile, tomllib

ap = argparse.ArgumentParser()
ap.add_argument("--engine-themes", required=True); ap.add_argument("--site", required=True); ap.add_argument("--out", required=True)
a = ap.parse_args()
pkg = pathlib.Path(__file__).resolve().parent.parent
site, out, eng = pathlib.Path(a.site), pathlib.Path(a.out), pathlib.Path(a.engine_themes)
meta = tomllib.loads((pkg / "theme.toml").read_text())
smeta = tomllib.loads((site / "site.toml").read_text()) if (site / "site.toml").exists() else {}

# 1. the generic package must carry no client text
terms = [t.strip() for t in (site / "leakcheck.txt").read_text().splitlines() if t.strip()] if (site / "leakcheck.txt").exists() else []
bad = [(str(p.relative_to(pkg)), t) for p in pkg.rglob("*") if p.is_file() and "tools" not in p.parts for t in terms if t in p.read_text(errors="ignore")]
if bad: sys.exit("LEAK: client text in the generic package: " + ", ".join(f"{f}:{t}" for f, t in bad))

# 2. assemble
if out.exists(): shutil.rmtree(out)
act = out / "active"; act.mkdir(parents=True)
for p in pkg.rglob("*"):
    r = p.relative_to(pkg)
    if p.is_file() and r.parts[0] not in ("tools", "css", "site") and r.name != "README.md": (act / r).parent.mkdir(parents=True, exist_ok=True); shutil.copy2(p, act / r)
if (site / "static").exists(): shutil.copytree(site / "static", act / "static", dirs_exist_ok=True)

# 3a. inline the site data. The engine loads only template names it already knows, so a partial
#     cannot be imported: the marker is replaced by the site's `{% set d = {...} %}` instead.
dfile = site / "site/data.html"
data = re.sub(r"\{#-.*?-#\}\s*", "", (dfile if dfile.exists() else pkg / "site/data.html").read_text(), flags=re.S).strip()
for p in act.rglob("*.html"):
    s = p.read_text()
    if "{#@site-data#}" in s: p.write_text(s.replace("{#@site-data#}", data))

# 3. base.html = engine default + look.css + site tokens
site_css = sorted((site / "css").glob("*.css"), key=lambda f: (f.name != "tokens.css", f.name)) if (site / "css").exists() else []
css = (pkg / "css/look.css").read_text() + "\n" + "\n".join(f.read_text() for f in site_css)
base = (eng / "base.html").read_text()
marker = "</style>\n{%- if theme.look %}"
if base.count(marker) != 1: sys.exit("engine base.html changed: injection marker not found exactly once")
(act / "base.html").write_text(base.replace(marker, "</style>\n<style>" + css + "</style>\n{%- if theme.look %}"))
if (site / "pack").exists(): shutil.copytree(site / "pack", out / "pack")

# 4. manifest + archive
files = sorted(p for p in act.rglob("*") if p.is_file())
man = {"theme": meta["name"], "theme_version": meta["version"], "site": site.name, "engine": meta.get("engine"),
       "files": {str(p.relative_to(act)): hashlib.sha256(p.read_bytes()).hexdigest() for p in files}}
(out / "MANIFEST.json").write_text(json.dumps(man, indent=1))
tgz = out / f"{meta['name']}-{site.name}-{meta['version']}.tar.gz"
with tarfile.open(tgz, "w:gz") as t: t.add(act, arcname="active"); t.add(out / "MANIFEST.json", arcname="MANIFEST.json")
print(f"ok: {len(files)} files, {tgz.name} {tgz.stat().st_size//1024} KiB")
