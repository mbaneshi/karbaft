"""Validate content-plan CSVs. Usage (from the repo root): python3 -I tools/content-plan/validate.py data/business/content-plan/*.csv"""
import csv, re, sys

COLS = ["id","category","cluster","title_fa","title_en","slug","subject","atlas_refs","persona","market",
        "languages","stage","intent","keyword_fa","keyword_en","problem","solution","tiers","claim_status",
        "capabilities","cta","priority","status","notes"]
ENUM = {
    "stage": {"awareness","problem","education","solution","evaluation","comparison","demo","pricing","purchase","onboarding","adoption","expansion"},
    "intent": {"informational","commercial","transactional","navigational"},
    "claim_status": {"available","coming","vision"},
    "cta": {"demo","quote","consult","trial","read-next"},
    "priority": {"P0","P1","P2","P3"},
    "status": {"planned","briefed","drafted","reviewed","approved","published"},
    "category": {"industries","agents","workflows","features","countries","web-types","organisations","business-models","comparisons","integrations","localisation"},
}
CAPS = None
def caps(path="docs/roadmap/matrix.csv"):
    global CAPS
    if CAPS is None:
        with open(path, encoding="utf-8") as f:
            CAPS = {r["id"] for r in csv.DictReader(f)}
    return CAPS

errors = 0
seen_ids, seen_slugs, seen_titles = set(), set(), set()
for p in sys.argv[1:]:
    with open(p, encoding="utf-8", newline="") as f:
        r = csv.reader(f)
        header = next(r)
        if header != COLS:
            print(f"{p}: bad header"); errors += 1; continue
        n = 0
        for i, row in enumerate(r, start=2):
            n += 1
            if len(row) != len(COLS):
                print(f"{p}:{i}: {len(row)} columns"); errors += 1; continue
            d = dict(zip(COLS, row))
            for k, allowed in ENUM.items():
                if d[k] not in allowed:
                    print(f"{p}:{i}: {k}={d[k]!r}"); errors += 1
            if not re.fullmatch(r"art:\d{4}", d["id"]): print(f"{p}:{i}: id {d['id']}"); errors += 1
            for key, seen in (("id", seen_ids), ("slug", seen_slugs), ("title_en", seen_titles)):
                v = d[key].strip().lower()
                if v in seen: print(f"{p}:{i}: duplicate {key} {d[key]!r}"); errors += 1
                seen.add(v)
            if not re.fullmatch(r"[a-z0-9]+(-[a-z0-9]+)*", d["slug"]): print(f"{p}:{i}: slug {d['slug']!r}"); errors += 1
            if not d["solution"].startswith("sol:"): print(f"{p}:{i}: solution {d['solution']!r}"); errors += 1
            for t in d["tiers"].split(";"):
                if not re.fullmatch(r"T[0-8]", t): print(f"{p}:{i}: tier {t!r}"); errors += 1
            for c in filter(None, d["capabilities"].split(";")):
                if not c.startswith("cap:") or c[4:] not in caps(): print(f"{p}:{i}: capability {c!r}"); errors += 1
            for ref in filter(None, d["atlas_refs"].split(";")):
                if not re.fullmatch(r"(arch|fam|pack|cap|feat|ind|geo|lang|org|dept|bm|web|wf|agent|sol|prod|tier):[A-Za-z0-9._\-]+", ref):
                    print(f"{p}:{i}: atlas_ref {ref!r}"); errors += 1
            if not (d["market"] == "global" or re.fullmatch(r"geo:[a-z]{2}(-[a-z0-9]{1,3})?", d["market"])):
                print(f"{p}:{i}: market {d['market']!r}"); errors += 1
            for t in d["title_fa"], d["title_en"], d["subject"], d["problem"]:
                if not t.strip(): print(f"{p}:{i}: empty field"); errors += 1; break
        print(f"{p}: {n} rows")
print("OK" if errors == 0 else f"{errors} errors")
sys.exit(1 if errors else 0)
