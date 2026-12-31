"""seed.py DB N NOW_ISO: made-up deals, activities, payments and stage changes around NOW."""
import sqlite3,sys,json,random,datetime as D
db,n,now=sys.argv[1],int(sys.argv[2]),D.datetime.fromisoformat(sys.argv[3].replace('Z','+00:00'))
r=random.Random(7); c=sqlite3.connect(db); f=lambda d:d.strftime('%Y-%m-%dT%H:%M:%S.')+'%03dZ'%(d.microsecond//1000)
for t in ('crm_crm_activity','crm_crm_opportunity','crm_crm_business','crm_payment','crm_stage_change','crm_stage_seen'): c.execute(f'DELETE FROM {t}')
ST=["discovered","qualified","demo_prepared","ready_for_contact","contacted","responded","meeting","demo","proposal","negotiation","won","payment_received","onboarding","delivered","active","lost"]
CU=["won","payment_received","onboarding","delivered","active"]
WHY=["","  ","گران بود","آدرس نداشت","پاسخ نداد","ژاله رقیب"," گران بود ","چاپ","یک دلیل","کافی نبود","۲ دلیل","Already has one"]
SRC=["unknown","own_network","referral","discovery","inbound_form","partner","other",None]
def put(t,i,d,at): c.execute(f"INSERT INTO {t} (id,data,version,search_key,created_at,updated_at) VALUES (?,?,1,'',?,?)",(i,json.dumps(d,ensure_ascii=False),f(at),f(at)))
def near():  # around midnights in several zones, and anywhere
    k=r.random()
    if k<.5:
        day=(now-D.timedelta(days=r.randrange(0,64))).date(); h=r.choice([(20,30),(0,0),(23,0),(7,0),(8,0),(15,0),(20,29),(23,59)]); return D.datetime(day.year,day.month,day.day,h[0],h[1],tzinfo=D.timezone.utc)+D.timedelta(milliseconds=r.choice([-1,0,1,59999]))
    if k<.6: return now+D.timedelta(hours=r.randrange(1,60))
    return now-D.timedelta(minutes=r.randrange(0,64*1440))
for i in range(n):
    b=f'b{i:05}'
    if r.random()>.05: put('crm_crm_business',b,{"name":f"کسب‌وکار {i}"},now)   # the rest: deleted
    st=r.choice(ST); d={"business":b,"title":f"فرصت {i}","stage":st,"acquisition_source":r.choice(SRC)}
    if d["acquisition_source"] is None: del d["acquisition_source"]
    if r.random()<.03: del d["stage"]; st="discovered"
    if st=="lost": d["lost_reason"]=r.choice(WHY)
    if st in CU:
        v=r.choice([None,0,5_000_000+i,120_000_000,"skip"]); 
        if v!="skip": d["won_value_rial"]=v
        if r.random()<.9: d["won_at"]=r.choice([f(near()),f(near()),f(near()),None,"","not a day",near().date().isoformat()])
    if r.random()<.4: d["demo_url"]=r.choice(["https://a.example.test/","",f"https://d{i}.example.test/"])
    put('crm_crm_opportunity',f'o{i:05}',d,now-D.timedelta(minutes=r.randrange(1,90*1440)))
    path=[s for s in ST if r.random()<.3]
    if r.random()<.3: r.shuffle(path)
    p=None
    for s in path: c.execute("INSERT INTO crm_stage_change (opportunity_id,from_stage,to_stage,at,actor,actor_kind) VALUES (?,?,?,?,'x','human')",(f'o{i:05}',p,s,f(now))); p=s
    for k in range(r.choice([0,1,1,3,6])): put('crm_crm_activity',f'a{i:05}{k}',{"opportunity":f'o{i:05}',"kind":r.choice(["call","message","outreach_sent","reply","demo","note","meeting","link_opened"]),"occurred_at":r.choice([f(near())]*12+["",None,"bad",near().date().isoformat(),near().astimezone(D.timezone(D.timedelta(hours=3,minutes=30))).isoformat()]),"summary":"x"},now)
    if st in CU and r.random()<.7 or r.random()<.03:
        for k in range(r.choice([1,1,2])): c.execute("INSERT INTO crm_payment (opportunity_id,business_id,amount_rial,paid_on,reference,verified_by,verified_at,voided_at) VALUES (?,?,?,?,?,?,?,?)",(f'o{i:05}' if r.random()>.03 else 'gone',r.choice([b,b,b,"",f'b{max(0,i-1):05}']),r.choice([1_000_000,25_000_000,999]),now.date().isoformat(),"r","x",f(now),f(now) if r.random()<.15 else None))
c.execute("UPDATE crm_stage_since SET at=?",(f(now-D.timedelta(days=40)),)); c.commit()
