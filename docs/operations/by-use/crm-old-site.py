"""A site with drafts, made by an OLD program, used by a NEW one, taken back by OLD, then NEW again.
Asks: does every start go well and leave crm's drafts alone; is a follow-up's text still editable, its reason, its
deal and its life still kept; does a decided draft stay decided; is a deal
whose step the other program chose still edited, its step kept, its stages noted once. Made-up data.

  python3 -I crm-old-site.py OLD_KARB NEW_KARB EMPTY_FOLDER
"""
import datetime as D,hashlib,json,os,re,shutil,sqlite3,subprocess,sys,time,urllib.error,urllib.request
OLD,NEW,W=[os.path.abspath(p) for p in sys.argv[1:4]]; W+='/'; B='http://127.0.0.1:18474'; bad=[]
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
def one(id): return json.loads(rows('select data from crm_crm_outreach_draft where id=?',id)[0][0]),rows('select version from crm_crm_outreach_draft where id=?',id)[0][0]
def make(s,tag):
    """A deal written to by hand, due for its follow-up."""
    b=s.must('crm_business.create',{"data":{"name":f"نمونه {tag}"}})['id']; d=s.must('crm_opportunity.create',{"data":{"business":b,"title":tag}})['id']
    x=s.must('crm.outreach.draft',{"opportunity":d,"asset_tag":"a-message","channel":"manual"})['id']
    s.must('crm.outreach.approve',{"id":x,"version":1}); s.must('crm.outreach.mark_sent',{"id":x}); return d,x
def due(d): rows("update crm_crm_opportunity set data=json_set(data,'$.next_follow_up','2026-01-01T00:00:00.000Z') where id=?",d); rows("update job_state set next_due_at='2026-01-01T00:00:00.000Z' where name like '%crm.pulse%'")
def follow(d):
    for _ in range(80):
        r=rows("select id from crm_crm_outreach_draft where json_extract(data,'$.opportunity')=? and json_extract(data,'$.reason') like 'پیگیری خودکار%' order by created_at desc",d)
        if r: return r[0][0]
        time.sleep(.25)
def edit(s,id,**f):
    d,v=one(id); return s.run('crm_outreach_draft.update',{"id":id,"version":v,"data":{**d,**f}})
def held(s,id,other,who):
    """A waiting follow-up."""
    n=time.time_ns(); check(edit(s,id,body=f"متن {n}")[0]==200 and one(id)[0]['body']==f"متن {n}",f'{s.name}: the text of {who} is edited')
    was=one(id)
    for what,f in [('reason',{"reason":"x"}),('empty reason',{"reason":""}),('deal',{"opportunity":other}),('state',{"state":"approved"})]:
        c,r=edit(s,id,**f); check(c!=200 and one(id)==was,f'{s.name}: the {what} of {who} is kept ({c})')
    c,r=s.run('crm_outreach_draft.delete',{"id":id,"version":was[1]}); check(c!=200 and one(id)==was,f'{s.name}: {who} is not deleted ({c})')
def shut(s,id,who):
    """A decided draft."""
    was=one(id)
    for what,f in [('text',{"body":"نو"}),('state back to draft',{"state":"draft","decided_at":None,"outbox_id":None})]:
        c,r=edit(s,id,**f); check(c!=200 and one(id)==was,f'{s.name}: {who}, {was[0]["state"]}: {what} is refused ({c})')
    c,r=s.run('crm_outreach_draft.delete',{"id":id,"version":was[1]}); check(c!=200 and one(id)==was,f'{s.name}: {who}, {was[0]["state"]}: is not deleted ({c})')
def deal(id): return json.loads(rows('select data from crm_crm_opportunity where id=?',id)[0][0]),rows('select version from crm_crm_opportunity where id=?',id)[0][0]
def turn(s,id,**f):
    d,v=deal(id); return s.run('crm_opportunity.update',{"id":id,"version":v,"data":{**d,**f}})
def stepped(s,id,who):
    """A deal whose step was chosen: the rest is edited, the step is not, and the stages are noted."""
    d,_=deal(id); was=(d['next_step'],d['next_step_reason']); n=rows('select count(*) from crm_stage_change where opportunity_id=?',id)[0][0]; to='meeting' if d['stage']!='meeting' else 'proposal'
    c,r=turn(s,id,title=f"{time.time_ns()}",stage=to); check(c==200 and deal(id)[0]['stage']==to,f'{s.name}: {who} ({was[0]}) is edited and moved ({c})')
    got=rows('select from_stage,to_stage from crm_stage_change where opportunity_id=? order by id',id); check(len(got)==n+1 and got[-1]==[d['stage'],to] and rows('select stage from crm_stage_seen where opportunity_id=?',id)==[[to]],f'{s.name}: the move of {who} is noted once, {d["stage"]} to {to}')
    for what,f in [('step',{"next_step":"prepare_demo"}),('reason',{"next_step_reason":"دستی"})]:
        c,r=turn(s,id,**f); d=deal(id)[0]; check(c!=200 and (d['next_step'],d['next_step_reason'])==was,f'{s.name}: the {what} of {who} is kept ({c})')
