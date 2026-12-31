"""One booking that can't be written any more, among good ones: who is reminded? One program, made-up data.
  python3 -I odd-row.py KARB PACK EMPTY_FOLDER      (sites start in a zone where it is evening now)"""
import datetime as D, json, os, shutil, sqlite3, subprocess, sys, time, urllib.error, urllib.request
K,P,W=[os.path.abspath(x) for x in sys.argv[1:4]]; o=urllib.request.build_opener(urllib.request.ProxyHandler({}))
now=D.datetime.now(D.timezone.utc).replace(microsecond=0); off=next(h for h in (10,9,8,11,12,7,5.5,3,2,1) if 18<=(now+D.timedelta(hours=h)).hour<23) if any(18<=(now+D.timedelta(hours=h)).hour<23 for h in (10,9,8,11,12)) else 10
zone={10:"Australia/Brisbane",9:"Asia/Tokyo",8:"Asia/Singapore",11:"Pacific/Noumea",12:"Pacific/Tarawa"}[off]
iso=lambda t:t.strftime('%Y-%m-%dT%H:%M:%S.000Z')
def run(name,bad,jobs):
    d=f"{W}/{name}"; shutil.rmtree(d,ignore_errors=True); os.makedirs(d+"/data"); B="http://127.0.0.1:18495"
    open(d+"/c.toml","w").write(f'data_dir = "{d}/data"\nbind = "127.0.0.1:18495"\nbase_url = "{B}"\ntimezone = "{zone}"\n')
    k=lambda *a,i="":subprocess.run([K,*a,"--config",d+"/c.toml"],input=i,text=True,check=True,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
    k("migrate"); k("user","add","--username","owner","--role","admin",i="owner-password-1\n"); k("pack","apply","--pack",P)
    db=sqlite3.connect(d+"/data/karb.db",timeout=30); q=lambda s,*a:db.execute(s,a).fetchall()
    q("update site_modules set enabled=1"); db.commit()
    def start():
        p=subprocess.Popen([K,"serve","--config",d+"/c.toml"],stdout=open(d+"/log","a"),stderr=subprocess.STDOUT)
        for _ in range(240):
            try: o.open(B+"/healthz",timeout=5); return p
            except OSError: time.sleep(.25)
    def ask(m,u,b=None,ck=None):
        h={"Origin":B,"Content-Type":"application/json"}; h.update({"Cookie":ck} if ck else {})
        try: x=o.open(urllib.request.Request(B+u,json.dumps(b).encode() if b is not None else None,h,method=m),timeout=60)
        except urllib.error.HTTPError as e: x=e
        return x.status,x.headers,x.read().decode()
    p=start()
    try:
        ck=ask("POST","/v1/auth/login",{"username":"owner","password":"owner-password-1"})[1]["Set-Cookie"].split(";")[0]
        svc=q("select id from appointments_service order by id")[0][0]; loc=q("select id from appointments_location order by id")[0][0]; prov=q("select id from appointments_provider order by id")[0][0]
        base=(now+D.timedelta(hours=off)).date()+D.timedelta(days=1); ids=[]
        sw={"online":True,"sms_code":False,"confirmation":"auto","payment":"none","any_provider":True,"assignment":"earliest","location_modes":["in_person"],"buffer_before_min":0,"buffer_after_min":0,"start_step_min":15,"min_notice_min":0,"horizon_days":60,"hold_min":10,"closed_weekdays":[],"self_cancel":True,"cancel_window_hours":2,"reminder":True,"reminder_hour":23 if jobs else 1,"owner_alert":"none","max_future_with_code":3,"max_future_without_code":2}
        for n in range(3):
            s=D.datetime.combine(base,D.time(9+n),D.timezone.utc)-D.timedelta(hours=off)
            r=ask("POST","/v1/entities/booking",{"data":{"service":svc,"provider":prov,"location":loc,"location_mode":"in_person","start_at":iso(s),"end_at":iso(s+D.timedelta(minutes=20)),"local_date":str(base),"status":"booked" if jobs else "cancelled","name":f"نمونه {n}","mobile":f"0912000000{n}","tracking_code":f"N-{n}","source":"web","switches":sw}},ck)
            if r[0]>=300: print(r[0],r[2][:600]); return
            ids.append(json.loads(r[2])["id"])
        p.terminate(); p.wait(30)
        # The rows as an old version left them: booked, the middle one odd.
        for n,i in enumerate(ids):
            q("update appointments_booking set data=json_set(data,'$.status','booked') where id=?",i)
            if n==1 and bad: q(f"update appointments_booking set data=json_set(data,'$.{bad[0]}',?) where id=?",bad[1],i)
        if jobs:
            for i in ids: q("update appointments_booking set data=json_set(data,'$.switches.reminder_hour',1) where id=?",i)
            t='2020-01-01T00:00:00.000Z'; print("  jobs made:",q("select count(*) from job_once where command='appointment.remind'")[0][0]); q("update job_once set run_at=? where command='appointment.remind'",t)
        q("update job_state set next_run_at='2020-01-01T00:00:00.000Z' where name='appointments.due'") if q("select 1 from pragma_table_info('job_state') where name='next_run_at'") else q("delete from job_state where name='appointments.due'")
        db.commit(); p=start()
        for t in (8,20):
            time.sleep(8)
            db.commit(); print(f"  after {t:2} s: reminded",[bool(q("select json_extract(data,'$.reminded_at') from appointments_booking where id=?",i)[0][0]) for i in ids],"| pass:",q("select last_outcome,failures from job_state where name='appointments.due'"),"| own jobs:",q("select command,status,attempts,last_outcome from job_once where command='appointment.remind'"))
    finally: p.terminate(); p.wait(30); db.close()
for name,bad in (("good",None),("number",("mobile","12")),("name",("name",""))): print(name,bad,flush=True); run(name,bad,False)
print("number, each booking with its own job",flush=True); run("own",("mobile","12"),True)
print("a number from abroad, second language off again",flush=True); run("abroad",("mobile","+14155550123"),False)
