"""The reply's key is the offer's number, as its data: one site by OLD, NEW, OLD, NEW, NEW, OLD; presses, counts and deletions as before.

  python3 -I crm-reply-key.py OLD_KARB NEW_KARB EMPTY_FOLDER
"""
import datetime as D,hashlib,json,os,re,shutil,sqlite3,subprocess,sys,time,urllib.error,urllib.parse,urllib.request
OLD,NEW,W=[os.path.abspath(p) for p in sys.argv[1:4]]; W+='/'; B='http://127.0.0.1:18477'; bad=[]
def check(ok,what):
    print('ok  ' if ok else 'BAD ',what); ok or bad.append(what)
class Stay(urllib.request.HTTPRedirectHandler):
    def redirect_request(*a): return None
OPEN=urllib.request.build_opener(Stay)
def http(m,p,b=None,ck=None):
    h={'Origin':B,**({'Cookie':ck} if ck else {})}
    if b is not None: h['Content-Type']='application/json'; b=json.dumps(b).encode()
    try: x=OPEN.open(urllib.request.Request(B+p,b,h,method=m),timeout=20)
    except urllib.error.HTTPError as e: x=e
    return x.status,dict(x.headers),x.read().decode()
CFG=W+'site.toml'; DB=W+'site/karb.db'
def rows(q,*a):
    c=sqlite3.connect(DB); r=[list(x) for x in c.execute(q,a)]; c.commit(); c.close(); return r
class Site:
    def __init__(s,exe,name):
        s.name=name; s.log=f'{W}{name}.log'; f=open(s.log,'w'); s.p=subprocess.Popen([exe,'serve','--config',CFG],stdout=f,stderr=f,cwd=W); up=False
        for _ in range(160):
            if s.p.poll() is not None: break
            try: up=http('GET','/healthz')[0]==200; break
            except Exception: time.sleep(.25)
        check(up,f'{name}: starts'+('' if up else open(s.log).read()[-600:]))
        c,h,b=http('POST','/v1/auth/login',{"username":"owner","password":"owner-password-1"}); assert c<300,(c,b)
        s.ck=h.get('set-cookie',h.get('Set-Cookie')).split(';')[0]
    def run(s,c,i):
        code,_,b=http('POST','/v1/commands/'+c,i,s.ck)
        try: return code,json.loads(b)
        except ValueError: return code,b
    def must(s,c,i):
        code,r=s.run(c,i); assert code==200 and 'refused' not in (r or {}),(s.name,c,code,r); return r
    def stop(s,errors=None):
        """`errors`: how many writes the guard refused; each is an internal error, and is logged as one."""
        s.p.terminate(); s.p.wait(30); e=[l for l in open(s.log) if re.search(r'\bERROR\b|panicked',l)]; o=[l for l in e if 'outreach guard' not in l and 'chosen only through' not in l]
        check(not o,f'{s.name}: no other error in the log'+''.join(o[:3])[:600])


def wait(q,*a):
    for _ in range(80):
        if (rows(q,*a) or [[None]])[0][0] is not None: return
        time.sleep(.25)
def form(path):
    r=urllib.request.Request(B+path,urllib.parse.urlencode({'website':'','from':'search'}).encode(),{'Origin':B,'User-Agent':'Mozilla/5.0','Content-Type':'application/x-www-form-urlencoded'},method='POST')
    try: return OPEN.open(r,timeout=20).status
    except urllib.error.HTTPError as e: return e.code
def replies(): return rows("select id,search_key,data,version from crm_crm_offer_reply order by rowid")
def right(): return [r[1]==json.loads(r[2])['page'] for r in replies()]
for k,v in [('old',OLD),('new',NEW)]: print(k,hashlib.sha256(open(v,'rb').read()).hexdigest()[:12])
shutil.rmtree(W+'site',ignore_errors=True); os.makedirs(W+'site'); open(CFG,'w').write(f'data_dir = "{W}site"\nbind = "127.0.0.1:18477"\nbase_url = "{B}"\ntimezone = "Asia/Tehran"\n')
for a,i in [(['migrate'],''),(['user','add','--username','owner','--role','admin'],'owner-password-1\n')]: subprocess.run([OLD]+a+['--config',CFG],input=i,text=True,check=True,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
rows('update site_modules set enabled=1'); paths=[]
for n,exe in enumerate([OLD,NEW,OLD,NEW,NEW]):
    name=f"{n+1}-{'new' if exe==NEW else 'old'}"; before=replies() if n else []; s=Site(exe,name); now=replies()
    check([(r[0],r[2],r[3]) for r in before]==[(r[0],r[2],r[3]) for r in now],f'{name}: its start leaves the data and version of {len(now)} replies')
    if exe==NEW: check(all(right()),f'{name}: after its start each key follows its data ({len(now)})')
    if n==4: check(before==now,f'{name}: a second start changes nothing')
    b=s.must('crm_business.create',{"data":{"name":f"نمونه {n}","phone":f"0912000000{n}"}})['id']; d=s.must('crm_opportunity.create',{"data":{"business":b,"title":"x","stage":"contacted"}})['id']
    i=s.must('crm.offer.save',{"opportunity":d,"what_we_do":"a","included":"b","price_rial":1000,"valid_days":14})['id']; paths.append((i,s.must('crm.offer.ready',{"id":i})['path']))
    for i,p in paths[-2:]: check(form(p)==303,f'{name}: offer {i} is pressed')
    wait('select tasked_at from crm_offer where id=?',i); check(rows('select tasked_at from crm_offer where id=?',i)[0][0] is not None,f'{name}: the press on {i} puts the call on its deal')
    for i,_ in paths: k=[json.loads(r[2])['presses'] for r in replies() if json.loads(r[2])['offer']==i]; check(len(k)==1 and k[0]==(2 if i!=paths[-1][0] else 1),f'{name}: offer {i} has one reply, {k} presses')
    if exe==NEW: check(all(right()),f'{name}: each key follows its data after the presses')
    s.stop()
s=Site(OLD,'6-old'); r=replies(); check(http('DELETE',f'/v1/entities/crm_offer_reply/{r[1][0]}?version={r[1][3]}',None,s.ck)[0]==200,'6-old: deletes a reply of the new program'); check(len(replies())==len(r)-1,'6-old: it is gone'); s.stop()
print('BAD: '+str(len(bad)) if bad else 'all ok'); sys.exit(bool(bad))
