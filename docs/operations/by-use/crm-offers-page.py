"""What a client sees of an offer, word for word, by two whole programs: not sent, opened first and later, by a machine, pressed once and twice, renamed
business, another language, run out, closed by a later one, withdrawn, the business said no, the deal deleted, a page an old version left or a broken one; with the offers' rows and their log.

  python3 -I crm-offers-page.py OLD_KARB NEW_KARB EMPTY_FOLDER
"""
import datetime as D,hashlib,json,os,re,shutil,sqlite3,subprocess,sys,time,urllib.error,urllib.parse,urllib.request
OLD,NEW,W=[os.path.abspath(p) for p in sys.argv[1:4]]; W+='/'; B='http://127.0.0.1:18475'; bad=[]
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

def seen(s,what,path,body=None,agent='Mozilla/5.0'):
    """What a visitor gets, word for word, without what is new on every answer."""
    h={'Origin':B,'User-Agent':agent}
    if body is not None: h['Content-Type']='application/x-www-form-urlencoded'; body=urllib.parse.urlencode(body).encode()
    try: x=OPEN.open(urllib.request.Request(B+path,body,h,method='GET' if body is None else 'POST'),timeout=20)
    except urllib.error.HTTPError as e: x=e
    t=x.read().decode(errors='replace'); keep={k.lower():v for k,v in x.headers.items() if k.lower() in('location','cache-control','x-robots-tag','referrer-policy','content-type')}
    out.append(clean(f'{what}: {x.status} {sorted(keep.items())}\n{t}')); time.sleep(.3); return x.status,t
names={}
def wait(q,*a):
    for _ in range(80):
        if (rows(q,*a) or [[None]])[0][0] is not None: return
        time.sleep(.25)
def clean(t):
    t=re.sub(r'\b[0-9a-f]{32}\b|\b[0-9a-f]{8}-[0-9a-f-]{27}\b',lambda m:'#'+str(names.setdefault(m[0],len(names))),t)
    return re.sub(r'nonce="[^"]*"|nonce-[A-Za-z0-9+/=_-]+|\?v=[0-9a-zA-Z._-]+|[a-z-]+\.[0-9a-f]{8,}\.(css|js)|\d{4}-\d\d-\d\dT[0-9:.]+Z','~',t)
def table(what): 
    for t in ['crm_offer','crm_offer_seen','crm_crm_offer_reply']:
        c=[r[1] for r in rows(f'pragma table_info({t})') if r[1] not in('created_at','updated_at')]
        for r in rows(f"select {','.join(c)} from {t} order by 1"): out.append(clean(f'{what} {t}: {r}'))
    for r in rows("select event,entity_id,actor_kind,cause is null from event_log where entity_type like 'crm_offer%' order by rowid"): out.append(clean(f'{what} log: {r}'))
    bad=[t for (t,) in rows('select token from crm_offer where token is not null') if rows("select count(*) from event_log where instr(coalesce(after,'')||coalesce(entity_id,'')||coalesce(event,''),?)",t)[0][0]]; out.append(f'{what}: an address in the log {len(bad)}')
def life(exe,name):
    global out; out=[]; names.clear(); shutil.rmtree(W+'site',ignore_errors=True); os.makedirs(W+'site'); open(CFG,'w').write(f'data_dir = "{W}site"\nbind = "127.0.0.1:18475"\nbase_url = "{B}"\ntimezone = "Asia/Tehran"\n')
    for a,i in [(['migrate'],''),(['user','add','--username','owner','--role','admin'],'owner-password-1\n')]: subprocess.run([exe]+a+['--config',CFG],input=i,text=True,check=True,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
    rows('update site_modules set enabled=1'); s=Site(exe,name); later="2099-01-01T05:30:00Z"
    def offer(tag,**f):
        b=s.must('crm_business.create',{"data":{"name":f"نمونه {tag}","phone":f"0912{len(rows('select 1 from crm_crm_business')):07d}"}})['id']; d=s.must('crm_opportunity.create',{"data":{"business":b,"title":tag,"stage":"contacted"}})['id']
        i=s.must('crm.offer.save',{"opportunity":d,"what_we_do":"سایت <b>\nدو","included":"صفحه\nفرم","not_included":"عکاسی","price_rial":25000000,"payment_terms":"نقدی","valid_days":14,**f})['id']; return b,d,i,s.must('crm.offer.ready',{"id":i})['path']
    b,d,i,p=offer('یک'); seen(s,'ready, not sent',p); table('not sent, read')
    s.must('crm.offer.sent',{"id":i,"way":"bale","follow_up":later}); seen(s,'a machine reads it',p,agent='TelegramBot (like TwitterBot)'); time.sleep(1); table('read by a machine'); seen(s,'opened first',p); seen(s,'opened later',p); time.sleep(1.5); table('opened')
    s.must('crm_business.update',{"id":b,"version":rows('select version from crm_crm_business where id=?',b)[0][0],"data":{**json.loads(rows('select data from crm_crm_business where id=?',b)[0][0]),"name":"نام تازه"}}); seen(s,'the business renamed',p)
    for k in 'first','second': seen(s,f'pressed {k}',p,{'website':'','from':'search'}); wait("select tasked_at from crm_offer where id=?",i); seen(s,f'after the {k} press',p); table(f'pressed {k}')
    seen(s,'in another language',"/en"+p); seen(s,'no such address','/proposal/'+'0'*32)
    for what,q in [('run out',"update crm_offer set valid_until='2000-01-01' where id=?"),('a page that is no JSON',"update crm_offer set valid_until='2999-01-01', page='{bad' where id=?"),('no picture in the page',"update crm_offer set page=json_object('business','ب','finding',null,'what_we_do',json('[\"a\"]'),'included',json('[\"b\"]'),'not_included',json('[]'),'price_rial',5,'payment_terms','','valid_until','2999-01-01','preview_url',null) where id=?")]: rows(q,i); seen(s,what,p); what=='run out' and seen(s,what+', pressed',p,{'website':'','from':'search'})  # five presses in a while are let through
    b,d,i,p=offer('دو',picture='/media/none'); seen(s,'with a picture',p); two=s.must('crm.offer.save',{"opportunity":d,"what_we_do":"x","included":"y","price_rial":1,"valid_days":1})['id']; q=s.must('crm.offer.ready',{"id":two})['path']; seen(s,'closed by a later one',p); seen(s,'the later one',q); s.must('crm.offer.withdraw',{"id":two}); seen(s,'withdrawn',q); seen(s,'withdrawn, pressed',q,{'website':'','from':'search'})
    b,d,i,p=offer('سه'); s.must('crm_business.update',{"id":b,"version":1,"data":{**json.loads(rows('select data from crm_crm_business where id=?',b)[0][0]),"do_not_contact":True}}); seen(s,'the business said no',p)
    b,d,i,p=offer('چهار'); s.must('crm_opportunity.delete',{"id":d,"version":rows('select version from crm_crm_opportunity where id=?',d)[0][0]}); seen(s,'the deal deleted',p); table('the end')
    s.p.terminate(); s.p.wait(30); return out
got={}
for k,v in [('old',OLD),('new',NEW)]: print(k,hashlib.sha256(open(v,'rb').read()).hexdigest()[:12]); got[k]=life(v,k); open(f'{W}{k}.txt','w').write('\n'.join(got[k]))
print(len(got['old']),'answers and rows'); 
for a,b in zip(got['old'],got['new']): check(a==b,a.split('\n')[0][:150]) if a!=b else None
check(len(got['old'])==len(got['new']),'as many of them'); print('BAD: '+str(len(bad)) if bad else 'all the same'); sys.exit(bool(bad))
