//! By use, old against new: writes what happened to $OUT; ids and random codes are levelled afterwards.
use chrono::{DateTime, Duration, Utc};
use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Actor, CommandError, Value, json, sqlx};
use karb_module_appointments::Appointments;
use karb_module_appointments::browse::slot_token;
use std::io::Write;
use std::sync::Arc;

struct Rng(u64);
impl Rng {
    fn n(&mut self, m: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 33) as usize) % m
    }
}
struct Log(std::fs::File);
impl Log {
    fn new(n: &str) -> Log {
        Log(std::fs::File::create(format!("{}/{n}.txt", std::env::var("OUT").unwrap())).unwrap())
    }
    fn say(&mut self, t: impl std::fmt::Display) {
        writeln!(self.0, "{t}").unwrap();
    }
}
fn show(r: &Result<Value, CommandError>) -> String {
    match r {
        Ok(v) => format!("ok {v}"),
        Err(e) => format!("ERR {e:?}"),
    }
}
fn now() -> DateTime<Utc> {
    "2026-12-12T08:00:00Z".parse().unwrap()
}
fn wed(m: i64) -> DateTime<Utc> {
    let d: DateTime<Utc> = "2026-12-16T05:30:00Z".parse().unwrap();
    d + Duration::minutes(m)
}
fn visitor() -> Actor {
    Actor::visitor(vec!["appointment:visit".to_owned()])
}
struct World {
    s: Site,
    svc: String,
    p: Vec<String>,
    loc: String,
}
async fn world(settings: Value) -> World {
    let s = Site::new(vec![Box::new(karb_module_crm::Crm), Box::new(Appointments)]).await;
    let mut d = json!({"key": "site"});
    for (k, v) in settings.as_object().unwrap() {
        d[k] = v.clone();
    }
    s.create("booking_settings", d).await.unwrap();
    let loc = s.create("location", json!({"name": "کلینیک", "timezone": "Asia/Tehran", "phone": "071-3234 5678"})).await.unwrap();
    let svc = s.create("service", json!({"name": "ویزیت", "duration_min": 30, "location": loc})).await.unwrap();
    let mut p = vec![];
    for n in ["دکتر الف", "دکتر ب"] {
        let id = s.create("provider", json!({"name": n, "location": loc})).await.unwrap();
        for wd in ["sat", "sun", "mon", "tue", "wed", "thu"] {
            s.create("availability_rule", json!({"provider": id, "weekday": wd, "start": "09:00", "end": "12:00"})).await.unwrap();
        }
        s.create("provider_service", json!({"provider": id, "service": svc})).await.unwrap();
        p.push(id);
    }
    World { s, svc, p, loc }
}
impl World {
    async fn hold(&self, who: Option<usize>, slot: i64, mobile: &str, key: Option<&str>, at: DateTime<Utc>) -> Result<Value, CommandError> {
        let t = slot_token(&self.svc, who.map(|i| self.p[i].as_str()), wed(slot));
        let mut i = json!({"token": t, "name": "مریم آزمایشی", "mobile": mobile, "answers": {}, "cancel_base": "https://clinic.example"});
        if let Some(k) = key {
            i["idempotency_key"] = json!(k);
        }
        self.s.run_at(&visitor(), "appointment.hold", i, at).await
    }
    async fn cancel(&self, token: &str, go: bool, at: DateTime<Utc>) -> Result<Value, CommandError> {
        self.s.run_at(&visitor(), "appointment.cancel_by_link", json!({"token": token, "cancel": go}), at).await
    }
    async fn text(&self, id: &str) -> String {
        let Some(b) = self.s.get("booking", id).await else { return "gone".into() };
        let mut c = self.s.pool().acquire().await.unwrap();
        karb_module_appointments::approval_text(&mut c, &b["data"]).await.unwrap_or_else(|e| format!("{e:?}"))
    }
    async fn approve(&self, id: &str, body: &str, at: DateTime<Utc>) -> Result<Value, CommandError> {
        self.s.run_at(self.s.owner(), "appointment.approve_and_tell", json!({"booking": id, "body": body}), at).await
    }
    async fn raw(&self, sql: &str, id: &str) -> String {
        match sqlx::query(sqlx::AssertSqlSafe(sql.to_owned())).bind(id).execute(self.s.pool()).await {
            Ok(r) => format!("{} rows", r.rows_affected()),
            Err(e) => format!("refused {e}"),
        }
    }
    /// Links sent so far, oldest first.
    async fn links(&self) -> Vec<String> {
        let all = self.s.outbox().await;
        all.iter().filter_map(|m| Some(m.2.split("/b/cancel/").nth(1)?.trim().chars().take(64).collect())).collect()
    }
    async fn state(&self, l: &mut Log) {
        for (n, q) in [
            ("booking", "SELECT id || ' v' || version || ' ' || data FROM appointments_booking ORDER BY rowid"),
            ("cells", "SELECT calendar_id || ' ' || cell_start || ' ' || booking_id || ' ' || kind || ' ' || coalesce(expires_at,'-') FROM appointments_occupancy ORDER BY cell_start, calendar_id"),
            ("code", "SELECT booking_id || ' ' || attempts FROM appointments_hold_code ORDER BY rowid"),
            ("event", "SELECT json_object('c',command,'v',event,'e',entity_id,'b',before,'a',after) FROM event_log ORDER BY rowid"),
        ] {
            match sqlx::query_scalar::<_, String>(q).fetch_all(self.s.pool()).await {
                Ok(rows) => rows.iter().for_each(|r| l.say(format!("  {n} {r}"))),
                Err(e) => l.say(format!("  {n} {e}")),
            }
        }
        for m in self.s.outbox().await {
            l.say(format!("  out {m:?}"));
        }
    }
}
const M: [&str; 6] = ["09121234567", "09351234567", "09191234567", "+989121234567", "۰۹۳۵۱۲۳۴۵۶۷", "09011234567"];

