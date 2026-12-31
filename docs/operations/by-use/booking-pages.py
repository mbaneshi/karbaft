"""Asks two whole programs over HTTP: the day, the lists, the brief, onboarding, every public page of a
booking, a visitor who books, and what the ten-minute jobs leave (tasks and cards). Made-up data, a fixed
seed around the hour it runs; nothing leaves the machine (no SMS provider is set).

  python3 -I booking-pages.py OLD_KARB NEW_KARB CHECKOUT/packs/dental EMPTY_FOLDER fa|pt [book|lead|closed]

It refuses two equal programs and prints how many answers differ. The site's zone is chosen so that it is
daytime there around 02:00 UTC: at another hour set another one, or no cards are made.
"""
from collections import Counter
import hashlib,sqlite3,json,random,shutil,subprocess,time,urllib.request,urllib.error,urllib.parse,sys,re,os,datetime as D,difflib
OLD,NEW,PACK,W=[os.path.abspath(p) for p in sys.argv[1:5]]; W+='/'; BIN={'old':OLD,'new':NEW}; B='http://127.0.0.1:18471'
UTC=D.timezone.utc; now=D.datetime.now(UTC).replace(microsecond=0); Z=D.timezone(D.timedelta(hours=10)); today=now.astimezone(Z).date()
iso=lambda t:t.astimezone(UTC).strftime('%Y-%m-%dT%H:%M:%S.000Z')
MODE=(sys.argv+['book'])[6]
def first():
    """A fresh site from the pack, made by the old program."""
    if hashlib.sha256(open(OLD,'rb').read()).digest()==hashlib.sha256(open(NEW,'rb').read()).digest(): sys.exit('the two programs are the same')
    shutil.rmtree(W+'data',ignore_errors=True); os.makedirs(W+'data')
    open(W+'cfg.toml','w').write(f'data_dir = "{W}data"\nbind = "127.0.0.1:18471"\nbase_url = "{B}"\ntimezone = "Australia/Brisbane"\n')
    c=['--config',W+'cfg.toml']
    for a,i in [(['migrate'],''),(['user','add','--username','owner','--role','admin'],'owner-password-1\n'),(['pack','apply','--pack',PACK],'')]:
        subprocess.run([OLD]+a+c,input=i,text=True,check=True,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
def seed(base):
    shutil.rmtree(W+'seeded',ignore_errors=True); shutil.copytree(W+'data',W+'seeded')
    c=sqlite3.connect(W+'seeded/karb.db'); r=random.Random(7)
    n=[0]
    def put(t,d,id=None,at=None):
        n[0]+=1; id=id or f'00000000-0000-7000-8000-{n[0]:012d}'; at=at or iso(now-D.timedelta(days=1))
        c.execute(f"insert into {t}(id,data,version,search_key,created_at,updated_at,created_by) values(?,?,1,'',?,?,'x')",(id,json.dumps(d,ensure_ascii=False),at,at)); return id
    q=lambda t:[x[0] for x in c.execute(f'select id from appointments_{t} order by id')]
    loc=q('location'); loc+=[put('appointments_location',{"name":"شعبهٔ دو","address":"","phone":"","timezone":"Europe/Lisbon"}),put('appointments_location',{"name":"شعبهٔ سه","address":"x","phone":"","timezone":""})]
    svc=q('service'); d=json.loads(c.execute('select data from appointments_service where id=?',(svc[0],)).fetchone()[0]); d.update(name='خدمتِ شعبهٔ دو',location=loc[1]); svc.append(put('appointments_service',d))
    prov=q('provider')
    for x in prov: put('appointments_provider_service',{"provider":x,"service":svc[-1],"duration_override_min":None})
    put('appointments_availability_rule',{"provider":prov[0],"unit":None,"weekday":today.strftime('%a').lower() if MODE!="closed" else "fri","start":"08:00","end":"21:00","valid_from":None,"valid_until":None})
    put('appointments_availability_rule',{"provider":prov[0],"unit":None,"weekday":"fri","start":"08:00","end":"21:00","valid_from":None,"valid_until":str(today)})
    st=["held","booked","confirmed","attended","no_show","pending_approval","pending_payment","cancelled","expired"]
    ids=[]
    eff={"online":True,"sms_code":False,"self_cancel":True,"cancel_window_hours":2,"reminder":False}
    for i in range(3000):
        off=r.choice([r.randint(-60*24*2,60*24*3),r.randint(-60*24*300,60*24*20)])//5*5
        s=now.replace(minute=0,second=0)+D.timedelta(minutes=off); 
        b={"service":r.choice(svc+['gone']),"provider":r.choice(prov+[None,'gone']),"location":r.choice(loc),"location_mode":"in_person","start_at":iso(s),"end_at":iso(s+D.timedelta(minutes=20)),"local_date":str(s.astimezone(Z).date()),"status":r.choice(st),"name":"نمونهٔ %d"%i,"mobile":"0912%07d"%i,"tracking_code":f"N-1405-{i:05d}","answers":{},"source":"web","idempotency_key":None,"hold_expires_at":iso(s),"rescheduled_from":None,"payment_ref":None,"unit_ids":[],"switches":eff,"cancel_token_hash":None,"reminded_at":None,"reminder":None}
        id=put('appointments_booking',b); ids.append((id,b))
    for g,v in [('brief',{"enabled":True,"hour":23,"quiet_line":True}),('task_rules',{"new_request":True,"confirm_bookings":True}),('proactive',{"lead_enabled":True,"booking_enabled":MODE=="book","booking_hour":8,"offer_enabled":False,"lead_wait_hours":24,"offer_days":3,"daily_max":20})]+([('languages',{"base":base,"enabled":[]})] if base!='fa' else []):
        c.execute('insert or replace into settings("group",value,version,updated_by,updated_at) values(?,?,1,?,?)',(g,json.dumps(v),'x',iso(now)))
    for i in range(3): put('leads_lead',{"name":"درخواست %d"%i,"phone":"0935000000%d"%i,"page":"home","status":"new"},at=iso(now-D.timedelta(hours=40+i)))
    c.execute('update site_modules set enabled=1')
    c.commit(); c.close(); return ids,svc,prov
def http(m,p,b=None,ck=None,form=False):
    h={'Origin':B}
    if ck: h['Cookie']=ck
    if b is not None:
        h['Content-Type']='application/x-www-form-urlencoded' if form else 'application/json'
        b=(urllib.parse.urlencode(b) if form else json.dumps(b)).encode()
    class N(urllib.request.HTTPRedirectHandler):
        def redirect_request(*a): return None
    try: x=urllib.request.build_opener(N).open(urllib.request.Request(B+p,b,h,method=m),timeout=20)
    except urllib.error.HTTPError as e: x=e
    return x.status if hasattr(x,'status') else x.code, dict(x.headers), x.read().decode()
def run(which,ids,svc,prov):
    shutil.rmtree(W+'data_run',ignore_errors=True); shutil.copytree(W+'seeded',W+'data_run')
    open(W+'run.toml','w').write(open(W+'cfg.toml').read().replace('/data"','/data_run"'))
    log=open(W+f'serve-{which}.log','w'); p=subprocess.Popen([BIN[which],'serve','--config',W+'run.toml'],stdout=log,stderr=log,cwd=W)
    out={}; T={}
    try:
        for _ in range(80):
            try: http('GET','/healthz'); break
            except Exception: time.sleep(.25)
        code,h,_=http('POST','/v1/auth/login',{"username":"owner","password":"owner-password-1"}); assert code<300,(code,_)
        ck=h.get('set-cookie',h.get('Set-Cookie')).split(';')[0]
        def ask(k,*a,**kw):
            t=time.time(); c,h,b=http(*a,**kw); T[k.split(' ')[0]]=T.get(k.split(' ')[0],[])+[time.time()-t]
            out[k]=(c,h.get('location',''),b)
        for d in range(-3,5): ask(f'day {d}','POST','/v1/commands/appointment.day',{"date":str(today+D.timedelta(days=d))},ck)
        for i in [{},{"past":True},{"live":True}]: ask(f'upcoming {i}','POST','/v1/commands/appointment.upcoming',i,ck)
        ask('brief','GET','/v1/brief',None,ck); ask('onboarding','GET','/v1/onboarding',None,ck)
        some=[]; seen={}
        for id,b in ids:
            k=(b['status'],b['service']=='gone',b['provider'],b['location'])
            if seen.setdefault(k,0)<1: seen[k]+=1; some.append(id)
        some+=['nope','00000000-0000-7000-8000-999999999999']
        for id in some:
            for pg in ['code','done','ticket']: ask(f'{pg} {id}','GET',f'/b/nobat/nobat/{pg}/{id}')
        for s in [None]+svc:
            for pr in ['any',prov[0]]: ask(f'booking {s} {pr}','GET','/nobat'+(f'?s={s}&p={pr}' if s else ''))
        # a visitor books, start to end
        pg=''
        for d in range(1,8):
            pg=http('GET',f'/nobat?s={svc[0]}&p=any&d={today+D.timedelta(days=d)}')[2]; tok=re.findall(r'name="token"[^>]*value="([^"]+)"',pg) or re.findall(r'value="([A-Za-z0-9_-]{60,})"',pg)
            if tok: break
        out['slots']=(len(tok),'',tok and tok[0])
        if tok:
            c,h,b=http('POST','/b/nobat/nobat/hold',{"token":tok[0],"name":"بیمار نمونه","mobile":"09121111111","s":svc[0],"p":"any"},form=True)
            to=h.get('location',''); out['hold']=(c,'',re.sub(r'[0-9a-f-]{36}','ID',to) or b[:500])
            if to: c,_,b=http('GET',to.replace(B,'')); out['hold result']=(c,'',re.sub(r'N-\d+-\d+|N-[۰-۹]+-[۰-۹]+','CODE',re.sub(r'[0-9a-f-]{36}','ID',b)))
        # the jobs of ten minutes: the task rules and the cards
        for _ in range(60):
            c=sqlite3.connect(f'file:{W}data_run/karb.db?mode=ro',uri=True,timeout=5)
            js=dict(c.execute("select name,last_outcome from job_state where name in ('work.rules','proactive.scan')").fetchall())
            nt=c.execute('select count(*) from work_work_task').fetchone()[0]; np=c.execute('select count(*) from proposal').fetchone()[0]
            if js and all(js.values()) and len(js)==2: break
            c.close(); time.sleep(.5)
        print(which,'jobs',js,'tasks',nt,'cards',np)
        out['tasks']=(0,'',json.dumps(c.execute("select json_extract(data,'$.key'),json_extract(data,'$.title'),json_extract(data,'$.count'),json_remove(data,'$.id') from work_work_task order by 1").fetchall(),ensure_ascii=False))
        out['cards']=(0,'',json.dumps(c.execute("select key,command,input,summary from proposal order by key").fetchall(),ensure_ascii=False))
        rows={}
        for (t,) in c.execute("select name from sqlite_master where type='table' and (name like 'leads%' or name='proactive_case')").fetchall(): rows[t]=[list(map(str,r)) for r in c.execute(f'select * from {t}').fetchall()]
        ev=c.execute("select entity_type,event,command,count(*) from event_log where command is not null group by 1,2,3 order by 1,2,3").fetchall()
        out['rows of leads and cards']=(0,'',json.dumps(rows,ensure_ascii=False)); out['events']=(0,'',json.dumps(ev)); print({t:len(r) for t,r in rows.items()},[e for e in ev if 'lead' in e[0]])
        ask('brief after','GET','/v1/brief',None,ck)
    finally: p.terminate(); p.wait(20)
    return out,T
norm=lambda s:re.sub(r'01[a-f0-9]{6}-[a-f0-9]{4}-7[a-f0-9]{3}-[a-f0-9]{4}-[a-f0-9]{12}',lambda m:m.group(0) if m.group(0) in KNOWN else 'NEW',re.sub(r'\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d\.\d+Z','T',s if isinstance(s,str) else str(s)))
base=sys.argv[5]; first(); x=seed(base)
print('sha256',{k:hashlib.sha256(open(v,'rb').read()).hexdigest() for k,v in BIN.items()})
KNOWN=set(x[1])|set(x[2])|{r[0] for r in sqlite3.connect(W+'seeded/karb.db').execute('select id from appointments_location')}
a,ta=run('old',*x); b,tb=run('new',*x)
bad=[k for k in a if (a[k][0],a[k][1],norm(a[k][2]))!=(b.get(k,(0,0,''))[0],b[k][1],norm(b[k][2]))]
raw=[k for k in a if a[k]!=b[k]]
cs=json.loads(a['cards'][2]); print('cards by rule',Counter(x[0].split(':')[0] for x in cs)); br=json.loads(a['brief'][2]); print('brief',br['enabled'],[(l.get('text'),l.get('count')) for l in br['lines']] or br['lines'])
print(base,MODE,'answers',len(a),'differ',len(bad),'differ before moments are masked',len(raw)); print(Counter((k.split(' ')[0],a[k][0]) for k in a))
for k in bad[:6]:
    print('---',k,a[k][0],b[k][0]); print('\n'.join(list(difflib.unified_diff(norm(a[k][2]).splitlines(),norm(b[k][2]).splitlines(),lineterm='',n=0))[:10])[:900])
for k in ta: print(f'{k:11} old {1000*sum(ta[k])/len(ta[k]):7.1f} ms  new {1000*sum(tb[k])/len(tb[k]):7.1f} ms  n={len(ta[k])}')
json.dump([a,b],open(W+f'answers-{base}-{MODE}.json','w'),ensure_ascii=False)
