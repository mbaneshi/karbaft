"""Validate content-plan CSVs. Usage (from the repo root): python3 -I tools/content-plan/validate.py data/business/content-plan/*.csv"""
import csv, re, sys

COLS = ["id","category","cluster","title_fa","title_en","slug","subject","atlas_refs","persona","market",
        "languages","stage","intent","keyword_fa","keyword_en","problem","solution","tiers","claim_status",
        "capabilities","cta","priority","status","notes",
        "products","evidence","demo","review","persona_id","problem_id"]
ENUM = {
    "stage": {"awareness","problem","education","solution","evaluation","comparison","demo","pricing","purchase","onboarding","adoption","expansion"},
    "intent": {"informational","commercial","transactional","navigational"},
    "claim_status": {"available","coming","vision"},
    "cta": {"demo","quote","consult","trial","read-next","waitlist"},
    "priority": {"P0","P1","P2","P3"},
    "status": {"planned","briefed","drafted","reviewed","approved","published"},
    "category": {"industries","agents","workflows","features","countries","web-types","organisations","business-models","comparisons","integrations","localisation"},
    "review": {"stable","product","market","price","law"},
}
# Broad ids kept only as hub pages (category, website type or lane), not solutions. A row may still
# point to one when it has no narrower destination. Pilot lesson A (data/business/pilots/README.md).
HUBS = {"sol:professional-site","sol:ai-workforce","sol:business-os","sol:multilingual-site","sol:automation","sol:foreign-lane-site"}
# Demos that are live and linked from karbaft.ir (/demo). No demo registry exists yet (pilots README, C).
DEMOS = {"demo:dental","demo:salon","demo:mobile-shop","demo:handicrafts"}
RANK = {"available": 2, "coming": 1, "vision": 0}

def ids(path, col="id"):
    with open(path, encoding="utf-8") as f:
        return {r[col] for r in csv.DictReader(f)}
CAPS = ids("docs/roadmap/matrix.csv")
UNITS = ids("data/business/pricing/units.csv")
SOLS = ids("data/business/solutions.csv")
SRCS = ids("data/business/intelligence/sources.csv")
with open("data/business/features.csv", encoding="utf-8") as f:
    FEATS = {r["id"]: r["claim_status"] for r in csv.DictReader(f)}

errors = 0
def err(msg):
    global errors
    print(msg); errors += 1

seen_ids, seen_slugs, seen_titles = set(), set(), set()
for p in sys.argv[1:]:
    with open(p, encoding="utf-8", newline="") as f:
        r = csv.reader(f)
        header = next(r)
        if header != COLS:
            err(f"{p}: bad header"); continue
        n = 0
        for i, row in enumerate(r, start=2):
            n += 1
            if len(row) != len(COLS):
                err(f"{p}:{i}: {len(row)} columns"); continue
            d = dict(zip(COLS, row))
            for k, allowed in ENUM.items():
                if d[k] not in allowed: err(f"{p}:{i}: {k}={d[k]!r}")
            if not re.fullmatch(r"art:x?\d{4}", d["id"]): err(f"{p}:{i}: id {d['id']}")
            for key, seen in (("id", seen_ids), ("slug", seen_slugs), ("title_en", seen_titles)):
                v = d[key].strip().lower()
                if v in seen: err(f"{p}:{i}: duplicate {key} {d[key]!r}")
                seen.add(v)
            if not re.fullmatch(r"[a-z0-9]+(-[a-z0-9]+)*", d["slug"]): err(f"{p}:{i}: slug {d['slug']!r}")
            if d["solution"] not in SOLS and d["solution"] not in HUBS:
                err(f"{p}:{i}: solution {d['solution']!r} not in solutions.csv or the hub list")
            for t in d["tiers"].split(";"):
                if not re.fullmatch(r"T[0-8]", t): err(f"{p}:{i}: tier {t!r}")
            for c in filter(None, d["capabilities"].split(";")):
                if not c.startswith("cap:") or c[4:] not in CAPS: err(f"{p}:{i}: capability {c!r}")
            for ref in filter(None, d["atlas_refs"].split(";")):
                if not re.fullmatch(r"(arch|fam|pack|cap|feat|ind|geo|lang|org|dept|bm|web|wf|agent|sol|prod|tier):[A-Za-z0-9._\-]+", ref):
                    err(f"{p}:{i}: atlas_ref {ref!r}")
            if not (d["market"] == "global" or re.fullmatch(r"geo:[a-z]{2}(-[a-z0-9]{1,3})?", d["market"])):
                err(f"{p}:{i}: market {d['market']!r}")
            for t in d["title_fa"], d["title_en"], d["subject"], d["problem"]:
                if not t.strip(): err(f"{p}:{i}: empty field"); break
            for u in filter(None, d["products"].split(";")):
                if u not in UNITS: err(f"{p}:{i}: product {u!r} not in units.csv")
            feats = []
            for e in filter(None, d["evidence"].split(";")):
                if e.startswith("feat:"):
                    if e not in FEATS: err(f"{p}:{i}: evidence {e!r} not in features.csv")
                    else: feats.append(e)
                elif e.startswith("src:"):
                    if e not in SRCS: err(f"{p}:{i}: evidence {e!r} not in sources.csv")
                else:
                    err(f"{p}:{i}: evidence {e!r} (feat: or src: only)")
            if d["demo"] and d["demo"] not in DEMOS: err(f"{p}:{i}: demo {d['demo']!r} is not a live demo")
            if d["persona_id"] and not re.fullmatch(r"persona:[a-z0-9-]+", d["persona_id"]): err(f"{p}:{i}: persona_id {d['persona_id']!r}")
            if d["problem_id"] and not re.fullmatch(r"prob:[a-z0-9-]+", d["problem_id"]): err(f"{p}:{i}: problem_id {d['problem_id']!r}")
            # Claim rule (2026-12-18): a row may not promise more than its best evidence feature.
            if d["claim_status"] in RANK and "no product claim" not in d["notes"]:
                best = max((RANK[FEATS[e]] for e in feats), default=-1)
                if RANK[d["claim_status"]] > max(best, 0):
                    err(f"{p}:{i}: claim_status {d['claim_status']} is above its evidence (best {['vision','coming','available'][best] if best >= 0 else 'none'})")
        print(f"{p}: {n} rows")
print("OK" if errors == 0 else f"{errors} errors")
sys.exit(1 if errors else 0)
