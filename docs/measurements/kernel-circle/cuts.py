# Which references hold the circle together: takes away one edge at a time, the one that helps most.
# python3 cuts.py REV [STEPS]    A calculation on the graph, not a build: only the compiler can confirm it.
import os,sys; sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from lexcircle import measure,circles
rev=sys.argv[1]; steps=int(sys.argv[2]) if len(sys.argv)>2 else 8
lines,edges=measure(rev); e=dict(edges)
def stat(e):
    cs,fw,reach=circles(lines,e)
    return sum(c[0] for c in cs),sum(lines[a] for a in lines if not reach(fw,a)&{'module','site','view'}),cs
s,free,cs=stat(e); print(f'{rev}: circle {s}, free of module, site and view {free}, all {sum(lines.values())}')
for n in range(steps):
    inc={a for _,c in cs for a in c}; best=None
    for k in e:
        if k[0] in inc and k[1] in inc:
            r=stat({x:v for x,v in e.items() if x!=k}); key=(r[0],len(e[k]))
            if best is None or key<best[0]: best=(key,k,r)
    if best is None: break
    _,k,(s,free,cs)=best; print(f'{n+1}. {k[0]} -> {k[1]}: circle {s}, free {free}; {len(e[k])} places, e.g. {", ".join(e[k][:3])}'); del e[k]
