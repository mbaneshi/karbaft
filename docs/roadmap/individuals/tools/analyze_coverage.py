"""Coverage analysis: capability reach and greedy coverage curve. Run first. Writes tools/greedy_order.json."""
import os,sys
HERE=os.path.dirname(os.path.abspath(__file__))
D=os.path.join(HERE,"..","data")
R=os.path.join(HERE,"..")
OUTJSON=os.path.join(HERE,"greedy_order.json")
import csv, collections, json
rd=lambda p:list(csv.DictReader(open(f"{D}/{p}",encoding="utf-8")))
needs={n["need_id"]:n for n in rd("needs.csv")}
sc=collections.defaultdict(dict)
for r in rd("segment-needs.csv"): sc[r["need_id"]][r["segment_id"]]=r["score"]
nc=collections.defaultdict(set)
for r in rd("need-capabilities.csv"): nc[r["need_id"]].add(r["capability_id"])
caps={c["id"]:c for c in rd("capabilities.csv")}
segs=[s["id"] for s in rd("segments.csv")]
# weight of a need = sum of known scores over "direct" segments (exclude IND-25 child, IND-24 cross-cutting double count)
core=[s for s in segs if s not in("IND-24","IND-25")]
def known(v): return int(v) if v!="?" else 0
W={n:sum(known(sc[n][s]) for s in core) for n in needs}
tot=sum(W.values())
print("needs",len(needs),"total weight",tot)
# reach: # needs per capability and weighted reach
reach=collections.Counter(); wreach=collections.Counter()
for n,cs in nc.items():
    for c in cs: reach[c]+=1; wreach[c]+=W[n]
print("top caps by weighted reach:")
for c,v in wreach.most_common(25): print(c,caps[c]["name_en"],reach[c],round(v/tot*100,1),caps[c]["karbaft_status"])
# greedy set: partial credit coverage
def cover(S,mode):
    t=0
    for n,cs in nc.items():
        if not cs: continue
        f=len(cs&S)/len(cs)
        t+= W[n]*(f if mode=="partial" else (1 if cs<=S else 0))
    return t/tot
S=set();order=[]
allc=set(c for cs in nc.values() for c in cs)
while len(S)<len(allc):
    best=max(allc-S,key=lambda c:(cover(S|{c},"partial"),-int(c[4:])))
    S.add(best); order.append(best)
    print(len(S),best,caps[best]["name_en"][:45],"partial %.0f%%"%(cover(S,"partial")*100),"full %.0f%%"%(cover(S,"full")*100))
    if len(S)>=30: break
# how many caps give 80% full
S2=set();full=[]
for i,c in enumerate(order):
    S2.add(c)
    full.append(cover(S2,"full"))
print("caps needed for full>=50%:",next((i+1 for i,v in enumerate(full) if v>=.5),None),
      " >=80%:",next((i+1 for i,v in enumerate(full) if v>=.8),None), " all caps:",len(allc))
json.dump(order,open(OUTJSON,"w"))
