#!/usr/bin/env python3
"""Consistency checks for the Individual Needs Matrix. Exit code 1 on any error.
Checks: unique ids, foreign keys, 25 scores per need, need<->capability map matches needs.csv,
and that every ID mentioned in any .md/.csv under this folder exists in its registry."""
import csv, os, re, sys, glob, collections
HERE=os.path.dirname(os.path.abspath(__file__)); R=os.path.join(HERE,".."); D=os.path.join(R,"data")
def rd(n):
    p=os.path.join(D,n)
    return list(csv.DictReader(open(p,encoding="utf-8"))) if os.path.exists(p) else None
err=[]; E=lambda *a: err.append(" ".join(map(str,a)))
reg={}
def load(name,key,prefix):
    rows=rd(name)
    if rows is None: return None
    ids=[r[key] for r in rows]
    if len(ids)!=len(set(ids)): E(name,"duplicate ids",[i for i,c in collections.Counter(ids).items() if c>1])
    reg[prefix]=set(ids); return rows
seg=load("segments.csv","id","IND"); att=load("attributes.csv","id","ATT"); dom=load("domains.csv","id","DOM")
cap=load("capabilities.csv","id","CAP"); pack=load("feature-packs.csv","id","PACK"); need=load("needs.csv","need_id","NEED")
pers=load("personas.csv","persona_id","PERS"); flow=load("workflows.csv","flow_id","FLOW"); onb=load("onboarding-questions.csv","question_id","ONB")
integ=load("integrations.csv","id","INT"); dcat=load("data-categories.csv","category_id","DATA"); val=load("validation-plan.csv","id","VAL")
need_ids=reg["NEED"]
# needs fks
for n in need:
    if n["domain"] not in reg["DOM"]: E(n["need_id"],"bad domain")
    for f,p in (("segments","IND"),("caps","CAP"),("packs","PACK")):
        for x in filter(None,[i.strip() for i in n[f].split(";")]):
            if x not in reg[p]: E(n["need_id"],f,"unknown",x)
# scores
sc=collections.Counter()
for r in rd("segment-needs.csv"):
    if r["need_id"] not in need_ids or r["segment_id"] not in reg["IND"]: E("segment-needs bad fk",r["need_id"],r["segment_id"])
    if r["score"] not in ("0","1","2","3","4","?"): E("bad score",r["need_id"],r["segment_id"],r["score"])
    sc[(r["need_id"],r["segment_id"])]+=1
for n in need_ids:
    for s in reg["IND"]:
        if sc[(n,s)]!=1: E("score rows",n,s,sc[(n,s)])
# need-capabilities mirrors needs.caps
m=collections.defaultdict(set)
for r in rd("need-capabilities.csv"): m[r["need_id"]].add(r["capability_id"])
for n in need:
    a=set(filter(None,[i.strip() for i in n["caps"].split(";")]))
    if a!=m[n["need_id"]]: E("need-capabilities mismatch",n["need_id"])
for f,cols in (("pack-needs.csv",{"pack_id":"PACK","need_id":"NEED"}),("pack-capabilities.csv",{"pack_id":"PACK","capability_id":"CAP"}),("need-prompts.csv",{"need_id":"NEED"}),("need-duplicates.csv",{})):
    rows=rd(f) or []
    for r in rows:
        for c,p in cols.items():
            if r[c] not in reg[p]: E(f,c,r[c])
for r in rd("need-duplicates.csv") or []:
    for x in r["members"].split(";"):
        if x not in need_ids: E("need-duplicates",x)
# every ID mentioned anywhere exists
pat=re.compile(r"\b(NEED-\d{3}|CAP-\d{3}|IND-\d{2}|DOM-\d{2}|PACK-\d{2}|ATT-[A-Z]+-\d{2}|PERS-\d{2,3}|FLOW-\d{2,3}|ONB-\d{3}|INT-\d{2,3}|DATA-\d{2}|VAL-\d{2,3})\b")
attn=set(r["id"] for r in att)
files=glob.glob(os.path.join(R,"*.md"))+glob.glob(os.path.join(D,"*.csv"))
for f in files:
    txt=open(f,encoding="utf-8").read()
    for m_ in set(pat.findall(txt)):
        p=m_.split("-")[0]
        if p=="ATT":
            if m_ not in attn: E(os.path.relpath(f,R),"unknown",m_)
        elif p in reg:
            if m_ not in reg[p]: E(os.path.relpath(f,R),"unknown",m_)
        else:
            # registry for this prefix not yet created
            if p in("PERS","FLOW","ONB","INT","DATA","VAL"): E(os.path.relpath(f,R),"no registry for",m_)
# relative md links resolve
link=re.compile(r"\]\((?!http|#|mailto)([^)#]+)")
for f in glob.glob(os.path.join(R,"*.md")):
    for t in link.findall(open(f,encoding="utf-8").read()):
        t=t.strip()
        if t and not os.path.exists(os.path.normpath(os.path.join(os.path.dirname(f),t))): E(os.path.relpath(f,R),"broken link",t)
print(f"needs={len(need)} caps={len(cap)} packs={len(pack)} segments={len(seg)} files_checked={len(files)} errors={len(err)}")
for e in err[:80]: print(" -",e)
sys.exit(1 if err else 0)
