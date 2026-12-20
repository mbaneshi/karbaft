"""Generates derived markdown/CSV. Do not hand-edit outputs."""
import os,sys
HERE=os.path.dirname(os.path.abspath(__file__))
D=os.path.join(HERE,"..","data")
R=os.path.join(HERE,"..")
OUTJSON=os.path.join(HERE,"greedy_order.json")
import csv, collections, json, statistics as st, os

rd=lambda p:list(csv.DictReader(open(f"{D}/{p}",encoding="utf-8")))
needs=rd("needs.csv"); N={n["need_id"]:n for n in needs}
doms={d["id"]:d for d in rd("domains.csv")}; segs={s["id"]:s for s in rd("segments.csv")}
caps={c["id"]:c for c in rd("capabilities.csv")}; packs={p["id"]:p for p in rd("feature-packs.csv")}
sc=collections.defaultdict(dict)
for r in rd("segment-needs.csv"): sc[r["need_id"]][r["segment_id"]]=r["score"]
nc=collections.defaultdict(set)
for r in rd("need-capabilities.csv"): nc[r["need_id"]].add(r["capability_id"])
known=lambda v:int(v) if v!="?" else None
direct=[s for s in segs if s not in("IND-24","IND-25")]
W={n:sum((known(sc[n][s]) or 0) for s in direct) for n in N}; TOT=sum(W.values())
order=json.load(open(OUTJSON))

# ---- pack-capabilities.csv ----
pn=collections.defaultdict(set)
for n in needs:
    for p in filter(None,[x.strip() for x in n["packs"].split(";")]): pn[p].add(n["need_id"])
rows=[]
for pid,p in packs.items():
    decl=set(filter(None,p["depends_on_caps"].split(";")))
    der=set()
    for nid in pn[pid]: der|=nc[nid]
    for c in sorted(decl|der): rows.append((pid,c,"declared" if c in decl else "derived"))
    if decl-der: pass
with open(f"{D}/pack-capabilities.csv","w",newline="",encoding="utf-8") as f:
    w=csv.writer(f); w.writerow(["pack_id","capability_id","source"]); w.writerows(rows)
with open(f"{D}/pack-needs.csv","w",newline="",encoding="utf-8") as f:
    w=csv.writer(f); w.writerow(["pack_id","need_id"])
    for pid in packs:
        for nid in sorted(pn[pid]): w.writerow([pid,nid])

# ---- needs-catalog.md ----
L=["# Needs catalog (کاتالوگ نیازها)","",
"Normalized catalog of **%d needs** across %d life domains. Source of truth: [`data/needs.csv`](data/needs.csv) (27 fields per need, incl. job-to-be-done, trigger, current solution, Iranian context, AI vs software vs automation opportunity, privacy/safety, WTP, retention, Karbaft existing/missing, priority, confidence, sources). This page is a generated index; do not edit by hand (see [methodology.md](methodology.md#regeneration)).".replace("%d needs","%d needs"%len(needs),1).replace("%d life domains","%d life domains"%len({n['domain'] for n in needs}),1),"",
"Reading key: **Pri** = proposed product priority (P0 first release … later); **Conf** = evidence grade (A named source with number, B qualitative credible source, C reasoned inference, D hypothesis); **Saf** = safety risk 1-4; **Prv** = privacy sensitivity 1-4; **High-seg** = number of segments (of 25) scoring the need 3 or 4.",""]
for d in sorted(doms):
    ns=[n for n in needs if n["domain"]==d]
    if not ns: continue
    L+=[f"## {d} — {doms[d]['name_en']} ({doms[d]['name_fa']})","",f"| Need | English | Persian | Freq | Pri | Conf | Saf | Prv | High-seg | Caps |","|---|---|---|---|---|---|---|---|---|---|"]
    for n in ns:
        hs=sum(1 for s in segs if (known(sc[n['need_id']][s]) or 0)>=3)
        L.append(f"| {n['need_id']} | {n['need_en']} | {n['need_fa']} | {n['frequency']} | {n['priority'].split(':')[0]} | {n['confidence'][0]} | {n['safety_risk']} | {n['privacy_sensitivity']} | {hs} | {n['caps'].replace(';',', ')} |")
    L.append("")