/// Every case the request names, one after the other.
#[tokio::test]
async fn named() {
    let mut l = Log::new("named");
    let w = world(json!({})).await;
    let min = Duration::minutes(1);
    macro_rules! t { ($n:expr, $e:expr) => {{ let r = $e; l.say(format!("{}: {}", $n, show(&r))); r }}; }
    let a = t!("first", w.hold(Some(0), 0, M[0], Some("k1"), now()).await).unwrap();
    t!("same key", w.hold(Some(0), 0, M[0], Some("k1"), now() + min).await).unwrap();
    t!("same key, blanks", w.hold(Some(0), 0, M[0], Some("  k1 "), now() + min).await).unwrap();
    t!("same key, other form of the mobile", w.hold(Some(0), 0, M[3], Some("k1"), now() + min).await).unwrap();
    let _ = t!("same key, other slot", w.hold(Some(1), 60, M[0], Some("k1"), now() + min).await);
    let _ = t!("same key, other mobile", w.hold(Some(0), 0, M[1], Some("k1"), now() + min).await);
    for k in ["K1", "k", "k11", "k1%", "", "کلید", "1"] {
        let _ = t!(format!("key {k:?}, taken slot"), w.hold(Some(0), 0, M[5], Some(k), now() + min).await);
    }
    let _ = t!("second hold of the mobile", w.hold(Some(1), 30, M[0], Some("k2"), now() + min).await);
    let _ = t!("first key after it was replaced", w.hold(Some(0), 0, M[0], Some("k1"), now() + min).await);
    let _ = t!("the freed slot, another", w.hold(Some(0), 0, M[1], None, now() + min).await);
    let b = t!("a hold", w.hold(Some(1), 90, M[2], Some("k3"), now()).await).unwrap();
    let at = now() + Duration::minutes(10);
    let _ = t!("its key at the last moment", w.hold(Some(1), 90, M[2], Some("k3"), at - Duration::milliseconds(1)).await);
    let _ = t!("its key when it lapses", w.hold(Some(1), 90, M[2], Some("k3"), at).await);
    let _ = t!("the lapsed slot, another mobile", w.hold(Some(1), 90, M[5], Some("k4"), at + min).await);
    let _ = t!("the lapsed mobile, new slot", w.hold(Some(1), 120, M[2], Some("k5"), at + min).await);
    let c = t!("for a code", w.hold(Some(0), 150, M[1], Some("k6"), now()).await).unwrap();
    let conf = json!({"booking": c["booking"], "code": c["code"], "cancel_base": "https://clinic.example"});
    let _ = t!("confirm", w.s.run_at(&visitor(), "appointment.confirm", conf, now() + min).await);
    let _ = t!("key of a confirmed one", w.hold(Some(0), 150, M[1], Some("k6"), now() + min).await);
    let link = w.links().await.pop().unwrap();
    for (n, go, at) in [("look", false, now()), ("look late", false, wed(149)), ("cancel late", true, wed(149)), ("cancel", true, now()), ("again", true, now()), ("look after", false, now())] {
        let _ = t!(format!("link, {n}"), w.cancel(&link, go, at).await);
    }
    for bad in ["", "x", &"a".repeat(64), &link.to_uppercase()] {
        let _ = t!("bad link", w.cancel(bad, false, now()).await);
    }
    let _ = t!("key of a cancelled one", w.hold(Some(0), 150, M[1], Some("k6"), now() + min).await);
    w.state(&mut l).await;
    let _ = (a, b);
}

