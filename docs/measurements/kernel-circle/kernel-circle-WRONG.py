# WRONG. Kept only to show the fault; do not use its numbers.
# Its string rule stops at a backslash before a line end, reads one string as two and from there on
# takes code for text: 16 references between areas were missed (found by session 3, 28 December 2026).
#!/usr/bin/env python3
"""How much of the kernel is one circle of areas that need each other.

  python3 -I kernel-circle.py REF [REF...]   an area is a top-level file or folder of crates/core/src
Counts references in code by crate::, super:: from a top-level file, and names lib.rs re-exports.
Comments and `#[cfg(test)] mod` at the end of a file are left out. An approximation: no macro is expanded."""
import subprocess, re, sys, collections
P = "crates/core/src/"
def git(*a): return subprocess.run(["git", *a], capture_output=True, text=True, check=True).stdout
def names(body):
    d, w, out = 0, "", []
    for ch in body + ",":
        d += (ch == "{") - (ch == "}")
        if ch == "," and d == 0: out.append(w); w = ""
        else: w += ch
    return [m[1] for m in (re.match(r"\s*(\w+)", x) for x in out) if m]
def load(ref):
    lines, refs, lib = collections.Counter(), [], ""
    for f in git("ls-tree", "-r", "--name-only", ref, P).split():
        if not f.endswith(".rs"): continue
        parts = f[len(P):].split("/"); area = parts[0].removesuffix(".rs"); t = git("show", f"{ref}:{f}")
        lines[area] += t.count("\n")
        t = re.split(r"\n#\[cfg\(test\)\]\s*\n(?:pub )?mod \w+ \{", t)[0]
        t = re.sub(r"//[^\n]*", "", t); t = re.sub(r'"(?:\\.|[^"\\])*"', lambda m: '"' + "\n" * m[0].count("\n") + '"', t)
        if area == "lib": lib = t; continue
        up = r"super::" if len(parts) == 1 else r"super::super::" if len(parts) == 2 and parts[1] != "mod.rs" else r"super::" if parts[-1] == "mod.rs" and len(parts) == 2 else r"\0"
        for m in re.finditer(rf"(?:\bcrate::|(?<![\w:]){up})(?:(\w+)|\{{)", t):
            at = f"{f[len(P):]}:{t.count(chr(10), 0, m.start()) + 1}"
            if m[1]: refs.append((area, m[1], at)); continue
            i, d = m.end(), 1
            while d and i < len(t): d += (t[i] == "{") - (t[i] == "}"); i += 1
            refs += [(area, n, at) for n in names(t[m.end():i - 1])]
    rx = {}
    for a, b in re.findall(r"pub(?:\(crate\))? use (?:crate::|self::)?(\w+)::(\{.*?\}|[\w:]+)\s*;", lib, re.S):
        for n in re.findall(r"\w+", b): rx.setdefault(n, a)
    W = collections.defaultdict(list)
    for a, n, at in refs:
        n = n if n in lines else rx.get(n)
        if n in lines and n not in (a, "lib") and at not in W[a, n]: W[a, n].append(at)
    del lines["lib"]
    return lines, {k: v for k, v in W.items() if v}
def circles(nodes, E):
    adj, rad = collections.defaultdict(set), collections.defaultdict(set)
    for a, b in E: adj[a].add(b); rad[b].add(a)
    def r(s, A):
        seen, st = {s}, [s]
        while st:
            for y in A[st.pop()] - seen: seen.add(y); st.append(y)
        return seen
    out, left = [], set(nodes)
    while left:
        m = next(iter(left)); c = r(m, adj) & r(m, rad); left -= c
        if len(c) > 1: out.append(c)
    return out
for ref in sys.argv[1:]:
    lines, W = load(ref); size = lambda s: sum(lines[x] for x in s); total = sum(lines.values())
    def worst(E):
        c = circles(lines, E); return (sum(size(x) for x in c), max(c, key=size) if c else set())
    E = set(W); all_, S = worst(E)
    print(f"{ref}: {total} lines, {all_} of them in a circle ({100 * all_ // total} %), {len(S)} areas in the largest")
    if ref != sys.argv[1]: continue
    n = refs = 0
    while all_ and n < 40:
        inS = [e for c in circles(lines, E) for e in E if e[0] in c and e[1] in c]
        best = max(inS, key=lambda e: ((all_ - worst(E - {e})[0]) / len(W[e]), -len(W[e]), e))
        E.discard(best); n += 1; refs += len(W[best]); all_, S = worst(E)
        print(f"  cut {n:2} {best[0]} -> {best[1]} ({len(W[best])} places: {', '.join(W[best][:4])}): {all_} left in a circle")
    print(f"  {n} edges, {refs} places in all")
