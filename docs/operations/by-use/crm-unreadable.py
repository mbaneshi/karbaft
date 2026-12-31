"""A business nobody can read holds every notice; the inbox and the page say so; deleted, the rest go. Whole program.

  python3 -I crm-unreadable.py KARB EMPTY_FOLDER [PAGE.cjs]
"""
import datetime as D,hashlib,json,os,re,shutil,sqlite3,subprocess,sys,time,urllib.error,urllib.request
EXE,W=[os.path.abspath(p) for p in sys.argv[1:3]]; W+='/'; B='http://127.0.0.1:18478'; bad=[]
def check(ok,what):
    print('ok  ' if ok else 'BAD ',what); ok or bad.append(what)
def http(m,p,b=None,ck=None):
    h={'Origin':B,**({'Cookie':ck} if ck else {})}
    if b is not None: h['Content-Type']='application/json'; b=json.dumps(b).encode()
    try: x=urllib.request.urlopen(urllib.request.Request(B+p,b,h,method=m),timeout=20)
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

shutil.rmtree(W+'site',ignore_errors=True); os.makedirs(W+'site'); open(CFG,'w').write(f'data_dir = "{W}site"\nbind = "127.0.0.1:18478"\nbase_url = "{B}"\ntimezone = "Asia/Tehran"\n')
for a,i in [(['migrate'],''),(['user','add','--username','owner','--role','admin'],'owner-password-1\n')]: subprocess.run([EXE]+a+['--config',CFG],input=i,text=True,check=True,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
rows('update site_modules set enabled=1'); s=Site(EXE,'one'); hour=D.datetime.now(D.timezone(D.timedelta(hours=3,minutes=30))).hour; quiet=(hour+12)%24
s.must('crm.outreach.settings_set',{"optout_line":"لغو ۱۱","daily_cap":100,"quiet_from_hour":quiet,"quiet_to_hour":(quiet+1)%24})
ids=[]
for n in range(3):
    b=s.must('crm_business.create',{"data":{"name":f"کسب {n}","phone":f"0912000000{n}"}})['id']; ids.append(b)
    if n<2: s.must('crm_opportunity.create',{"data":{"business":b,"title":"x","stage":"active"}})
print('sent to',s.must('crm.notice.send',{"key":"k","body":"خبر","businesses":ids[:2],"confirmed":2}))
rows("update crm_crm_business set data='{bad' where id=?",ids[2]); rows("update job_state set next_due_at='2026-01-01T00:00:00.000Z' where name='crm.notice.feed'")
state=lambda: (rows("select state,count(*) from crm_notice_to group by 1"),rows("select last_outcome,failures from job_state where name='crm.notice.feed'"),rows('select count(*) from outbox')[0][0])
time.sleep(8); print('the job came by',state()); check(state()[2]==0,'nothing went out'); check(state()[1][0][1]==0,'the job did not fail')
i=json.loads(http('GET','/v1/inbox',None,s.ck)[2]); held=[x for x in i.get('items',[]) if x['source']=='crm_unreadable_no']; check(len(held)==1,'the inbox says it once'); print(json.dumps(held,ensure_ascii=False)[:500])
page=lambda how: (json.dump({'cookie':s.ck,'base':B,'how':how},open(W+'session.json','w')),print(*[x[-1500:] for x in (lambda r:(r.stdout,r.stderr))(subprocess.run(['node',sys.argv[3],W],text=True,capture_output=True))])) if len(sys.argv)>3 else None
again=lambda: (rows("update job_state set next_due_at='2026-01-01T00:00:00.000Z' where name='crm.notice.feed'"),time.sleep(8))
quietnow=lambda: check(not [x for x in json.loads(http('GET','/v1/inbox',None,s.ck)[2]).get('items',[]) if x['source']=='crm_unreadable_no'],'the inbox is quiet')
# 1. Nothing is linked to it: deleted.
page('delete') or (len(sys.argv)<4 and print('delete',http('DELETE',f"/v1/entities/crm_business/{ids[2]}?version=1",None,s.ck)[0]))
check(rows('select count(*) from crm_crm_business where id=?',ids[2])==[[0]],'the row is gone'); quietnow()
# 2. A client's own record: its deal keeps it from being deleted, so it is written anew, and says no unless the person turns that off.
rows("update crm_crm_business set data='{bad' where id=?",ids[0]); again(); check(state()[2]==0,'a client: nothing went out'); check(http('DELETE',f"/v1/entities/crm_business/{ids[0]}?version=1",None,s.ck)[0]==409,'its deal keeps it')
page('write') or (len(sys.argv)<4 and print('write',http('PUT',f"/v1/entities/crm_business/{ids[0]}",{"version":1,"data":{"name":"از نو","phone":"09120000000","do_not_contact":True}},s.ck)[0]))
now=json.loads(rows('select data from crm_crm_business where id=?',ids[0])[0][0]); check(now['do_not_contact'] is True and now['name']=='از نو','it says no, for nobody turned that off'); check(rows("select count(*) from crm_crm_opportunity where json_extract(data,'$.business')=?",ids[0])==[[1]],'its deal is still its own')
print('its event',rows("select event,before from event_log where entity_id=? order by rowid desc limit 1",ids[0])); again(); print('the job came by',state()); check(state()[2]==1,'the other client got the message, this one not'); quietnow(); s.stop(); print('BAD' if bad else 'all ok')
