import re,sys
def level(p):
    # each made-up site by itself: a random code may come twice in two of them
    return [l for part in re.split(r'(?m)^(?===)',open(p).read()) for l in one(part)]
def one(t):
    seen={}
    def n(kind):
        def f(m): return seen.setdefault((kind,m.group(0)),f'<{kind}{sum(k[0]==kind for k in seen)}>')
        return f
    t=re.sub(r'[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}',n('id'),t)
    t=re.sub(r'\b[0-9a-f]{64}\b',n('hash'),t); t=re.sub(r'N-\d{4}-\d{5}',n('track'),t); return re.sub(r'"code":"\d{6}"','"code":"<6>"',t).splitlines()
import glob,os,difflib
tot=bad=0
for a in sorted(glob.glob(sys.argv[1]+'/*.txt')):
    x,y=level(a),level(os.path.join(sys.argv[2],os.path.basename(a))); d=[l for l in difflib.unified_diff(x,y,n=0,lineterm='') if l[0] in '+-' and l[:3] not in('+++','---')]
    tot+=len(x); bad+=len(d); print(os.path.basename(a),len(x),'lines',len(d),'differ'); [print('   ',l[:330]) for l in d[:12]]
print('together',tot,'differ',bad)
