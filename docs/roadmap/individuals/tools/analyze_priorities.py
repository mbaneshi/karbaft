"""Segment scoring + sensitivity and capability priority index. Run after analyze_coverage.py. Writes data/prioritization-*.csv. Manual hypotheses (population, AI propensity, reachability, WTP) are in this file."""
import os,sys
HERE=os.path.dirname(os.path.abspath(__file__))
D=os.path.join(HERE,"..","data")
R=os.path.join(HERE,"..")
OUTJSON=os.path.join(HERE,"greedy_order.json")
import csv, collections, json, random, statistics as st
rd=lambda p:list(csv.DictReader(open(f"{D}/{p}",encoding="utf-8")))
needs={n["need_id"]:n for n in rd("needs.csv")}
sc=collections.defaultdict(dict)
for r in rd("segment-needs.csv"): sc[r["need_id"]][r["segment_id"]]=r["score"]
nc=collections.defaultdict(set)
for r in rd("need-capabilities.csv"): nc[r["need_id"]].add(r["capability_id"])
caps={c["id"]:c for c in rd("capabilities.csv")}
segs={s["id"]:s for s in rd("segments.csv")}
order=json.load(open(OUTJSON)); top24=set(order[:24])
FREQ={"daily":1,"weekly":.7,"monthly":.4,"seasonal":.4,"occasional":.2}
CONF={"A":1,"B":.75,"C":.4,"D":.1}
known=lambda v:int(v) if v!="?" else 0
# manual hypotheses 1-5: population, ai adoption propensity, reachability, willingness to pay
M={"IND-01":(5,4,3,1),"IND-02":(3,4,4,3),"IND-03":(3,5,4,2),"IND-04":(2,5,3,3),"IND-05":(2,5,3,5),"IND-06":(4,4,4,2),
"IND-07":(5,3,3,3),"IND-08":(3,3,3,4),"IND-09":(2,5,3,3),"IND-10":(2,3,2,4),"IND-11":(3,4,3,3),"IND-12":(4,4,4,4),
"IND-13":(3,3,3,2),"IND-14":(4,2,2,2),"IND-15":(3,1,1,1),"IND-16":(5,2,3,2),"IND-17":(5,3,3,3),"IND-18":(3,4,3,3),
"IND-19":(3,2,2,3),"IND-20":(3,1,1,2),"IND-21":(4,3,3,3),"IND-22":(5,4,4,2),"IND-23":(4,5,3,1)}
rank_segs=list(M)
def norm(v,lo,hi): return (v-lo)/(hi-lo)
rows={}
for s in rank_segs:
    hi=[n for n in needs if known(sc[n][s])>=3]
    if not hi: continue
    nh=len(hi)
    fp=st.mean(FREQ[needs[n]["frequency"].split("|")[0]]*int(needs[n]["pain_severity"])/4 for n in hi)
    ret=st.mean(int(needs[n]["retention_potential"])/4 for n in hi)
    risk=st.mean(max(int(needs[n]["privacy_sensitivity"]),int(needs[n]["safety_risk"]))/4 for n in hi)
    reuse=st.mean(len(nc[n]&top24)/max(1,len(nc[n])) for n in hi)
    gap=st.mean(sum(1 for c in nc[n] if caps[c]["karbaft_status"] in("absent","proposed"))/max(1,len(nc[n])) for n in hi)
    ev=st.mean(CONF[needs[n]["confidence"][0]] for n in hi)
    pop,ad,rc,wtp=M[s]
    rows[s]=dict(n_high=nh,pop=pop,adopt=ad,reach=rc,wtp=wtp,freqpain=fp,retention=ret,reuse=reuse,evidence=ev,risk=risk,gap=gap)