c=collections.Counter(n["confidence"][0] for n in needs); p=collections.Counter(n["priority"].split(":")[0] for n in needs)
L+=["## Summary","",f"- Confidence: "+", ".join(f"{k} {c[k]}" for k in "ABCD")+" — **most of the catalog is reasoned (C) or hypothetical (D)**; only %d%% is backed by a named source with data (A/B)."%round((c['A']+c['B'])/len(needs)*100),
"- Priority: "+", ".join(f"{k} {p[k]}" for k in ["P0","P1","P2","P3","later"]),"",
"## Open questions","","- Which D-grade needs deserve a validation interview first? See [validation-plan.md](validation-plan.md).","- Several needs overlap across domains (e.g. rental tracking code, BNPL, family calendar); keep one canonical row and link others.","","## Sources","","Research files A–E (see [sources.md](sources.md)); every need row carries its own `sources` cell."]
open(f"{R}/needs-catalog.md","w").write("\n".join(L))

# ---- individual-needs-matrix.md : domain x segment avg score ----
def avg(ns,s):
    v=[known(sc[n['need_id']][s]) for n in ns if known(sc[n['need_id']][s]) is not None]
    return sum(v)/len(v) if v else None
L=["# Individual Needs Matrix (ماتریس نیازهای افراد)","",
"Compact segment × life-domain coverage matrix. Cell = **mean score (0-4)** of the needs in that domain for that segment. Scoring: 0 no meaningful relevance · 1 occasionally useful · 2 regularly useful · 3 highly important · 4 essential · **?** unknown (kept separate from 0, never averaged as 0). Every score is a **hypothesis** until validated (see [validation-plan.md](validation-plan.md)); unlike the business matrix (0/1/2), a 5-level scale is used because individuals rarely have a binary 'core / not needed' relationship to a domain.","",
"Full data: [`data/segment-needs.csv`](data/segment-needs.csv) (%d rows = %d needs × 25 segments)."%(sum(len(v) for v in sc.values()),len(needs)),""]
hdr="| Domain | n | "+" | ".join(s.replace("IND-","") for s in segs)+" |"
L+=["Segment columns are the numeric part of IND-xx (01 secondary student … 25 child via parent). See [individual-taxonomy.md](individual-taxonomy.md).","",hdr,"|"+"---|"*(len(segs)+2)]
for d in sorted(doms):
    ns=[n for n in needs if n["domain"]==d]
    if not ns: continue
    cells=[]
    for s in segs:
        a=avg(ns,s); cells.append("?" if a is None else f"{a:.1f}")
    L.append(f"| {d} {doms[d]['name_en']} | {len(ns)} | "+" | ".join(cells)+" |")
L+=["","## Segments by number of highly important needs (score ≥ 3)","","| Segment | Name | High needs | Essential (4) |","|---|---|---|---|"]
hi=[]
for s in segs:
    h=sum(1 for n in needs if (known(sc[n['need_id']][s]) or 0)>=3); e=sum(1 for n in needs if known(sc[n['need_id']][s])==4); hi.append((h,e,s))
for h,e,s in sorted(hi,reverse=True): L.append(f"| {s} | {segs[s]['name_en']} | {h} | {e} |")
L+=["","## Needs shared by most segments (reach)","","| Need | English | Segments scoring ≥3 | Segments scoring ≥2 |","|---|---|---|---|"]
rr=[]
for n in needs:
    a=sum(1 for s in direct if (known(sc[n['need_id']][s]) or 0)>=3); b=sum(1 for s in direct if (known(sc[n['need_id']][s]) or 0)>=2); rr.append((a,b,n))
for a,b,n in sorted(rr,key=lambda x:(-x[0],-x[1]))[:25]: L.append(f"| {n['need_id']} | {n['need_en']} | {a}/23 | {b}/23 |")
L+=["","## Open questions","","- Scores were assigned by structured judgement from research files and segment definitions, not measured: which segments' columns should be validated first?","- Should IND-24 (accessibility) stay a segment or become only an attribute (ATT-ACC)?","","## Sources","","See [methodology.md](methodology.md) and [sources.md](sources.md)."]
open(f"{R}/individual-needs-matrix.md","w").write("\n".join(L))

# ---- capability-coverage-matrix.md ----
cs=collections.defaultdict(list)
for n,cl in nc.items():
    for c in cl: cs[c].append(n)
reach={c:sum(W[n] for n in v)/TOT*100 for c,v in cs.items()}
top=[c for c,_ in sorted(reach.items(),key=lambda x:-x[1])][:30]
def cavg(c,s):
    v=[known(sc[n][s]) for n in cs[c] if known(sc[n][s]) is not None]
    return sum(v)/len(v) if v else None
