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
    s.run("crm.outreach.settings_set", json!({"optout_line": "لغو ۱۱", "daily_cap": 200})).await.unwrap();
    let at = "2026-12-01T00:00:00.000Z";
    let days = ["2026-12-05T00:00:00.000Z", "2026-12-10T00:00:00.000Z", "2026-12-15T00:00:00.000Z"];
    let stages = ["proposal","proposal","proposal","proposal","proposal","payment_received","onboarding","delivered","active","won","lost","negotiation",""];
    for i in 0..400u64 {
        let phone = |r: &mut Rng| match r.n(5) { 0 => Value::Null, 1 => json!(""), 2 => json!(format!("0713230{:04}", r.n(500))), _ => json!(format!("0912 000 {:04}", r.n(700))) };
        let own = phone(&mut r);
        put(&s, "business", format!("b{i:04}"), json!({"name": format!("نام {}", r.n(300)), "category": pick(&mut r, &["a","b"]), "phone": own, "do_not_contact": r.n(25) == 0}), at).await;
        for k in 0..r.n(4) {
            let p = phone(&mut r);
            put(&s, "contact", format!("c{i:04}{k}"), json!({"business": format!("b{i:04}"), "name": "x", "phone": p, "bale_id": if r.n(6) == 0 { json!(format!("7{i}{k}")) } else { Value::Null }, "offers_ok": r.n(3) == 0, "do_not_contact": r.n(40) == 0}), pick(&mut r, &days)).await;
        }
        for k in 0..1 + r.n(2) {
            let id = format!("o{i:04}{k}");
            let mut deal = json!({"business": format!("b{:04}", if r.n(60) == 0 { 9999 } else { i }), "title": "t", "stage": pick(&mut r, &stages), "lost_reason": "x"});
            if deal["stage"] == "" { deal.as_object_mut().unwrap().remove("stage"); }
            put(&s, "opportunity", id.clone(), deal, at).await;
            for a in 0..r.n(3) { put(&s, "activity", format!("a{id}{a}"), json!({"opportunity": id, "kind": pick(&mut r, &["note","note","call","reply","meeting"]), "summary": "s", "occurred_at": pick(&mut r, &days)}), at).await; }
            if r.n(4) == 0 {
                let mut d = json!({"opportunity": id, "asset_tag": "x", "channel": "manual", "body": "b", "state": pick(&mut r, &["sent","rejected","draft","approved","queued"])});
                if r.n(4) == 0 { d.as_object_mut().unwrap().remove("state"); }
                put(&s, "outreach_draft", format!("d{id}"), d, at).await;
            }
            let n = (i * 10 + k) as i64;
            sqlx::query("INSERT INTO crm_offer (id, opportunity_id, business_id, state, token, what_we_do, included, not_included, price_rial, payment_terms, valid_days, valid_until, sent_at, interested_at) VALUES (?, ?, ?, ?, ?, '', '', '', 1, '', 30, ?, ?, ?)")
                .bind(n).bind(&id).bind(format!("b{i:04}")).bind(if r.n(12) == 0 { "draft" } else { "ready" }).bind(format!("tok{n}")).bind(if r.n(12) == 0 { "2026-12-19" } else { "2026-12-20" })
                .bind(if r.n(12) == 0 { None } else { Some("2026-12-10T00:00:00.000Z") }).bind(if r.n(12) == 0 { Some(at) } else { None }).execute(s.pool()).await.unwrap();
            if r.n(12) != 0 { sqlx::query("INSERT INTO crm_offer_seen (offer, opened_at, nudged_at) VALUES (?, ?, ?)").bind(n).bind(at).bind(if r.n(12) == 0 { Some(at) } else { None }).execute(s.pool()).await.unwrap(); }
        }
    }
    let now = "2026-12-20T09:00:00Z";
    for kind in ["service", "offer"] {
        let all = run(&s, &mut o, "crm.notice.clients", json!({"kind": kind}), now).await;
        let ids: Vec<Value> = all["clients"].as_array().unwrap().iter().map(|c| c["business"].clone()).collect();
        let body = "سلام {name}، خبری داریم.";
        run(&s, &mut o, "crm.notice.preview", json!({"kind": kind, "body": body, "businesses": ids}), now).await;
        run(&s, &mut o, "crm.notice.send", json!({"key": format!("k-{kind}"), "kind": kind, "body": body, "businesses": ids, "confirmed": ids.len()}), now).await;
    }
    let who = karb_core::sdk::Actor { perms: vec!["crm:system".into()], ..karb_core::sdk::Actor::system() };
    for m in 0..12 {
        if m == 3 { sqlx::query("UPDATE crm_crm_contact SET data = json_set(data, '$.do_not_contact', json('true')) WHERE id LIKE '%50'").execute(s.pool()).await.unwrap(); }
        let out = s.run_at(&who, "crm.notice.feed", json!({}), format!("2026-12-20T09:{m:02}:00Z").parse().unwrap()).await;
        o.say("feed", &format!("{out:?}"));
    }
    for kind in ["service", "offer"] { run(&s, &mut o, "crm.notice.result", json!({"key": format!("k-{kind}")}), now).await; }
    for i in 0..400 { for k in 0..2 {
        run(&s, &mut o, "crm.offer.nudge", json!({"id": i * 10 + k, "body": karb_module_crm::NUDGE_TEXT}), if i < 200 { "2026-12-20T10:00:00Z" } else { "2026-12-20T20:29:00Z" }).await;
    } }
    let rows: Vec<(String, String, String, String)> = sqlx::query_as("SELECT channel, recipient, body, status FROM outbox ORDER BY rowid").fetch_all(s.pool()).await.unwrap();
    for x in rows { o.say("outbox", &format!("{x:?}")); }
    let rows: Vec<(i64, Option<String>)> = sqlx::query_as("SELECT offer, nudged_at FROM crm_offer_seen ORDER BY offer").fetch_all(s.pool()).await.unwrap();
    for x in rows { o.say("seen", &format!("{x:?}")); }
    dump(&s, &mut o).await;
    // One broken row in each table in turn: an error, not a shorter list.
    for t in ["crm_crm_contact", "crm_crm_business", "crm_crm_opportunity"] {
        let ix: Vec<String> = sqlx::query_scalar("SELECT name FROM sqlite_master WHERE type='index' AND tbl_name=? AND sql LIKE '%json_extract%'").bind(t).fetch_all(s.pool()).await.unwrap();
        for n in ix { sqlx::query(sqlx::AssertSqlSafe(format!("DROP INDEX {n}"))).execute(s.pool()).await.unwrap(); }
        sqlx::query(sqlx::AssertSqlSafe(format!("UPDATE {t} SET data = 'not json' WHERE rowid = 5"))).execute(s.pool()).await.unwrap();
        o.say(t, if s.run("crm.notice.clients", json!({})).await.is_err() { "error" } else { "a list" });
        sqlx::query(sqlx::AssertSqlSafe(format!("UPDATE {t} SET data = '{{\"name\":\"x\"}}' WHERE rowid = 5"))).execute(s.pool()).await.unwrap();
    }
}
