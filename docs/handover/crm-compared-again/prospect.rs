use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Value, json, sqlx};
use std::collections::HashMap;
/// Prints every answer and the tables after it, ids and tags numbered.
struct Out { seen: HashMap<String, usize> }
impl Out {
    fn say(&mut self, what: &str, v: &str) {
        let mut line = String::new(); let mut word = String::new();
        for c in v.chars().chain([' ']) {
            if c.is_ascii_hexdigit() || c == '-' { word.push(c); continue; }
            if word.len() == 36 || word.len() == 12 { let n = self.seen.len(); let n = *self.seen.entry(word.clone()).or_insert(n); line += &format!("#{n}"); } else { line += &word; }
            word.clear(); line.push(c);
        }
        println!("CMP {what}: {line}");
    }
}
async fn run(s: &Site, o: &mut Out, cmd: &str, input: Value, now: &str) -> Value {
    let r = s.run_at(s.owner(), cmd, input, now.parse().unwrap()).await;
    o.say(cmd, &format!("{r:?}"));
    r.unwrap_or_default()
}
async fn dump(s: &Site, o: &mut Out) {
    for t in ["crm_business", "crm_opportunity", "crm_activity", "crm_site_audit", "crm_outreach_draft"] {
        let rows: Vec<(String, String, i64)> = sqlx::query_as(sqlx::AssertSqlSafe(format!("SELECT id, data, version FROM crm_{t} ORDER BY rowid"))).fetch_all(s.pool()).await.unwrap();
        for r in rows { o.say(t, &format!("{r:?}")); }
    }
    let ev: Vec<(String, String, Option<String>)> = sqlx::query_as("SELECT entity_type, event, after FROM event_log ORDER BY rowid").fetch_all(s.pool()).await.unwrap();
    for e in ev { o.say("event", &format!("{e:?}")); }
}

struct Rng(u64);
impl Rng { fn n(&mut self, m: u64) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 % m } }
#[tokio::test]
async fn compare() {
    let s = Site::new(vec![Box::new(karb_module_crm::Crm)]).await;
    let mut o = Out { seen: HashMap::new() };
    let mut r = Rng(88172645463325252);
    s.create("crm_growth_asset", json!({"kind": "message", "title": "m", "tag": "first-contact", "status": "approved", "body": "سلام {business}، {finding}."})).await.unwrap();
    let now = "2026-12-20T09:00:00Z";
    let mut biz: Vec<String> = Vec::new();
    for i in 0..260 {
        let k = r.n(90);
        let looked = ["2026-12-19T00:00:00.000Z", "2026-12-18T00:00:00.000Z", "2026-06-01T00:00:00.000Z"][r.n(3) as usize];
        let b = json!({"name": format!("کلینیک {}", r.n(140)), "city": (["شیراز", "تهران"][r.n(2) as usize]), "category": "dental clinic",
            "phone": if r.n(3) == 0 { String::new() } else { format!("+98713230{:04}", r.n(300)) },
            "website": if r.n(3) == 0 { String::new() } else { format!("https://c{}.example.ir", r.n(160)) },
            "source": "osm", "source_ref": format!("osm:node/{k}")});
        let audit = if r.n(4) == 0 { Value::Null } else { json!({"status": "ok", "https": r.n(2)==0, "mobile": r.n(2)==0, "booking": r.n(2)==0, "contact": r.n(2)==0, "checked_at": looked}) };
        let mut p = json!({"business": b, "audit": audit, "campaign": "c", "asset_tag": "first-contact", "min_score": r.n(3) * 20});
        if r.n(5) == 0 { p["update_only"] = json!(true); }
        let out = if r.n(6) == 0 { run(&s, &mut o, "crm.import", json!({"prospects": [p, {"business": 1}]}), now).await } else { run(&s, &mut o, "crm.prospect.file", p, now).await };
        if let Some(b) = out["business"].as_str() && !biz.iter().any(|x| x == b) { biz.push(b.to_owned()); }
        if i % 3 == 0 && !biz.is_empty() {
            let b = biz[r.n(biz.len() as u64) as usize].clone();
            let stage = ["discovered","qualified","contacted","lost","active"][r.n(5) as usize];
            match r.n(6) {
                0 => { let _ = s.create("crm_opportunity", json!({"business": b, "title": "دستی", "stage": stage, "lost_reason": "x"})).await; }
                1 => { s.create("crm_contact", json!({"business": b, "name": "x", "phone": format!("0912000{:04}", r.n(300)), "do_not_contact": r.n(3) == 0})).await.unwrap(); }
                n => {
                    let deals: Vec<String> = sqlx::query_scalar("SELECT id FROM crm_crm_opportunity WHERE json_extract(data,'$.business') = ? ORDER BY rowid").bind(&b).fetch_all(s.pool()).await.unwrap();
                    if let Some(d) = deals.last() {
                        if n < 4 { let kind = ["note","call","reply","demo","message"][r.n(5) as usize]; s.create("crm_activity", json!({"opportunity": d, "kind": kind, "occurred_at": now, "summary": "s"})).await.unwrap(); }
                        else if n == 4 { sqlx::query("UPDATE crm_crm_opportunity SET data = json_remove(data, '$.stage', '$.first_draft_at') WHERE id = ?").bind(d).execute(s.pool()).await.unwrap(); }
                        else { sqlx::query("UPDATE crm_crm_opportunity SET data = json_set(data, '$.stage', ?) WHERE id = ?").bind(stage).bind(d).execute(s.pool()).await.unwrap(); }
                    }
                }
            }
        }
    }
    dump(&s, &mut o).await;
}
