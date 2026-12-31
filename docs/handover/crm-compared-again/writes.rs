//! The six writes of crm-writes-1 and what stands beside them: every side table whole, after every step.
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
struct Rng(u64);
impl Rng { fn n(&mut self, m: u64) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 % m } }
fn pick<'a>(r: &mut Rng, v: &[&'a str]) -> &'a str { v[r.n(v.len() as u64) as usize] }
async fn sides(s: &Site, o: &mut Out) {
    for t in ["crm_notice", "crm_notice_to", "crm_offer_seen", "crm_outreach_draft_guard", "crm_outreach_followup", "crm_outreach_followup_opportunity", "crm_outreach_seal", "crm_stage_seen", "crm_stage_change", "outbox"] {
        let cols: Vec<String> = sqlx::query_scalar("SELECT name FROM pragma_table_info(?) WHERE name NOT IN ('created_at','updated_at','claimed_at','next_attempt_at','seq')").bind(t).fetch_all(s.pool()).await.unwrap();
        let what = cols.iter().map(|c| format!("quote(\"{c}\")")).collect::<Vec<_>>().join("||' '||");
        let rows: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT {what} FROM {t} ORDER BY rowid"))).fetch_all(s.pool()).await.unwrap();
        for r in rows { o.say(t, &r); }
    }
    let ev: Vec<(String, String, String, Option<String>)> = sqlx::query_as("SELECT entity_type, event, entity_id, coalesce(command,'')||coalesce(after,'') FROM event_log ORDER BY rowid DESC LIMIT 12").fetch_all(s.pool()).await.unwrap();
    for e in ev { o.say("event", &format!("{e:?}")); }
}
#[tokio::test]
async fn compare() {
    let mut o = Out { seen: HashMap::new() };
    for seed in [88172645463325252u64, 4711, 90210] {
        let s = Site::new(vec![Box::new(karb_module_crm::Crm)]).await;
        let schema: Vec<String> = sqlx::query_scalar("SELECT coalesce(sql,name) FROM sqlite_master WHERE name LIKE 'crm%' ORDER BY name").fetch_all(s.pool()).await.unwrap();
        for x in schema { o.say("schema", &x.split_whitespace().collect::<Vec<_>>().join(" ")); }
        let mut r = Rng(seed);
        let day = |m: u64| format!("2026-12-20T{:02}:{:02}:00Z", 7 + m / 60, m % 60);
        s.run("crm.outreach.settings_set", json!({"optout_line": "لغو ۱۱", "daily_cap": 45})).await.unwrap();
        s.create("crm_growth_asset", json!({"kind": "message", "title": "m", "tag": "a-message", "status": "approved", "body": "سلام {business}"})).await.unwrap();
        let (mut firms, mut deals, mut drafts) = (vec![], vec![], vec![]);
        for i in 0..70 {
            let b = s.create("crm_business", json!({"name": format!("نام {i}"), "phone": if r.n(6) == 0 { json!("") } else { json!(format!("0912000{i:04}")) }})).await.unwrap();
            if r.n(3) == 0 { s.create("crm_contact", json!({"business": b, "name": "x", "phone": format!("0935000{i:04}"), "offers_ok": true, "bale_id": if r.n(2) == 0 { json!(format!("77{i}")) } else { Value::Null }})).await.unwrap(); }
            let d = s.create("crm_opportunity", json!({"business": b, "title": "t", "stage": pick(&mut r, &["proposal", "proposal", "active", "delivered", "payment_received"])})).await.unwrap();
            let id = i as i64 + 1;
            sqlx::query("INSERT INTO crm_offer (id, opportunity_id, business_id, state, token, what_we_do, included, not_included, price_rial, payment_terms, valid_days, valid_until, sent_at) VALUES (?1, ?2, ?3, 'ready', 'tok'||?1, '', '', '', 1, '', 30, '2026-12-30', '2026-12-10T00:00:00.000Z')").bind(id).bind(&d).bind(&b).execute(s.pool()).await.unwrap();
            if r.n(3) > 0 { sqlx::query("INSERT INTO crm_offer_seen (offer, opened_at) VALUES (?, '2026-12-11T00:00:00.000Z')").bind(id).execute(s.pool()).await.unwrap(); }
            firms.push(b); deals.push(d);
        }
        let who = karb_core::sdk::Actor { perms: vec!["crm:system".into()], ..karb_core::sdk::Actor::system() };
        for step in 0..260u64 {
            let at = day(step);
            match r.n(12) {
                0 | 1 => {
                    let some: Vec<Value> = (0..1 + r.n(14)).map(|_| json!(firms[r.n(70) as usize])).collect();
                    let key = pick(&mut r, &["k1", "k2", "k3", "کلید ۴", "k5", "k6", "k 7"]).to_owned();
                    let kind = pick(&mut r, &["service", "service", "offer"]).to_owned();
                    run(&s, &mut o, "crm.notice.send", json!({"key": key, "kind": kind, "body": "سلام", "businesses": some, "confirmed": some.len()}), &at).await;
                }
                2 | 3 => { let x = s.run_at(&who, "crm.notice.feed", json!({}), at.parse().unwrap()).await; o.say("feed", &format!("{x:?}")); }
                4 => { let key = pick(&mut r, &["k1", "k2", "k3", "کلید ۴", "k5", "none"]).to_owned(); run(&s, &mut o, "crm.notice.stop", json!({"key": key}), &at).await; run(&s, &mut o, "crm.notice.result", json!({"key": key}), &at).await; }
                5 | 6 => { run(&s, &mut o, "crm.offer.nudge", json!({"id": 1 + r.n(72), "body": karb_module_crm::NUDGE_TEXT}), &at).await; }
                7 => {
                    let d = &deals[r.n(70) as usize];
                    let v = run(&s, &mut o, "crm.outreach.draft", json!({"opportunity": d, "asset_tag": "a-message", "channel": "manual"}), &at).await;
                    if let Some(id) = v["id"].as_str() {
                        if r.n(2) == 0 { sqlx::query("INSERT INTO crm_outreach_followup_opportunity (id, opportunity) VALUES (?, ?)").bind(id).bind(d).execute(s.pool()).await.unwrap(); }
                        drafts.push(id.to_owned());
                    }
                }
                8 if !drafts.is_empty() => {
                    let id = drafts[r.n(drafts.len() as u64) as usize].clone();
                    let v = s.get("crm_outreach_draft", &id).await.map_or(1, |x| x["version"].as_i64().unwrap());
                    let cmd = pick(&mut r, &["crm.outreach.approve", "crm_outreach_draft.delete", "crm_outreach_draft.delete", "crm.outreach.reject"]).to_owned();
                    let input = if cmd.ends_with("reject") { json!({"id": id, "reason": "x"}) } else { json!({"id": id, "version": v + i64::from(r.n(5) == 0)}) };
                    run(&s, &mut o, &cmd, input, &at).await;
                }
                9 | 10 => {
                    let id = &deals[r.n(70) as usize];
                    if let Some(x) = s.get("crm_opportunity", id).await {
                        if r.n(4) == 0 { run(&s, &mut o, "crm_opportunity.delete", json!({"id": id, "version": x["version"]}), &at).await; }
                        else { let mut d = x["data"].clone(); d["stage"] = json!(pick(&mut r, &["proposal", "active", "negotiation", "delivered"])); run(&s, &mut o, "crm_opportunity.update", json!({"id": id, "version": x["version"], "data": d}), &at).await; }
                    }
                }
                _ => { let id = &firms[r.n(70) as usize]; if let Some(x) = s.get("crm_business", id).await { let mut d = x["data"].clone(); d["do_not_contact"] = json!(r.n(2) == 0); run(&s, &mut o, "crm_business.update", json!({"id": id, "version": x["version"], "data": d}), &at).await; } }
            }
            if step % 4 == 0 { sides(&s, &mut o).await; }
        }
        sides(&s, &mut o).await;
    }
}
