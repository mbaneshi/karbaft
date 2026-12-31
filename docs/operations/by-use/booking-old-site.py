"""A site that exists: made and used by an OLD program, then started, used and left by a NEW one, then taken
back by BACK. Asks: does every start go well, are the booking's own rows untouched by a start, does the new
program write what the old one writes for the same steps, and is the grid right after each. Made-up data.

  python3 -I booking-old-site.py OLD_KARB NEW_KARB BACK_KARB CHECKOUT/packs/dental EMPTY_FOLDER
"""
import datetime as D,hashlib,json,os,re,shutil,sqlite3,subprocess,sys,time,urllib.error,urllib.parse,urllib.request
OLD,NEW,BACK,PACK,W=[os.path.abspath(p) for p in sys.argv[1:6]]; W+='/'; B='http://127.0.0.1:18473'
UTC=D.timezone.utc; TEH=D.timezone(D.timedelta(hours=3,minutes=30)); today=D.datetime.now(TEH).date()
bad=[]
def check(ok,what):
    print('ok  ' if ok else 'BAD ',what); ok or bad.append(what)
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
def cfg(d): 
    p=f'{W}{d}.toml'; open(p,'w').write(f'data_dir = "{W}{d}"\nbind = "127.0.0.1:18473"\nbase_url = "{B}"\ntimezone = "Asia/Tehran"\n'); return p
class Site:
    def __init__(s,exe,d,name):
        s.log=f'{W}{name}.log'; f=open(s.log,'w'); s.p=subprocess.Popen([exe,'serve','--config',cfg(d)],stdout=f,stderr=f,cwd=W); s.up=False
        for _ in range(120):
            if s.p.poll() is not None: break
            try: s.up=http('GET','/healthz')[0]==200; break
            except Exception: time.sleep(.25)
        t=open(s.log).read(); check(s.up,f'{name}: starts'+('' if s.up else ': '+t[-600:]))
        if not s.up: return
        c,h,b=http('POST','/v1/auth/login',{"username":"owner","password":"owner-password-1"}); assert c<300,(c,b)
        s.ck=h.get('set-cookie',h.get('Set-Cookie')).split(';')[0]
    def run(s,c,i): 
        code,_,b=http('POST','/v1/commands/'+c,i,s.ck)
        try: return code,json.loads(b)
        except ValueError: return code,b
    def stop(s):
        s.p.terminate(); s.p.wait(30)
        e=[l for l in open(s.log) if re.search(r'\bERROR\b|panicked',l)]; check(not e,f'{os.path.basename(s.log)}: no error in the log'+''.join(e[:3])[:500])
Q={'grid':"select calendar_id,cell_start,booking_id,kind,expires_at from appointments_occupancy order by 1,2",'job records':"select * from appointments_job_at order by 1",'jobs':"select key,command,status,run_at from job_once where module='appointments' order by key,run_at,status",
 'bookings':"select id,version,data from appointments_booking order by id",'codes':"select * from appointments_hold_code order by 1",'alerts':"select * from appointments_slot_alert order by 1",
 'tables':"select name,sql from sqlite_master where name like 'appointments_occupancy%' or name like 'appointments_job_at%' or name like 'appointments_hold%' or name like 'appointments_slot_alert%' order by 1"}
def rows(d):
    c=sqlite3.connect(f'{W}{d}/karb.db'); out={k:[list(r) for r in c.execute(q)] for k,q in Q.items()}; c.close(); return out
def same(a,b,what):
    for k in a: check(a[k]==b[k],f'{what}: {k}, {len(a[k])} rows'+('' if a[k]==b[k] else f' became {len(b[k])}: '+str([x for x in b[k] if x not in a[k]][:2]+[x for x in a[k] if x not in b[k]][:2])[:600]))
OCC={'held','booked','confirmed','pending_approval','pending_payment'}
def right(d,what):
    """Every booking that holds its time has exactly its cells, and every live job its record."""
    r=rows(d); t=lambda x:D.datetime.fromisoformat(x.replace('Z','+00:00')); want=set(); now=D.datetime.now(UTC)
    for id,_,data in r['bookings']:
        b=json.loads(data)
        if b['status'] not in OCC: continue
        sw=b['switches'] or {}; a=t(b['start_at'])-D.timedelta(minutes=sw.get('buffer_before_min') or 0); z=t(b['end_at'])+D.timedelta(minutes=sw.get('buffer_after_min') or 0)
        while a<z:
            for cal in {b['provider'],*b['unit_ids']}-{None}: want.add((cal,a.strftime('%Y-%m-%dT%H:%M:%S.000Z'),id))
            a+=D.timedelta(minutes=5)
    got={tuple(x[:3]) for x in r['grid']}; check(got==want,f'{what}: the grid is right, {len(got)} cells'+('' if got==want else f', wanted {len(want)}'))
    live={k:at for k,_,st,at in r['jobs'] if st=='pending'}; rec={x[0]:x[1] for x in r['job records']}; check(live==rec,f'{what}: {len(live)} live jobs, each with its record'+('' if live==rec else f' {live} {rec}'))
    return r
