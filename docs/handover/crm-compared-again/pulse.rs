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
fn pick<'a>(r: &mut Rng, v: &[&'a str]) -> &'a str { v[r.n(v.len() as u64) as usize] }
async fn put(s: &Site, t: &str, id: String, data: Value, at: &str) {
    sqlx::query(sqlx::AssertSqlSafe(format!("INSERT INTO crm_crm_{t} (id, data, version, search_key, created_at, updated_at) VALUES (?, ?, 1, '', ?3, ?3)")))
        .bind(id).bind(data.to_string()).bind(at).execute(s.pool()).await.unwrap();
}
#[tokio::test]
async fn compare() {
    let s = Site::new(vec![Box::new(karb_module_crm::Crm)]).await;
    let mut o = Out { seen: HashMap::new() };
    let mut r = Rng(88172645463325252);
    for tag in ["followup-1", "referral-1"] { s.create("crm_growth_asset", json!({"kind": "message", "title": "m", "tag": tag, "status": "approved", "body": "سلام {business}"})).await.unwrap(); }
    s.run("crm.outreach.settings_set", json!({"pulse_enabled": true, "followup_asset_tag": "followup-1", "referral_asset_tag": "referral-1", "recontact_days": 3, "max_followups": 2})).await.unwrap();
    let days = ["2026-10-01T00:00:00.000Z", "2026-11-05T00:00:00.000Z", "2026-11-25T08:00:00.000Z", "2026-12-10T00:00:00.000Z", "2026-12-19T00:00:00.000Z"];
    let stages = ["discovered","qualified","demo_prepared","ready_for_contact","contacted","responded","meeting","proposal","negotiation","payment_received","onboarding","delivered","active","lost","demo","won", ""];
    for i in 0..300u64 {
        put(&s, "business", format!("b{i:04}"), json!({"name": format!("n{i}"), "do_not_contact": r.n(12) == 0}), days[0]).await;
        put(&s, "contact", format!("c{i:04}"), json!({"business": format!("b{i:04}"), "name": "x", "phone": if r.n(4) == 0 { Value::Null } else { json!(format!("0912000{i:04}")) }, "do_not_contact": r.n(15) == 0}), days[0]).await;
        let mut deal = json!({"business": format!("b{:04}", if r.n(40) == 0 { 9999 } else { i }), "title": "t", "stage": pick(&mut r, &stages), "lost_reason": "x"});
        if deal["stage"] == "" { deal.as_object_mut().unwrap().remove("stage"); }
        match r.n(6) { 0 => {}, 1 => deal["next_follow_up"] = Value::Null, 2 => deal["next_follow_up"] = json!(pick(&mut r, &["", "bad day", "2027-02-01T00:00:00.000Z"])), _ => deal["next_follow_up"] = json!(pick(&mut r, &days)) }
        match r.n(4) { 0 => deal["stale"] = json!(true), 1 => deal["stale"] = json!(1), 2 => deal["stale"] = json!(false), _ => {} }
        if r.n(3) == 0 { deal["won_at"] = json!(pick(&mut r, &days)); }
        put(&s, "opportunity", format!("o{i:04}"), deal, pick(&mut r, &days)).await;
        for k in 0..r.n(5) {
            let mut d = json!({"opportunity": format!("o{i:04}"), "asset_tag": "x", "channel": pick(&mut r, &["manual","sms","bale"]), "body": "b", "state": pick(&mut r, &["sent","sent_manual","sent","sent","rejected","failed","queued","approved","draft"]), "decided_at": pick(&mut r, &days),
                "reason": pick(&mut r, &["", "", "پیگیری خودکار", "پیگیری خودکار: نه", "درخواست معرفی", "نه پیگیری خودکار"])});
            if r.n(2) == 0 { d["contact"] = json!(format!("c{i:04}")); }
            if r.n(12) == 0 { d.as_object_mut().unwrap().remove("state"); }
            if r.n(12) == 0 { d.as_object_mut().unwrap().remove("reason"); }
            if r.n(12) == 0 { d["decided_at"] = Value::Null; }
            put(&s, "outreach_draft", format!("d{i:04}{k}"), d, days[0]).await;
        }
        for k in 0..r.n(4) {
            put(&s, "activity", format!("a{i:04}{k}"), json!({"opportunity": format!("o{i:04}"), "kind": "note", "summary": "s", "occurred_at": pick(&mut r, &["2026-10-01T00:00:00.000Z", "2026-11-05T00:00:00.000Z", "2026-12-10T00:00:00.000Z", "bad"])}), pick(&mut r, &days)).await;
        }
    }
    let ix: Vec<String> = sqlx::query_scalar("SELECT name FROM sqlite_master WHERE type='index' AND tbl_name='crm_crm_opportunity' AND sql LIKE '%json_extract%'").fetch_all(s.pool()).await.unwrap();
    for (tick, now) in ["2026-12-20T09:00:00Z", "2026-12-20T09:10:00Z", "2026-12-20T09:20:00Z", "2026-12-20T09:30:00Z", "2026-12-24T09:00:00Z", "2027-03-01T09:00:00Z", "2027-03-01T09:10:00Z"].iter().enumerate() {
        if tick == 5 {
            for n in &ix { sqlx::query(sqlx::AssertSqlSafe(format!("DROP INDEX {n}"))).execute(s.pool()).await.unwrap(); }
            sqlx::query("UPDATE crm_crm_opportunity SET data = 'not json' WHERE id IN ('o0003','o0044')").execute(s.pool()).await.unwrap();
        }
        let who = karb_core::sdk::Actor { perms: vec!["crm:system".into()], ..karb_core::sdk::Actor::system() };
        let out = s.run_at(&who, "crm.pulse.run", json!({}), now.parse().unwrap()).await;
        o.say("pulse", &format!("{out:?}"));
        for i in 0..300 {
            let out = s.run_at(&who, "crm.referral.ask", json!({"entity_type": "crm_opportunity", "entity_id": format!("o{i:04}"), "event": "crm_opportunity.updated", "at": now}), now.parse().unwrap()).await;
            if !format!("{out:?}").contains("not_won") { o.say("ask", &format!("{i} {out:?}")); }
        }
    }
    dump(&s, &mut o).await;
}
