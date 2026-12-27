"""61 sections: what still keeps each from being whole on the lane, from the blocker tables of #844 and #830."""
import itertools
# solved on dev: 2 colours, 3 size, 9 rail, A frame, B span, C gradient ; solved by the lane: 4 badge, 5 connector
DEV={'2','3','9','A','B','C'}; LANE=DEV|{'4','5'}
T={
'karbaft':['7 A 10 11 1 2 C','12 11 A 7 3 2 4 C','1 2 11','3','3','4','','8'],
'stage':['A D 11 C 7 4 1 2 K','B F A 10 11 5 4 1 2','5 11 4 K','2 4','','6 5 K','','8'],
'ribbon':['C 10 11 A 2 4','1i G','A 2 11 10 1 4 G','4 5 11','1 2','C 10 11','4 5','','C 10 11 8'],
'film':['A 11 13 2 1 6','A 12 11 10 13 2 1 6','A 12 11 10 13 2 1 F','','A 12 11 10 13 2 1 4','B','3 B','3 2 4','11','4','','8'],
'showcase':['9 11 A 13 2 1 10 B C G 5','7 A 2 1 C 11 13 G','5 11','B 3','','4 11','','8'],
'notebook':['10 11 1','1 2 10','4 5 10','2 10','14 10','6 2','','1 10 2'],
'counter':['7','1 9 7 2 13','','4','','4 6','','8 1i']}
# 1i: trust ticks, the shared icon set has them. counter 4: the `steps` block fills by scroll. 6: hollow marker is missing.
S={(p,i+1):set(x.replace('1i','').split()) for p,r in T.items() for i,x in enumerate(r)}
assert len(S)==61
# Motion (11) read against the seven original sketches by session 2, 2026-12-27.
OK=[('karbaft',1),('karbaft',3),('stage',2),('stage',3),('ribbon',3),('ribbon',4),('film',1),('showcase',2),('showcase',3),('showcase',6)]  # enter, sequence and the connector give it
HOLD=[('karbaft',2),('film',2),('film',3),('film',5)]  # a held scene: item 12, already on each
NEW={('ribbon',1):'drift',('stage',1):'loop',('showcase',1):'loop',('notebook',1):'loop',('ribbon',6):'flow',('ribbon',9):'flow',('film',9):'words'}
LOOK=[k for k,v in S.items() if '11' in v]; assert len(LOOK)==21 and set(LOOK)==set(OK)|set(HOLD)|set(NEW)
NOW={k:(v-{'11'})|({NEW[k]} if k in NEW else set()) for k,v in S.items()}
for n,have,at in (('as recorded',set(),S),('dev',DEV,NOW),('lane',LANE,NOW),('with form fields',LANE|{'8'},NOW)):
    w=[k for k,v in at.items() if not v-have]
    if n=='dev': w.append(('counter',4))
    print(n,len(w),{p:sum(k[0]==p for k in w) for p in T})
LANE=LANE|{'8'}  # claude/form-fields-as-blocks
R={k:v-LANE for k,v in NOW.items() if v-LANE}
items=sorted(set().union(*R.values())-{'loop'})  # loops are refused by the rules
print('only this one missing:',{i:[f'{k[0]}{k[1]}' for k,v in R.items() if v=={i}] for i in items if any(v=={i} for v in R.values())})
print('blocks:',sorted(((sum(i in v for v in R.values()),i) for i in items),reverse=True))
best=max(itertools.combinations(items,5),key=lambda c:sum(v<=set(c) for v in R.values())); print('best five',best,sum(v<=set(best) for v in R.values()))
for k in range(1,6):
    m=max(sum(v<=set(c) for v in R.values()) for c in itertools.combinations(items,k)); print(k,m,[c for c in itertools.combinations(items,k) if sum(v<=set(c) for v in R.values())==m][:4])
