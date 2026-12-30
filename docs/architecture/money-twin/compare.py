import re,sys,json,datetime as D
def norm(p):
    s=open(p).read(); ids={}; ts=re.compile(r'(\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(?:\.\d+)?)Z')
    P=lambda x:D.datetime.fromisoformat(x)
    now=min(P(x) for x in ts.findall(s) if x>'2026-12-29')
    def t(m):
        if m[1]<'2026-12-29': return m[0]
        return 'T+%dmin'%(round((P(m[1])-now).total_seconds()/300)*5)
    s=ts.sub(t,s)
    s=re.sub(r'127\.0\.0\.1:\d+','HOST',s)
    return re.sub(r'[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[0-9a-f]{4}-[0-9a-f]{12}',lambda m:ids.setdefault(m[0],'id%d'%len(ids)),s)
import difflib
for n in sys.argv[1:]:
    a,b=[norm(f'/home/user/m/twin/{d}-{n}-money.json') for d in('d52','b2')]
    print(n,'money SAME' if a==b else 'money DIFFERENT',len(json.loads(a)['said']),'answers',{k:len(v) for k,v in json.loads(a)['stored'].items()})
    if a!=b: print('\n'.join(list(difflib.unified_diff(a.splitlines(),b.splitlines(),lineterm=''))[:60]))
    x,y=[open(f'/home/user/m/twin/{d}-{n}-list.json','rb').read() for d in('d52','b2')]
    j=json.loads(x); print(n,'list','SAME' if x==y else 'DIFFERENT',len(j['list']),len(j['callers']),len(x))
    open('/home/user/m/twin/norm.json','w').write(b)