def choose(s,tag):
    """One deal by each of the three commands."""
    out=[]; new=lambda n: s.must('crm_opportunity.create',{"data":{"business":s.must('crm_business.create',{"data":{"name":f"{tag} {n}"}})['id'],"title":n}})['id']; later="2099-01-01T05:30:00Z"
    d=new('by hand'); s.must('crm.next_step.set',{"opportunity":d,"step":"not_suitable","reason":"تعطیل"}); out.append((f'the unsuitable deal of {tag}',d))
    d=new('first'); s.must('crm.next_step.set',{"opportunity":d,"step":"look_at_site","reason":""}); s.must('crm.first_contact.sent',{"opportunity":d,"way":"phone","text":"سلام","follow_up":later}); out.append((f'the called deal of {tag}',d))
    d=new('offer'); i=s.must('crm.offer.save',{"opportunity":d,"what_we_do":"a","included":"b","price_rial":1000,"valid_days":14})['id']; s.must('crm.offer.ready',{"id":i}); s.must('crm.offer.sent',{"id":i,"way":"bale","follow_up":later}); out.append((f'the offered deal of {tag}',d))
    return out
SIDE=["crm_outreach_draft_guard","crm_outreach_followup_opportunity","crm_crm_outreach_draft"]
def side(): return {t:sorted(rows(f'select * from {t}'),key=str) for t in SIDE}
def start(exe,name,before):
    s=Site(exe,name); time.sleep(1); now=side()
    for t in SIDE: check(all(x in now[t] for x in before[t]),f'{name}: its start leaves the {len(before[t])} rows of {t} as they were')
    return s
for k,v in [('old',OLD),('new',NEW)]: print(k,hashlib.sha256(open(v,'rb').read()).hexdigest()[:12])
shutil.rmtree(W+'site',ignore_errors=True); os.makedirs(W+'site')
open(CFG,'w').write(f'data_dir = "{W}site"\nbind = "127.0.0.1:18474"\nbase_url = "{B}"\ntimezone = "Asia/Tehran"\n')
for a,i in [(['migrate'],''),(['user','add','--username','owner','--role','admin'],'owner-password-1\n')]: subprocess.run([OLD]+a+['--config',CFG],input=i,text=True,check=True,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
rows('update site_modules set enabled=1')
s=Site(OLD,'1-old'); quiet={"quiet_from_hour":3,"quiet_to_hour":4}
s.must('crm.outreach.settings_set',{"optout_line":"x","recontact_days":0,"daily_cap":100,"pulse_enabled":True,"followup_asset_tag":"follow-up","max_followups":5,**quiet})
for t in ["a-message","follow-up"]: s.must('crm_growth_asset.create',{"data":{"kind":"message","title":"m","tag":t,"status":"approved","body":"سلام {business}"}})
sites=[('1-old',*make(s,'old'))]; other=make(s,'other')[0]; left=make(s,'left')[0]; s.stop()
due(sites[0][1]); s=Site(OLD,'2-old'); f=follow(sites[0][1]); check(bool(f),'2-old: a follow-up of the old program'); s.stop(); marks=[('the old program\'s follow-up',f)]; shuts=[('the old program\'s message',sites[0][2])]; steps=[]
for n,exe in [(3,NEW),(5,OLD),(7,NEW)]:
    who='new' if exe==NEW else 'old'; s=start(exe,f'{n}-{who}',side())
    for w,i in marks: held(s,i,other,w)
    for w,i in shuts: shut(s,i,w)
    for w,i in steps: stepped(s,i,w)
    steps+=choose(s,f'{n}-{who}')
    for w,i in steps[-3:]: stepped(s,i,w)
    d,x=make(s,f'by {n}'); shuts.append((f'the message of {n}-{who}',x))
    r=s.must('crm.outreach.draft',{"opportunity":other,"asset_tag":"a-message","channel":"manual"})['id']; s.must('crm.outreach.reject',{"id":r,"reason":"نه"}); shuts.append((f'the rejected of {n}-{who}',r))
    s.stop(); due(d); b=side(); s=start(exe,f'{n+1}-{who}',b); f=follow(d); check(bool(f),f'{n+1}-{who}: a follow-up of its own'); held(s,f,other,'its own follow-up'); marks.append((f'the follow-up of {n+1}-{who}',f)); s.stop()
# One of each is decided and removed by the program that did not make it.
s=start(OLD,'9-old',side())
for w,i in steps: stepped(s,i,w)
id=marks[-1][1]; s.must('crm.outreach.reject',{"id":id,"reason":"نه"}); shut(s,id,'a follow-up of the new program, rejected'); s.must('crm.outreach.erase',{"id":marks[1][1]}); s.stop()
s=start(NEW,'10-new',side())
for w,i in steps: stepped(s,i,w)
shut(s,id,'the same'); s.must('crm.outreach.erase',{"id":marks[0][1]}); s.must('crm.outreach.erase',{"id":id}); s.stop()
for t in ["crm_outreach_draft_guard","crm_outreach_followup","crm_outreach_followup_opportunity"]:
    n=rows(f'select count(*) from {t} where id not in (select id from crm_crm_outreach_draft)')[0][0]; check(n==0,f'the end: {t} holds no row of a draft that is gone ({n})')
check(rows('select count(*) from crm_outreach_seal')==[[0]],'the end: no seal is left')
print('BAD: '+str(len(bad)) if bad else 'all ok'); sys.exit(bool(bad))
