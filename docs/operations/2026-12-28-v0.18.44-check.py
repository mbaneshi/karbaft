#!/usr/bin/env python3
"""2026-12-28-v0.18.44-check.py OUT [PACK ...]: over the pages the capture script kept, for up, back, restore,
direct and up-again: every page (status and body, after there-and-back's own normalising) and every file the
pages load (status and digest) must be the same. Also counts the pages whose bytes as served differ, and by
which normalising step; only a one-time token or a nonce may differ.
No difference is expected between these two versions on the packs, so nothing is taken out. Names every difference; exit 0 only when there is none and nothing is missing."""
import pickle, re, sys
from pathlib import Path
out = Path(sys.argv[1])
PACKS = sys.argv[2:] or "dental dental-leads engineering handicrafts law-office mobile-shop one-page professional restaurant salon showcase".split()
NAMES = ("up", "back", "restore", "direct", "up-again")
STEPS = (("one-time token", r'(name="(?:token|qv|key|_csrf)" value=")[^"]*'), ("nonce", r'(nonce=")[^"]*'),
         ("asset ?v=", r"(\?v=)"))

findings, total = [], {n: [0, 0, 0, 0] for n in NAMES}  # packs, pages, pages whose served bytes differ, files
why = {}
for pack in PACKS:
    for name in NAMES:
        file = out / f"{pack}-{name}.pickle"
        if not file.exists(): findings.append(f"{pack} {name}: not captured"); continue
        (pa, aa), (pb, ab), ra, rb = pickle.loads(file.read_bytes())
        t = total[name]; t[0] += 1
        for path in sorted(set(pa) | set(pb)):
            t[1] += 1
            where = f"{pack} {name} {path}"
            if path not in pa or path not in pb: findings.append(where + ": on one side only"); continue
            if pa[path] != pb[path]:
                (s, a), (u, b) = pa[path], pb[path]
                at = next((i for i, (x, y) in enumerate(zip(a, b)) if x != y), min(len(a), len(b)))
                findings.append(where + (f": status {s} -> {u}" if s != u else "") +
                                (f": body differs at {at}: «{a[max(0, at - 40):at + 60]}» / «{b[max(0, at - 40):at + 60]}»" if a != b else ""))
            if ra[path] != rb[path]:
                t[2] += 1
                a, b, used = ra[path][1], rb[path][1], []
                for label, pattern in STEPS:
                    if [m.group(0) for m in re.finditer(pattern + r'[^"&\s>]*', a)] != [m.group(0) for m in re.finditer(pattern + r'[^"&\s>]*', b)]:
                        used.append(label)
                    a, b = (re.sub(pattern + r'[^"&\s>]*', r"\1X", v) for v in (a, b))
                if a != b: used.append("something else (CSS comment or content)")
                key = (name, " + ".join(used))
                why[key] = why.get(key, 0) + 1
                if set(used) - {"one-time token", "nonce"}: findings.append(f"{where}: served bytes differ by {key[1]}")
        for path in sorted(set(aa) | set(ab)):
            t[3] += 1
            if path not in aa or path not in ab or aa[path][:2] != ab[path][:2]:
                findings.append(f"{pack} {name} file {path}: {aa.get(path, ('-', '-'))[:2]} -> {ab.get(path, ('-', '-'))[:2]}")
for name in NAMES:
    packs, pages, raw, files = total[name]
    print(f"{name}: {packs} packs, {pages} pages, {files} files; served bytes differ on {raw} pages")
for (name, label), n in sorted(why.items()): print(f"  served bytes, {name}: {n} pages differ by {label}")
print(f"differences after normalising, or missing: {len(findings)}")
for f in findings: print("  FINDING: " + f)
sys.exit(1 if findings else 0)