L=["# Capability coverage matrix (ماتریس پوشش قابلیت‌ها)","",
"Which reusable capabilities serve which individuals. Cell = mean score (0-4) of the needs that list the capability, for that segment. Data: [`data/need-capabilities.csv`](data/need-capabilities.csv) × [`data/segment-needs.csv`](data/segment-needs.csv). Illustrative sample in the original brief (10 capabilities × 5 roles) is replaced here by the computed matrix over %d capabilities and 23 direct segments."%len(cs),"",
"## Top 30 capabilities by weighted reach",
"","Weighted reach = share of total need-weight (sum of known scores over the 23 direct segments; total %d) belonging to needs that list the capability."%TOT,"",
"| Capability | Name | Kind | Karbaft today | Needs | Reach % |","|---|---|---|---|---|---|"]
for c in top: L.append(f"| {c} | {caps[c]['name_en']} | {caps[c]['kind']} | {caps[c]['karbaft_status']} | {len(cs[c])} | {reach[c]:.1f} |")
L+=["","## Capability × segment (mean score of served needs)","","| Cap | "+" | ".join(s.replace('IND-','') for s in direct)+" |","|"+"---|"*(len(direct)+1)]
for c in top[:24]:
    L.append(f"| {c} {caps[c]['name_en'][:28]} | "+" | ".join("?" if cavg(c,s) is None else f"{cavg(c,s):.1f}" for s in direct)+" |")
# coverage curve
def cover(S,mode):
    t=0
    for n,cl in nc.items():
        if not cl: continue
        f=len(cl&S)/len(cl); t+=W[n]*(f if mode=="p" else (1 if cl<=S else 0))
    return t/TOT*100
L+=["","## Does a small set of capabilities satisfy 80% of needs?","",
"Greedy selection (each step adds the capability with the largest gain in *partial coverage* = share of a need's capabilities present, weighted by need weight):","",
"| # caps | Last added | Partial coverage % | Full coverage % (all of a need's caps present) |","|---|---|---|---|"]
S=set()
for i,c in enumerate(order[:34],1):
    S.add(c)
    if i in(1,3,5,8,10,12,15,18,20,22,24,26,28,30,34): L.append(f"| {i} | {c} {caps[c]['name_en'][:34]} | {cover(S,'p'):.0f} | {cover(S,'f'):.0f} |")
n_all=len(cs)
Sx=set(); p80=None; f_at={}
for k,c in enumerate(order[:40],1):
    Sx.add(c); pc=cover(Sx,'p'); fc=cover(Sx,'f')
    if p80 is None and pc>=80: p80=k
    f_at[k]=fc
L+=["",f"**Reading:** {n_all} capabilities are referenced in total. The first {p80} capabilities in greedy order reach ≈80% *partial* coverage, but *full* coverage of a need (every capability it lists) is slower: {p80} capabilities give only ≈{f_at[p80]:.0f}% and 30 give ≈{f_at[30]:.0f}%. So the hypothesis 'a small set of shared capabilities satisfies most everyday needs' is **supported in the partial sense and not yet in the strict sense**: shared capabilities are necessary but many needs also depend on a tail of specialised ones (documents, OCR, domain data, integrations).",
"","**Assumptions and caveats:** (1) capability lists per need were assigned by structured judgement, so the result is partly circular; (2) scores are hypotheses; (3) need weight treats all needs as equally 'real' regardless of confidence (A–D); (4) integrations without official APIs are not modelled as capabilities; (5) cost and quality are not in this metric. Treat it as a map of dependency structure, not a measurement of demand.",
"","## What this says about Karbaft",""]
st_=collections.Counter(); 
for c,v in reach.items(): st_[caps[c]['karbaft_status']]+=v
tt=sum(st_.values())
kw_=collections.Counter()
for c,v in reach.items(): kw_[caps[c]["kind"]]+=v
kind_share={k:v/sum(kw_.values())*100 for k,v in kw_.items()}
L+=["Weighted capability reach by Karbaft status (code audit, dev @94df145d): "+", ".join(f"{k} {v/tt*100:.0f}%" for k,v in st_.most_common())+".","",
"- The three most-reached capabilities are **tasks/reminders (CAP-026), conversation (CAP-001) and a safety layer (CAP-059)**: two of the three are not LLM features.",
"- Deterministic capabilities carry ≈%d%% of weighted reach, hybrid ≈%d%%, AI-only ≈%d%% — consistent with the principle 'do not spend AI tokens on work ordinary software can do' from #380 (personal-assistant proposal, on hold)."%tuple(round(kind_share[k]) for k in ("det","hybrid","ai")),"",
"## Open questions","","- Should the per-need capability lists be re-derived independently by a second reviewer to test the circularity?","- Which absent capabilities (CAP-016 documents, CAP-017 OCR, CAP-011 voice) are worth a measured Persian-quality spike before any commitment?","","## Sources","","[methodology.md](methodology.md); code audit in capabilities.csv `karbaft_evidence`."]
open(f"{R}/capability-coverage-matrix.md","w").write("\n".join(L))
print("ok",len(needs),len(rows))