# normalise high-need count too
nh_all=[r["n_high"] for r in rows.values()]
for s,r in rows.items(): r["breadth"]=norm(r["n_high"],min(nh_all),max(nh_all))
POS=["pop","adopt","reach","wtp","freqpain","retention","reuse","evidence","breadth"]; NEG=["risk","gap"]
def n5(r,k): return (r[k]-1)/4 if k in("pop","adopt","reach","wtp") else r[k]
base={"pop":.08,"adopt":.10,"reach":.12,"wtp":.14,"freqpain":.09,"retention":.10,"reuse":.08,"evidence":.06,"breadth":.08,"risk":.08,"gap":.07}
def score(r,w): return sum(w[k]*n5(r,k) for k in POS)-sum(w[k]*n5(r,k) for k in NEG)
res={s:score(r,base) for s,r in rows.items()}
rk=sorted(res,key=res.get,reverse=True)
print("BASE RANK");
for i,s in enumerate(rk,1): print(i,s,segs[s]["name_en"],round(res[s],3),"nhigh",rows[s]["n_high"])
# sensitivity: 3000 perturbed weights (each weight x U(0.5,1.5), renormalised)
random.seed(7); top3=collections.Counter(); top1=collections.Counter(); ranks=collections.defaultdict(list)
for _ in range(3000):
    w={k:v*random.uniform(.5,1.5) for k,v in base.items()}; t=sum(w.values()); w={k:v/t for k,v in w.items()}
    r_=sorted(rows,key=lambda s:score(rows[s],w),reverse=True)
    top1[r_[0]]+=1
    for s in r_[:3]: top3[s]+=1
    for i,s in enumerate(r_,1): ranks[s].append(i)
print("\nSENSITIVITY (3000 draws, weights x U(.5,1.5))")
for s in sorted(rows,key=lambda s:-top3[s])[:10]:
    print(s,segs[s]["name_en"],"top3 %.0f%%"%(top3[s]/30),"top1 %.0f%%"%(top1[s]/30),"median rank",st.median(ranks[s]),"range",min(ranks[s]),max(ranks[s]))
# also drop-one-dimension test
print("\nDROP-ONE: top3 by dimension removed")
for k in base:
    w=dict(base); w[k]=0; t=sum(w.values()); w={a:b/t for a,b in w.items()}
    print(k,[x for x in sorted(rows,key=lambda s:score(rows[s],w),reverse=True)[:3]])
# save prioritization csv for segments
import os
with open(f"{D}/prioritization-segments.csv","w",newline="",encoding="utf-8") as f:
    w=csv.writer(f)
    w.writerow(["segment_id","name_en","n_high_needs","pop_H","ai_adoption_H","reachability_H","wtp_H","freq_x_pain","retention","capability_reuse","evidence","risk","gap_to_karbaft","score","rank_base","top3_share_in_sensitivity","median_rank"])
    for s in rk:
        r=rows[s]; w.writerow([s,segs[s]["name_en"],r["n_high"],r["pop"],r["adopt"],r["reach"],r["wtp"],round(r["freqpain"],3),round(r["retention"],3),round(r["reuse"],3),round(r["evidence"],3),round(r["risk"],3),round(r["gap"],3),round(res[s],3),rk.index(s)+1,round(top3[s]/3000,3),st.median(ranks[s])])
# capability prioritization using roadmap formula
EFF={"S":1,"M":2,"L":4,"XL":8}
W={n:sum(known(sc[n][s]) for s in segs if s not in("IND-24","IND-25")) for n in needs}; tot=sum(W.values())
dep=collections.Counter()
for n,cs in nc.items():
    for c in cs: dep[c]+=1
out=[]
for cid,c in caps.items():
    ns=[n for n in nc if cid in nc[n]]
    if not ns: continue
    reach=sum(W[n] for n in ns)/tot*100
    value=st.mean(int(needs[n]["pain_severity"]) for n in ns)
    prio=reach*value/EFF[c["complexity"]]
    out.append((cid,c["name_en"],c["kind"],c["karbaft_status"],c["complexity"],len(ns),round(reach,1),round(value,2),round(prio,1)))
out.sort(key=lambda x:-x[-1])
with open(f"{D}/prioritization-capabilities.csv","w",newline="",encoding="utf-8") as f:
    w=csv.writer(f); w.writerow(["capability_id","name_en","kind","karbaft_status","complexity","needs_served","weighted_reach_pct","avg_pain","priority_index"]); w.writerows(out)
print("\nTOP CAPABILITIES by priority_index (reach x pain / effort)")
for r in out[:15]: print(r)
# deterministic vs AI shares weighted
kw=collections.Counter()
for n,cs in nc.items():
    for c in cs: kw[caps[c]["kind"]]+=W[n]
tt=sum(kw.values()); print("\nweighted capability-reach by kind:",{k:round(v/tt*100,1) for k,v in kw.items()})
sw=collections.Counter()
for n,cs in nc.items():
    for c in cs: sw[caps[c]["karbaft_status"]]+=W[n]
tt=sum(sw.values()); print("weighted capability-reach by Karbaft status:",{k:round(v/tt*100,1) for k,v in sw.items()})
print("needs priority:",collections.Counter(needs[n]["priority"].split(":")[0] for n in needs))
print("needs confidence:",collections.Counter(needs[n]["confidence"][0] for n in needs))