/// Each field taken away, made null and made a wrong kind, then every read used.
#[tokio::test]
async fn damaged() {
    let mut l = Log::new("damaged");
    for f in ["mobile", "status", "hold_expires_at", "idempotency_key", "tracking_code", "location", "service", "provider", "start_at", "end_at", "switches", "cancel_token_hash", "name", "unit_ids", "answers", "local_date"] {
        for how in ["json_remove(data,'$.F')", "json_set(data,'$.F',null)", "json_set(data,'$.F',7)"] {
            for direct in [false, true] {
                let w = world(json!({"sms_code": !direct, "confirmation": if direct { "staff_approval" } else { "auto" }})).await;
                let a = w.hold(Some(0), 0, M[0], Some("k1"), now()).await.unwrap();
                let id = a["booking"].as_str().unwrap().to_owned();
                let body = w.text(&id).await;
                let link = w.links().await.pop();
                let sql = format!("UPDATE appointments_booking SET data = {} WHERE id = ?", how.replace('F', f));
                l.say(format!("== {f} {how} direct {direct}: {}", w.raw(&sql, &id).await));
                l.say(format!("key {}", show(&w.hold(Some(0), 0, M[0], Some("k1"), now()).await)));
                if let Some(k) = &link {
                    l.say(format!("look {}", show(&w.cancel(k, false, now()).await)));
                }
                l.say(format!("approve {}", show(&w.approve(&id, &body, now()).await)));
                if let Some(k) = &link {
                    l.say(format!("cancel {}", show(&w.cancel(k, true, now()).await)));
                }
                l.say(format!("next {}", show(&w.hold(Some(1), 60, M[0], Some("k2"), now()).await)));
                w.state(&mut l).await;
            }
        }
    }
    // A row that is not JSON at all, and what the clinic's row lacks.
    for (table, sql) in [
        ("booking", "UPDATE appointments_booking SET data = '{broken' WHERE id = ?"),
        ("location", "UPDATE appointments_location SET data = '{broken' WHERE id = ?"),
        ("location", "UPDATE appointments_location SET data = json_remove(data,'$.phone') WHERE id = ?"),
        ("location", "UPDATE appointments_location SET data = json_set(data,'$.phone',' ') WHERE id = ?"),
        ("location", "UPDATE appointments_location SET data = json_set(data,'$.phone',712345) WHERE id = ?"),
        ("location", "UPDATE appointments_location SET data = json_remove(data,'$.timezone') WHERE id = ?"),
        ("location", "DELETE FROM appointments_location WHERE id = ?"),
        ("service", "UPDATE appointments_service SET data = '{broken' WHERE id = ?"),
        ("service", "DELETE FROM appointments_service WHERE id = ?"),
    ] {
        let w = world(json!({"sms_code": false})).await;
        let a = w.hold(Some(0), 0, M[0], Some("k1"), now()).await.unwrap();
        let link = w.links().await.pop().unwrap();
        let id = match table { "booking" => a["booking"].as_str().unwrap(), "location" => &w.loc, _ => &w.svc };
        l.say(format!("== {sql}: {}", w.raw(sql, id).await));
        l.say(format!("key {}", show(&w.hold(Some(0), 0, M[0], Some("k1"), now()).await)));
        l.say(format!("look {}", show(&w.cancel(&link, false, now()).await)));
        l.say(format!("look late {}", show(&w.cancel(&link, false, wed(-5)).await)));
        l.say(format!("cancel {}", show(&w.cancel(&link, true, now()).await)));
        l.say(format!("next {}", show(&w.hold(Some(1), 60, M[0], Some("k2"), now()).await)));
        w.state(&mut l).await;
    }
}

