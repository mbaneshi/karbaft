"""Compares two runs line by line: compare.py OLD NEW [how many to show].

Masked: ids (numbered in the order they come, site by site), tracking codes
and the machine's own clock. Leaves with 1 when a line differs."""
import re,sys
pat=re.compile(r'[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}|\b[0-9a-f]{64}\b|\b[0-9a-f]{12}\b|\b[0-9A-HJKMNP-TV-Z]{26}\b')
# The scenarios set their own clock to whole seconds: a time with thousandths
# other than .000 is the machine's.
wall=re.compile(r'\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d\.(?!000)\d{3,}(Z|\+00:00)?')
def norm(p):
    seen={};out=[]
    for l in open(p):
        if l.startswith('== site'): seen={}
        l=pat.sub(lambda m:seen.setdefault(m[0],f'<{len(seen)}>'),l)
        l=re.sub(r'N-\d{4}-\d{5}','N-CODE',l); l=wall.sub('WALL',l)
        out.append(l)
    return out
a,b=norm(sys.argv[1]),norm(sys.argv[2])
d=[(i,x,y) for i,(x,y) in enumerate(zip(a,b)) if x!=y]
print(len(a),len(b),'differ',len(d))
for i,x,y in d[:int(sys.argv[3]) if len(sys.argv)>3 else 5]: print(i,'\n  OLD',x[:420].strip(),'\n  NEW',y[:420].strip())
sys.exit(1 if d or len(a)!=len(b) else 0)