def use(s,tag,first):
    """Seven bookings from day `first`, one moved, one cancelled, one deleted, one refused, one by a visitor."""
    c=sqlite3.connect(f'file:{s.d}/karb.db?mode=ro',uri=True); links=c.execute("select json_extract(data,'$.service'),json_extract(data,'$.provider') from appointments_provider_service order by 1,2").fetchall(); c.close()
    made=[]; say=[]
    for i in range(7):
        sv,pr=links[(i*3)%len(links)]
        for n in range(first+i,first+i+9):
            code,f=s.run('appointment.find_slots',{"service":sv,"provider":pr,"day":str(today+D.timedelta(days=n)),"staff":True}); assert code==200,(code,f)
            if f['slots']: break
        slot=f['slots'][0]['start']; code,r=s.run('appointment.book',{"service":sv,"provider":pr,"start":slot,"name":f"نمونه {i}","mobile":f"0912000{first%100:02d}{i:02d}","answers":{},"idempotency_key":f"{tag}{i}","notify":False}); assert code==200,(code,r)
        made.append((r['booking'],sv,pr,f)); say.append(('book',code,slot))
    b,sv,pr,f=made[1]; code,r=s.run('appointment.reschedule',{"booking":b,"start":f['slots'][3]['start'],"idempotency_key":tag+'move'}); say.append(('move',code,f['slots'][3]['start']))
    code,r=s.run('appointment.set_status',{"booking":made[2][0],"status":"cancelled"}); say.append(('cancel',code))
    code,r=s.run('booking.delete',{"id":made[3][0],"version":s.version(made[3][0])}); say.append(('delete',code))
    b,sv,pr,f=made[4]; code,r=s.run('appointment.book',{"service":sv,"provider":pr,"start":f['slots'][0]['start'],"name":"ن","mobile":"09120009999","answers":{},"idempotency_key":tag+'twice',"notify":False}); say.append(('twice',code,json.dumps(r,ensure_ascii=False)))
    code,r=s.run('appointment.hold',{"token":f['slots'][-1]['token'],"name":"ن","mobile":f"0913000{first:04d}","answers":{}}); say.append(('hold',code,r.get('status') if isinstance(r,dict) else r)); made.append((r['booking'],sv,pr,f)) if code==200 else say.append(r)
    return made,say
Site.version=lambda s,id:sqlite3.connect(f'file:{s.d}/karb.db?mode=ro',uri=True).execute('select version from appointments_booking where id=?',(id,)).fetchone()[0]
def up(exe,d,name): s=Site(exe,d,name); s.d=W+d; return s if s.up else None
for k,v in [('old',OLD),('new',NEW),('back',BACK)]: print(k,hashlib.sha256(open(v,'rb').read()).hexdigest())
shutil.rmtree(W+'base',ignore_errors=True); os.makedirs(W+'base'); c=['--config',cfg('base')]
for a,i in [(['migrate'],''),(['user','add','--username','owner','--role','admin'],'owner-password-1\n'),(['pack','apply','--pack',PACK],'')]: subprocess.run([OLD]+a+c,input=i,text=True,check=True,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
db=sqlite3.connect(W+'base/karb.db'); db.execute('update site_modules set enabled=1')
db.execute("update appointments_booking_settings set data=json_set(data,'$.reminder',json('true'),'$.sms_code',json('true'))"); db.execute("update appointments_provider set data=json_set(data,'$.buffer_before_min',5,'$.buffer_after_min',10)")
print('settings',db.execute("select count(*) from appointments_booking_settings where json_extract(data,'$.reminder')").fetchone()); db.commit(); db.close()
s=up(OLD,'base','1-old'); made,say=use(s,'a',2); print(say); s.stop(); r0=right('base','old')
for d in 'with_new','with_old': shutil.rmtree(W+d,ignore_errors=True); shutil.copytree(W+'base',W+d)
s=up(NEW,'with_new','2-new'); 
if s:
    time.sleep(3); same(r0,rows('with_new'),'after the start of the new program')
    m2,say2=use(s,'b',20); s.stop(); r2=right('with_new','new')
    o=up(OLD,'with_old','2-old'); m3,say3=use(o,'b',20); o.stop(); r3=right('with_old','old again')
    check(say2==say3,'the same steps, the same answers'+('' if say2==say3 else f'\n{say2}\n{say3}'))
    shape=lambda r,m:sorted((x[1],x[3],[i for i,q in enumerate(m) if q[0]==x[2]],bool(x[4])) for x in r['grid'])
    check(shape(r2,m2)==shape(r3,m3),f'the same cells as the old program, {len(r2["grid"])}')
    jobs=lambda r,m:sorted((x[0].split(':')[0],[i for i,q in enumerate(m) if q[0] in x[0]],x[1],x[2],x[3] if x[0][0]=='r' else '') for x in r['jobs'])
    check(jobs(r2,m2)==jobs(r3,m3),f'the same jobs, {len(r2["jobs"])}'); check(len(r2['job records'])==len(r3['job records']),'as many records of jobs')
    s=up(BACK,'with_new','3-back')
    if s:
        time.sleep(3); same(r2,rows('with_new'),'after going back')
        code,r=s.run('appointment.set_status',{"booking":m2[0][0],"status":"cancelled"}); check(code==200,'back: cancels a booking the new program made')
        b,sv,pr,f=m2[5]; code,r=s.run('appointment.book',{"service":sv,"provider":pr,"start":f['slots'][0]['start'],"name":"ن","mobile":"09120008888","answers":{},"idempotency_key":"z","notify":False}); check(code!=200,f'back: refuses a time the new program gave away ({code} {json.dumps(r,ensure_ascii=False)[:120]})')
        code,r=s.run('appointment.reschedule',{"booking":m2[5][0],"start":f['slots'][4]['start'],"idempotency_key":"zz"}); check(code==200,f'back: moves a booking the new program made ({code})')
        use(s,'c',40); s.stop(); right('with_new','back')
print('BAD: '+str(len(bad)) if bad else 'all ok'); sys.exit(bool(bad))