/// Many random steps: few mobiles, keys and slots, so that they meet; the clock goes on.
async fn walk(name: &str, set: Value, seed: u64) {
    let mut l = Log::new(name);
    let w = world(set).await;
    let mut r = Rng(seed);
    let mut at = now();
    let mut held: Vec<Value> = vec![];
    for step in 0..700 {
        at += Duration::seconds([0, 1, 20, 90, 400][r.n(5)]);
        let what = r.n(10);
        let out = if what < 6 {
            let k = format!("k{}", r.n(60));
            let o = w.hold([None, Some(0), Some(1)][r.n(3)], 30 * r.n(6) as i64 + 1440 * [0, 1, 3, 4][r.n(4)], M[r.n(6)], (r.n(4) > 0).then_some(k.as_str()), at).await;
            if let Ok(v) = &o { held.push(v.clone()) }
            o
        } else if what < 8 && !held.is_empty() {
            let h = &held[held.len() - 1 - r.n(held.len().min(4))];
            let code = if r.n(4) == 0 { json!("000000") } else { h["code"].clone() };
            w.s.run_at(&visitor(), "appointment.confirm", json!({"booking": h["booking"], "code": code.as_str().unwrap_or("111111"), "cancel_base": "https://clinic.example"}), at).await
        } else if what == 8 && !held.is_empty() {
            let id = held[r.n(held.len())]["booking"].as_str().unwrap().to_owned();
            let body = w.text(&id).await;
            w.approve(&id, &body, at).await
        } else {
            let links = w.links().await;
            if links.is_empty() { continue }
            w.cancel(&links[r.n(links.len())], r.n(2) == 0, at).await
        };
        l.say(format!("{step} {what} {at}: {}", show(&out)));
    }
    w.state(&mut l).await;
}
#[tokio::test]
async fn walk_codes() { walk("walk_codes", json!({}), 11).await }
#[tokio::test]
async fn walk_direct() { walk("walk_direct", json!({"sms_code": false, "max_future_without_code": 4}), 12).await }
#[tokio::test]
async fn walk_approval() { walk("walk_approval", json!({"sms_code": false, "confirmation": "staff_approval", "max_future_without_code": 9, "assignment": "least_booked_today"}), 13).await }

