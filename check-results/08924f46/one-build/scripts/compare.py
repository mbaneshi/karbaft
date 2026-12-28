#!/usr/bin/env python3
"""compare.py <programs.json> <baseline.log of cargo test> <out folder> <scenario>...
Results by name: <package> <kind> <program> <test> <ok|FAILED|ignored>."""
import json, os, re, sys

programs = json.load(open(sys.argv[1]))["tests"]
info = {os.path.basename(e): f"{p} {k} {n}" for p, e, k, n in programs}
baseline, out, scenarios = sys.argv[2], sys.argv[3], sys.argv[4:]
LINE = re.compile(r"^test (.+?) \.\.\. (ok|FAILED|ignored)", re.M)
SUM = re.compile(r"^test result: .*?(\d+) passed; (\d+) failed; (\d+) ignored", re.M)


def parse(text):
    tests = {m.group(1): m.group(2) for m in LINE.finditer(text)}
    sums = SUM.findall(text)
    said = [sum(int(s[i]) for s in sums) for i in range(3)] if sums else None
    return tests, said


def table(texts, exits):
    rows, problems = {}, []
    for exe, label in info.items():
        if exe not in texts:
            problems.append(f"{label}: did not run")
            continue
        tests, said = parse(texts[exe])
        got = [sum(v == s for v in tests.values()) for s in ("ok", "FAILED", "ignored")]
        if said and said != got:
            problems.append(f"{label}: summary says {said}, names read {got}")
        if not said:
            problems.append(f"{label}: no summary line (exit {exits.get(exe)}), {len(tests)} names read")
        for t, v in tests.items():
            rows[f"{label} {t}"] = v
    return rows, problems


def save(name, rows, problems):
    with open(os.path.join(out, name + ".tests.txt"), "w") as f:
        f.writelines(f"{k} {v}\n" for k, v in sorted(rows.items()))
    c = {s: sum(v == s for v in rows.values()) for s in ("ok", "FAILED", "ignored")}
    print(f"{name}: {len(rows)} names, {c}")
    for p in problems:
        print("   ", p)


parts = re.split(r"^ +Running .*?\(.*/([^/)]+)\)\n", open(baseline, errors="replace").read(), flags=re.M)
base, problems = table(dict(zip(parts[1::2], parts[2::2])), {})
save("baseline", base, problems)
for s in scenarios:
    runs = json.load(open(os.path.join(out, s, "runs.json")))
    exits = {os.path.basename(r["exe"]): r["exit"] for r in runs["programs"]}
    texts = {e: open(os.path.join(out, s, e + ".log"), errors="replace").read() for e in exits}
    rows, problems = table(texts, exits)
    save(s, rows, problems)
    diff = []
    for k in sorted(set(base) | set(rows)):
        if base.get(k) != rows.get(k):
            diff.append(f"{k}: cargo={base.get(k, 'absent')} carried={rows.get(k, 'absent')}")
    with open(os.path.join(out, s + ".diff.txt"), "w") as f:
        f.writelines(d + "\n" for d in diff)
    bad = [r for r in runs["programs"] if r["exit"] != 0]
    print(f"  {s}: wall {runs['wall']} s, {len(bad)} programs ended not 0, {len(diff)} names differ from cargo")