/// Requests at once: only what must always be true is written.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn at_once() {
    let mut l = Log::new("at_once");
    for round in 0..40 {
        let direct = round % 2 == 1;
        let w = Arc::new(world(json!({"sms_code": !direct})).await);
        // Eight people for one slot; then one person eight times with one key; then one mobile for eight slots.
        for kind in 0..3usize {
            let mut all = vec![];
            for i in 0..8usize {
                let w = w.clone();
                all.push(tokio::spawn(async move {
                    match kind {
                        0 => w.hold(Some(0), 0, &format!("0912000000{i}"), None, now()).await,
                        1 => w.hold(Some(0), 30, "09130000000", Some("one"), now()).await,
                        _ => w.hold(Some(i % 2), 60 + 30 * (i / 2) as i64, "09140000000", None, now()).await,
                    }
                }));
            }
            let (mut said, mut ids) = (vec![], std::collections::BTreeSet::new());
            for h in all {
                match h.await.unwrap() {
                    Ok(v) => { ids.insert(v["booking"].to_string()); said.push(format!("{} code {}", v["status"], v["code"].is_string())) }
                    Err(CommandError::Invalid(f)) => said.push(format!("{:?}", f.codes)),
                    Err(e) => said.push(format!("{e:?}")),
                }
            }
            said.sort();
            let live: Vec<(String, i64)> = sqlx::query_as("SELECT json_extract(data,'$.status'), COUNT(*) FROM appointments_booking GROUP BY 1 ORDER BY 1").fetch_all(w.s.pool()).await.unwrap();
            let codes: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM appointments_hold_code").fetch_one(w.s.pool()).await.unwrap();
            l.say(format!("{round} kind {kind}: {said:?} | {} bookings answered | {live:?} | codes {codes}", ids.len()));
        }
    }
}

/// A yes from staff: too early, twice, with other words, on the eve, late, two at once, a row that lacks a field.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn approve() {
    let mut l = Log::new("approve");
    let set = || json!({"sms_code": false, "confirmation": "staff_approval"});
    let ready = async || {
        let w = world(set()).await;
        w.s.run("crm.outreach.settings_set", json!({"optout_line": "لغو ۱۱", "quiet_from_hour": 23, "quiet_to_hour": 7})).await.unwrap();
        w
    };
    for (n, at) in [("days before", now()), ("on the eve", wed(-900)), ("last minute", wed(-1)), ("as it starts", wed(0)), ("in the night", wed(-600))] {
        let w = ready().await;
        let id = w.hold(Some(0), 0, M[0], Some("k1"), now()).await.unwrap()["booking"].as_str().unwrap().to_owned();
        let body = w.text(&id).await;
        l.say(format!("== {n}"));
        l.say(format!("other words {}", show(&w.approve(&id, "نه", at).await)));
        l.say(format!("no such {}", show(&w.approve("none", &body, at).await)));
        l.say(format!("yes {}", show(&w.approve(&id, &body, at).await)));
        l.say(format!("twice {}", show(&w.approve(&id, &body, at).await)));
        l.say(format!("key {}", show(&w.hold(Some(0), 0, M[0], Some("k1"), now()).await)));
        w.state(&mut l).await;
    }
    for f in ["mobile", "status", "start_at", "location", "service", "provider", "switches", "name", "local_date"] {
        for how in ["json_remove(data,'$.F')", "json_set(data,'$.F',null)", "json_set(data,'$.F',7)"] {
            let w = ready().await;
            let id = w.hold(Some(0), 0, M[0], None, now()).await.unwrap()["booking"].as_str().unwrap().to_owned();
            let sql = format!("UPDATE appointments_booking SET data = {} WHERE id = ?", how.replace('F', f));
            l.say(format!("== {f} {how}: {}", w.raw(&sql, &id).await));
            let body = w.text(&id).await;
            l.say(format!("yes {}", show(&w.approve(&id, &body, now()).await)));
            w.state(&mut l).await;
        }
    }
    for round in 0..15 {
        let w = Arc::new(ready().await);
        let id = w.hold(Some(0), 0, M[0], None, now()).await.unwrap()["booking"].as_str().unwrap().to_owned();
        let body = w.text(&id).await;
        let all: Vec<_> = (0..6).map(|_| { let (w, id, body) = (w.clone(), id.clone(), body.clone()); tokio::spawn(async move { show(&w.approve(&id, &body, now()).await) }) }).collect();
        let mut said = vec![];
        for h in all { said.push(h.await.unwrap()); }
        said.sort();
        l.say(format!("{round} at once: {said:?} | {} sent", w.s.outbox().await.len()));
    }
}
