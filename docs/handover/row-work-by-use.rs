//! The scenarios of `row-work-by-use.md`: the task rules run by use, made-up
//! data only, nothing is sent. Not part of the build: it stands in `docs/`.
//!
//! To compare two versions, give each its own folder and its own target folder.
//! In each: copy this file to `crates/server/tests/by_use_tmp.rs`, then
//!
//! ```text
//! CARGO_TARGET_DIR=<its own> cargo test --locked -p karb-server --test by_use_tmp \
//!     -- --test-threads=1 --nocapture | grep '^CMP' > <version>.txt
//! ```
//!
//! and `diff` the two files. Ids and times now are replaced, so equal answers
//! are equal lines. Run both right after each other: `GET /v1/brief` tells by the
//! real clock how long a request has waited. `p_speed` prints `SPEED` lines instead.
//!
//! A site carried over: run `n_upgrade` with `BYUSE_DIR=<empty folder>` and
//! `BYUSE_STAGE=make` in one version, then `BYUSE_STAGE=open` in the other on
//! a copy of that folder. Without these two it does nothing.
//! Remove the copied test file afterwards.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use chrono::{DateTime, Duration, Utc};
use http_body_util::BodyExt;
use karb_core::auth::{Actor, ActorKind, create_user};
use karb_core::capability::{Capabilities, FakeMessenger};
use karb_core::clock::{FixedClock, to_db};
use karb_core::config::Config;
use karb_core::ctx::Ctx;
use karb_core::module::Module;
use karb_core::site::SiteModule;
use karb_server::app::{AppState, build_app_with};
use karb_server::status;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};
use tower::ServiceExt;

/// Made up, and the same in both versions: one opens the other's site.
fn password() -> String {
    "made-up ".repeat(3)
}

const EIGHT: &str = "2026-12-23T04:30:00Z";
struct T {
    app: Router,
    state: AppState,
    admin: String,
    name: &'static str,
    seen: Mutex<HashMap<String, usize>>,
    _dir: Option<tempfile::TempDir>,
}
fn uid(i: u64) -> String {
    format!("01900000-0000-7000-8000-{i:012}")
}
impl T {
    async fn open(name: &'static str, dir: &Path, first: bool) -> T {
        let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
        modules.extend(karb_modules::all());
        let caps = Capabilities::default().with_messenger(Arc::new(FakeMessenger::default()));
        let (app, state) = build_app_with(Config::minimal(dir), modules, caps)
            .await
            .unwrap();
        if first {
            create_user(&state.pool, "admin", &password(), "admin")
                .await
                .unwrap();
        }
        let req = Request::post("/v1/auth/login")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({"username": "admin", "password": password()}).to_string(),
            ))
            .unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        let admin = res.headers()[header::SET_COOKIE]
            .to_str()
            .unwrap()
            .split(';')
            .next()
            .unwrap()
            .to_owned();
        T {
            app,
            state,
            admin,
            name,
            seen: Mutex::default(),
            _dir: None,
        }
    }
    async fn new(name: &'static str) -> T {
        let d = tempfile::tempdir().unwrap();
        let mut t = T::open(name, d.path(), true).await;
        t._dir = Some(d);
        t
    }
    fn say(&self, what: &str, v: impl std::fmt::Display) {
        let mut line = String::new();
        let mut word = String::new();
        let mut seen = self.seen.lock().unwrap();
        for c in v.to_string().chars().chain([' ']) {
            if c.is_ascii_alphanumeric() || "-_:.".contains(c) {
                word.push(c);
                continue;
            }
            let id = word.len() == 36
                && word.matches('-').count() == 4
                && !word.starts_with("01900000-0000-7000-8000-");
            let now = word.starts_with("202")
                && word.contains('T')
                && !word.starts_with("2026-12-1")
                && !word.starts_with("2026-12-2")
                && !word.starts_with("2027-0");
            if (id || word.len() >= 40) && !word.starts_with("request:") {
                let n = seen.len();
                let n = *seen.entry(word.clone()).or_insert(n);
                line += &format!("#{n}");
            } else if now {
                line += "<now>";
            } else {
                line += &word;
            }
            word.clear();
            line.push(c);
        }
        println!("CMP {} | {what}: {}", self.name, line.trim_end());
    }
    async fn api(&self, method: &str, uri: &str, body: Value) -> (StatusCode, Value) {
        let req = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::COOKIE, &self.admin)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        let res = self.app.clone().oneshot(req).await.unwrap();
        let st = res.status();
        let b = res.into_body().collect().await.unwrap().to_bytes();
        (st, serde_json::from_slice(&b).unwrap_or(Value::Null))
    }
    async fn say_api(&self, method: &str, uri: &str, body: Value) {
        let (s, v) = self.api(method, uri, body).await;
        self.say(&format!("{method} {uri}"), format!("{} {v}", s.as_u16()));
    }
    async fn schema(&self, what: &str) {
        let (_, v) = self.api("GET", "/v1/schema", Value::Null).await;
        let g = v["groups"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .find(|g| g["group"] == "task_rules");
        self.say(
            &format!("schema task_rules {what}"),
            g.unwrap_or(json!("not listed")),
        );
    }
    async fn cmd(
        &self,
        at: &str,
        who: ActorKind,
        command: &str,
        input: Value,
    ) -> Result<Value, String> {
        let ctx = Ctx {
            lang: None,
            actor: Actor {
                sub: "owner-1".into(),
                username: "owner".into(),
                perms: vec!["*:*".into()],
                kind: who,
            },
            clock: Arc::new(FixedClock(at.parse::<DateTime<Utc>>().unwrap())),
            ids: Arc::new(karb_core::ids::UuidV7),
            cause: None,
        };
        self.state
            .commands
            .run(&ctx, command, input)
            .await
            .map_err(|e| format!("{} {e:?}", e.code()))
    }
    async fn ok(&self, command: &str, input: Value) -> Value {
        self.cmd(EIGHT, ActorKind::Human, command, input)
            .await
            .unwrap()
    }
    async fn rules(&self, at: &str) {
        let r = self
            .cmd(at, ActorKind::System, "work.rules", json!({}))
            .await;
        self.say("work.rules", format!("{r:?}"));
    }
    async fn tasks(&self) {
        let rows: Vec<String> = sqlx::query_scalar("SELECT data || ' v' || version FROM work_work_task ORDER BY json_extract(data, '$.key'), rowid").fetch_all(&self.state.pool).await.unwrap_or_else(|e| vec![e.to_string()]);
        self.say("tasks", rows.len());
        for r in rows {
            self.say("  task", r);
        }
    }
    async fn order(&self) {
        let rows: Vec<String> = sqlx::query_scalar(
            "SELECT json_extract(data, '$.key') FROM work_work_task ORDER BY rowid",
        )
        .fetch_all(&self.state.pool)
        .await
        .unwrap();
        self.say("order made", rows.join(" "));
    }
    async fn log(&self) {
        let rows: Vec<String> = sqlx::query_scalar("SELECT json_array(at, actor, actor_kind, command, entity_type, event, before, after, changed, cause) || ' ' || entity_id FROM event_log WHERE entity_type IN ('work_task','settings','module') ORDER BY seq").fetch_all(&self.state.pool).await.unwrap();
        let mut n = 0;
        for r in rows {
            n += 1;
            self.say("  event", r);
        }
        self.say("events", n);
    }
    async fn row(&self, table: &str, id: &str, at: &str, data: Value) {
        self.raw(table, id, at, &data.to_string()).await
    }
    async fn raw(&self, table: &str, id: &str, at: &str, data: &str) {
        let at = to_db(at.parse::<DateTime<Utc>>().unwrap());
        sqlx::query(sqlx::AssertSqlSafe(format!("INSERT INTO {table} (id, data, version, search_key, created_at, updated_at) VALUES (?1, ?2, 1, '', ?3, ?3) ON CONFLICT (id) DO UPDATE SET data = excluded.data"))).bind(id).bind(data).bind(&at).execute(&self.state.pool).await.unwrap();
    }
    async fn lead(&self, id: &str, at: &str, status: &str) {
        let mut d = json!({"name": "مریم آزمایشی", "phone": "09120000000"});
        if !status.is_empty() {
            d["status"] = json!(status);
        }
        self.row("leads_lead", id, at, d).await;
    }
    async fn booking(&self, id: &str, day: &str, status: &str) {
        self.row(
            "appointments_booking",
            id,
            "2026-12-22T04:00:00Z",
            json!({"provider": "p1", "local_date": day, "status": status}),
        )
        .await;
    }
    async fn provider(&self) {
        self.row(
            "appointments_provider",
            "p1",
            "2026-12-20T04:00:00Z",
            json!({"name": "دکتر"}),
        )
        .await;
    }
    async fn on(&self, a: bool, b: bool) {
        let (_, v) = self
            .api("GET", "/v1/settings/task_rules", Value::Null)
            .await;
        self.say_api(
            "PUT",
            "/v1/settings/task_rules",
            json!({"version": v["version"], "value": {"new_request": a, "confirm_bookings": b}}),
        )
        .await;
    }
    async fn module(&self, m: &str, on: bool) {
        let r = self
            .cmd(
                EIGHT,
                ActorKind::Human,
                "modules.set_enabled",
                json!({"module": m, "enabled": on}),
            )
            .await;
        self.say(&format!("switch {m} {on}"), format!("{r:?}"));
    }
    async fn proposal(&self, id: &str, input: Value, expires: &str) {
        sqlx::query("INSERT INTO proposal (id, origin, key, command, input, content_hash, provenance, effect_key, proposed_by, created_at, expires_at) VALUES (?1, 'test', ?1, 'lead.followup.send', ?2, ?1, 'internal', ?1, 'test', '2026-12-22T00:00:00.000Z', ?3)").bind(id).bind(input.to_string()).bind(expires).execute(&self.state.pool).await.unwrap();
    }
    async fn job(&self) {
        self.state.jobs.sync().await.unwrap();
        sqlx::query("UPDATE job_state SET next_due_at = '2099-01-01T00:00:00.000Z' WHERE name != 'work.rules'").execute(&self.state.pool).await.unwrap();
        sqlx::query("UPDATE job_state SET next_due_at = '2020-01-01T00:00:00.000Z' WHERE name = 'work.rules'").execute(&self.state.pool).await.unwrap();
        let ran = self.state.jobs.run_due().await.map_err(|e| e.to_string());
        self.say("job ran", format!("{ran:?}"));
        for s in self.state.jobs.states().await.unwrap() {
            if s.name == "work.rules" {
                self.say(
                    "job state",
                    format!(
                        "module={} command={} every={} outcome={:?} failures={} paused={} lane={}",
                        s.module,
                        s.command,
                        s.every_secs,
                        s.last_outcome,
                        s.failures,
                        s.paused,
                        s.lane
                    ),
                );
            }
        }
        let report = status::collect(&self.state.pool, &self.state.config, None, Utc::now()).await;
        for i in report.items.iter().filter(|i| i.name == "jobs") {
            self.say("status jobs", format!("{:?} {}", i.level, i.detail));
        }
    }
    async fn drop_indexes(&self, table: &str) {
        let ix: Vec<String> = sqlx::query_scalar("SELECT name FROM sqlite_master WHERE type='index' AND tbl_name=? AND sql LIKE '%json_extract%'").bind(table).fetch_all(&self.state.pool).await.unwrap();
        for n in ix {
            sqlx::query(sqlx::AssertSqlSafe(format!("DROP INDEX {n}")))
                .execute(&self.state.pool)
                .await
                .unwrap();
        }
    }
}

#[tokio::test]
async fn a_lead_waiting() {
    let t = T::new("lead").await;
    let day = "2026-12-22T04:00:00Z";
    t.lead(&uid(1), day, "new").await;
    t.rules(EIGHT).await;
    t.tasks().await;
    t.on(true, false).await;
    for (i, at) in [
        (2, "2026-12-16T04:30:00Z"),
        (3, "2026-12-16T04:29:59Z"),
        (4, "2026-12-01T00:00:00Z"),
        (5, "2026-12-23T04:29:00Z"),
        (6, "2026-12-25T00:00:00Z"),
    ] {
        t.lead(&uid(i), at, "new").await;
    }
    t.lead(&uid(7), day, "").await;
    for (i, s) in [(8, "contacted"), (9, "won"), (10, "lost"), (11, "spam")] {
        t.lead(&uid(i), day, s).await;
    }
    t.rules(EIGHT).await;
    t.tasks().await;
    t.order().await;
    t.rules(EIGHT).await;
    // Near midnight in Tehran the day turns.
    t.lead(&uid(12), day, "new").await;
    t.rules("2026-12-23T20:29:59Z").await;
    t.lead(&uid(13), day, "new").await;
    t.rules("2026-12-23T20:30:00Z").await;
    t.tasks().await;
    // Answered, gone, answered and back, older than a week by now.
    t.lead(&uid(1), day, "contacted").await;
    t.rules(EIGHT).await;
    t.lead(&uid(1), day, "new").await;
    t.rules(EIGHT).await;
    t.tasks().await;
    sqlx::query("DELETE FROM leads_lead WHERE id = ?")
        .bind(uid(5))
        .execute(&t.state.pool)
        .await
        .unwrap();
    t.rules(EIGHT).await;
    t.rules("2027-01-10T04:30:00Z").await;
    t.tasks().await;
    t.lead(&uid(7), day, "contacted").await;
    t.rules("2027-01-10T04:30:00Z").await;
    t.tasks().await;
    t.log().await;
}
#[tokio::test]
async fn b_bookings() {
    let t = T::new("booking").await;
    t.on(false, true).await;
    t.provider().await;
    for (i, s) in [
        "booked",
        "confirmed",
        "pending_approval",
        "pending_payment",
        "held",
        "cancelled",
        "attended",
        "no_show",
        "expired",
    ]
    .iter()
    .enumerate()
    {
        t.booking(&format!("b{i}"), "2026-12-24", s).await;
    }
    t.booking("today", "2026-12-23", "booked").await;
    t.booking("later", "2026-12-25", "booked").await;
    t.row(
        "appointments_booking",
        "noprov",
        "2026-12-22T04:00:00Z",
        json!({"provider": "gone", "local_date": "2026-12-24", "status": "booked"}),
    )
    .await;
    t.row(
        "appointments_booking",
        "nostatus",
        "2026-12-22T04:00:00Z",
        json!({"provider": "p1", "local_date": "2026-12-24"}),
    )
    .await;
    t.rules(EIGHT).await;
    t.tasks().await;
    t.rules(EIGHT).await;
    for i in 0..13 {
        t.booking(&format!("m{i}"), "2026-12-24", "booked").await;
    }
    t.rules(EIGHT).await;
    t.tasks().await;
    // The day turns, then a day passes unnoticed.
    t.rules("2026-12-23T20:30:00Z").await;
    t.tasks().await;
    t.rules("2026-12-26T04:30:00Z").await;
    t.tasks().await;
    // All confirmed: done. One more: a finished day isn't opened again.
    t.booking("n1", "2026-12-28", "booked").await;
    t.rules("2026-12-27T04:30:00Z").await;
    t.booking("n1", "2026-12-28", "confirmed").await;
    t.rules("2026-12-27T04:30:00Z").await;
    t.booking("n2", "2026-12-28", "booked").await;
    t.rules("2026-12-27T04:30:00Z").await;
    t.tasks().await;
    t.log().await;
}
#[tokio::test]
async fn c_drafts() {
    let t = T::new("draft").await;
    t.on(true, false).await;
    let day = "2026-12-22T04:00:00Z";
    let far = "2099-01-01T00:00:00.000Z";
    for i in 1..7 {
        t.lead(&uid(i), day, "new").await;
    }
    t.proposal("p1", json!({"id": uid(1)}), far).await;
    t.proposal("p1b", json!({"id": uid(1), "body": "x"}), far)
        .await;
    t.proposal("p2", json!({"id": 2}), far).await;
    t.proposal("p3", json!({}), far).await;
    t.proposal("p4", json!({"id": uid(4).to_uppercase()}), far)
        .await;
    sqlx::query("UPDATE proposal SET command = 'other.send' WHERE id = 'p3'")
        .execute(&t.state.pool)
        .await
        .unwrap();
    t.rules(EIGHT).await;
    t.tasks().await;
    t.proposal("p5", json!({"id": uid(5)}), far).await;
    t.rules(EIGHT).await;
    t.tasks().await;
    for s in ["approved", "rejected", "expired"] {
        sqlx::query("UPDATE proposal SET status = ? WHERE id IN ('p1','p1b','p5')")
            .bind(s)
            .execute(&t.state.pool)
            .await
            .unwrap();
        t.rules(EIGHT).await;
        t.tasks().await;
        sqlx::query("UPDATE proposal SET status = 'pending' WHERE id = 'p5'")
            .execute(&t.state.pool)
            .await
            .unwrap();
        t.rules(EIGHT).await;
    }
    sqlx::query("UPDATE proposal SET input = NULL WHERE id = 'p5'")
        .execute(&t.state.pool)
        .await
        .unwrap();
    t.rules(EIGHT).await;
    t.tasks().await;
    sqlx::query("UPDATE proposal SET input = 'not json' WHERE id = 'p2'")
        .execute(&t.state.pool)
        .await
        .unwrap();
    t.rules(EIGHT).await;
    t.tasks().await;
    t.log().await;
}
#[tokio::test]
async fn d_expired_draft_known() {
    let t = T::new("expired-draft(known)").await;
    t.on(true, false).await;
    t.lead(&uid(1), "2026-12-22T04:00:00Z", "new").await;
    t.proposal("p1", json!({"id": uid(1)}), "2000-01-01T00:00:00.000Z")
        .await;
    t.rules(EIGHT).await;
    t.tasks().await;
}
#[tokio::test]
async fn e_task_by_hand() {
    let t = T::new("by-hand").await;
    t.on(true, true).await;
    t.provider().await;
    let day = "2026-12-22T04:00:00Z";
    for i in 1..6 {
        t.lead(&uid(i), day, "new").await;
    }
    t.booking("b1", "2026-12-24", "booked").await;
    t.rules(EIGHT).await;
    let of = async |n: u64| -> (String, Value, i64) {
        let (id, d, v): (String, String, i64) = sqlx::query_as(
            "SELECT id, data, version FROM work_work_task WHERE json_extract(data, '$.key') = ?",
        )
        .bind(format!("request:{}", uid(n)))
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
        (id, serde_json::from_str(&d).unwrap(), v)
    };
    for (n, f, v) in [
        (1, "title", json!("عنوان من")),
        (2, "state", json!("done")),
        (3, "due", json!("2027-01-01")),
        (4, "assignee", json!("someone")),
        (5, "rule", json!("")),
    ] {
        let (id, mut d, ver) = of(n).await;
        d[f] = v;
        let r = t
            .cmd(
                EIGHT,
                ActorKind::Human,
                "work_task.update",
                json!({"id": id, "data": d, "version": ver}),
            )
            .await;
        t.say("edit", format!("{n} {f} {r:?}"));
    }
    t.rules(EIGHT).await;
    t.tasks().await;
    let (id, _, ver) = of(3).await;
    let r = t
        .cmd(
            EIGHT,
            ActorKind::Human,
            "work_task.delete",
            json!({"id": id, "version": ver}),
        )
        .await;
    t.say("delete", format!("{r:?}"));
    t.rules(EIGHT).await;
    t.tasks().await;
    for i in 1..6 {
        t.lead(&uid(i), day, "contacted").await;
    }
    t.rules(EIGHT).await;
    t.tasks().await;
    // Odd tasks: no subject, a subject that never was, no key, no state, made long before its request.
    for (n, d) in [json!({"title": "x", "due": "2026-12-23", "state": "open", "rule": "new_request", "key": "request:none"}), json!({"title": "x", "due": "2026-12-23", "state": "open", "rule": "new_request", "key": "request:zz", "about_id": "zz"}), json!({"title": "x", "due": "2026-12-23", "state": "open", "rule": "new_request", "about_id": "yy"}), json!({"title": "x", "due": "2026-12-23", "rule": "new_request", "key": "request:q", "about_id": "q"}), json!({"title": "x", "due": "2026-12-23", "state": "open", "rule": "confirm_bookings", "key": "bookings:"}), json!({"title": "کهنه", "due": "2026-12-01", "state": "open", "kind": "call", "about": "request", "about_id": uid(20), "rule": "new_request", "key": format!("request:{}", uid(20))}), json!({"title": "کهنه", "due": "2026-12-01", "state": "done", "kind": "call", "about": "request", "about_id": uid(21), "rule": "new_request", "key": format!("request:{}", uid(21))})].iter().enumerate() { t.row("work_work_task", &format!("odd{n}"), "2026-11-01T00:00:00Z", d.clone()).await; }
    t.lead(&uid(20), day, "new").await;
    t.lead(&uid(21), day, "new").await;
    t.rules(EIGHT).await;
    t.tasks().await;
    t.rules(EIGHT).await;
    t.log().await;
}
#[tokio::test]
async fn f_settings_api() {
    let t = T::new("settings").await;
    t.schema("at first").await;
    t.say_api("GET", "/v1/settings/task_rules", Value::Null)
        .await;
    for body in [
        json!({"version": 0, "value": {"new_request": true}}),
        json!({"version": 0, "value": {"new_request": false}}),
        json!({"version": 1, "value": {"new_request": "yes"}}),
        json!({"version": 1, "value": {"new_request": true, "other": 1}}),
        json!({"version": 1, "value": {}}),
        json!({"version": 2, "value": null}),
        json!({"value": {"new_request": true}}),
        json!({"version": 2, "value": {"new_request": true, "confirm_bookings": true}}),
    ] {
        t.say_api("PUT", "/v1/settings/task_rules", body).await;
        t.say_api("GET", "/v1/settings/task_rules", Value::Null)
            .await;
    }
    t.provider().await;
    t.lead(&uid(1), "2026-12-22T04:00:00Z", "new").await;
    t.booking("b1", "2026-12-24", "booked").await;
    t.rules(EIGHT).await;
    t.tasks().await;
    // One rule off: its open task stays as it is.
    t.on(false, true).await;
    t.lead(&uid(1), "2026-12-22T04:00:00Z", "contacted").await;
    t.lead(&uid(2), "2026-12-22T04:00:00Z", "new").await;
    t.booking("b2", "2026-12-24", "booked").await;
    t.rules(EIGHT).await;
    t.tasks().await;
    t.on(true, false).await;
    t.booking("b1", "2026-12-24", "confirmed").await;
    t.booking("b2", "2026-12-24", "confirmed").await;
    t.rules(EIGHT).await;
    t.tasks().await;
    t.on(false, false).await;
    t.lead(&uid(3), "2026-12-22T04:00:00Z", "new").await;
    t.rules(EIGHT).await;
    t.tasks().await;
    t.log().await;
    for c in ["work.rules", "work.ensure", "work.close"] {
        t.say_api("POST", &format!("/v1/commands/{c}"), json!({}))
            .await;
    }
    let who = async |k: ActorKind| t.cmd(EIGHT, k, "work.rules", json!({})).await;
    t.say("by hand", format!("{:?}", who(ActorKind::Human).await));
    t.say("by the agent", format!("{:?}", who(ActorKind::Agent).await));
    t.say(
        "by a visitor",
        format!("{:?}", who(ActorKind::Visitor).await),
    );
    t.say(
        "odd input",
        format!(
            "{:?}",
            t.cmd(EIGHT, ActorKind::System, "work.rules", json!({"x": 1}))
                .await
        ),
    );
    t.job().await;
    let (_, m) = t.api("GET", "/v1/modules", Value::Null).await;
    t.say(
        "module work",
        m["modules"]
            .as_array()
            .or(m["items"].as_array())
            .or(m.as_array())
            .into_iter()
            .flatten()
            .find(|m| m["id"] == "work")
            .unwrap_or(&m),
    );
}
#[tokio::test]
async fn g_work_off() {
    let t = T::new("work-off").await;
    t.on(true, true).await;
    t.provider().await;
    t.lead(&uid(1), "2026-12-22T04:00:00Z", "new").await;
    t.rules(EIGHT).await;
    t.module("work", false).await;
    t.lead(&uid(1), "2026-12-22T04:00:00Z", "contacted").await;
    t.lead(&uid(2), "2026-12-22T04:00:00Z", "new").await;
    t.rules(EIGHT).await;
    t.job().await;
    t.tasks().await;
    t.schema("while off").await;
    t.say_api("GET", "/v1/settings/task_rules", Value::Null)
        .await;
    t.say_api(
        "PUT",
        "/v1/settings/task_rules",
        json!({"version": 1, "value": {"new_request": true}}),
    )
    .await;
    t.say_api("GET", "/v1/settings/task_rules", Value::Null)
        .await;
    let row: Option<String> = sqlx::query_scalar(
        "SELECT value || ' v' || version FROM settings WHERE \"group\" = 'task_rules'",
    )
    .fetch_optional(&t.state.pool)
    .await
    .unwrap();
    t.say("stored row", row.unwrap_or_default());
    t.module("work", true).await;
    t.say_api("GET", "/v1/settings/task_rules", Value::Null)
        .await;
    t.schema("on again").await;
    t.rules(EIGHT).await;
    t.job().await;
    t.tasks().await;
    t.log().await;
}
#[tokio::test]
async fn h_others_off() {
    let t = T::new("others-off").await;
    t.on(true, true).await;
    t.provider().await;
    let d = "2026-12-22T04:00:00Z";
    t.lead(&uid(1), d, "new").await;
    t.booking("b1", "2026-12-24", "booked").await;
    t.rules(EIGHT).await;
    for m in ["leads", "appointments"] {
        t.module(m, false).await;
        t.lead(&uid(1), d, "contacted").await;
        t.lead(&uid(2), d, "new").await;
        t.booking("b1", "2026-12-24", "confirmed").await;
        t.booking("b2", "2026-12-24", "booked").await;
        t.booking("b3", "2026-12-24", "booked").await;
        t.rules(EIGHT).await;
        t.tasks().await;
        t.module(m, true).await;
        t.rules(EIGHT).await;
        t.tasks().await;
        t.lead(&uid(1), d, "new").await;
        t.lead(&uid(2), d, "contacted").await;
    }
    for m in ["leads", "appointments"] {
        t.module(m, false).await;
    }
    t.lead(&uid(3), d, "new").await;
    t.rules("2026-12-26T04:30:00Z").await;
    t.job().await;
    t.tasks().await;
}
#[tokio::test]
async fn i_broken_settings() {
    let t = T::new("broken-settings").await;
    t.on(true, true).await;
    t.lead(&uid(1), "2026-12-22T04:00:00Z", "new").await;
    for v in [
        "not json",
        "",
        "null",
        "[]",
        "{}",
        "3",
        r#"{"new_request":"yes"}"#,
        r#"{"new_request":null}"#,
        r#"{"new_request":true,"gone_field":1}"#,
        r#"{"new_request":true,"new_request":false}"#,
        r#"{"confirm_bookings":true}"#,
    ] {
        sqlx::query("UPDATE settings SET value = ? WHERE \"group\" = 'task_rules'")
            .bind(v)
            .execute(&t.state.pool)
            .await
            .unwrap();
        t.say("stored", v);
        t.rules(EIGHT).await;
        t.job().await;
        t.say_api("GET", "/v1/settings/task_rules", Value::Null)
            .await;
        sqlx::query("DELETE FROM work_work_task")
            .execute(&t.state.pool)
            .await
            .unwrap();
    }
    let v: i64 = sqlx::query_scalar("SELECT version FROM settings WHERE \"group\" = 'task_rules'")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    sqlx::query("UPDATE settings SET value = 'not json' WHERE \"group\" = 'task_rules'")
        .execute(&t.state.pool)
        .await
        .unwrap();
    t.say_api(
        "PUT",
        "/v1/settings/task_rules",
        json!({"version": v, "value": {"new_request": true}}),
    )
    .await;
    t.rules(EIGHT).await;
    t.job().await;
    t.tasks().await;
}
#[tokio::test]
async fn j_broken_facts() {
    let t = T::new("broken-facts").await;
    t.on(true, true).await;
    t.provider().await;
    t.lead(&uid(1), "2026-12-22T04:00:00Z", "new").await;
    t.booking("b1", "2026-12-24", "booked").await;
    for (g, v) in [
        ("timezone", r#"{"name":"Nowhere/X"}"#),
        ("timezone", "not json"),
        ("country", r#"{"code":"zz"}"#),
        ("country", "not json"),
        ("currency", "not json"),
        ("languages", "not json"),
    ] {
        let old: Option<String> =
            sqlx::query_scalar("SELECT value FROM settings WHERE \"group\" = ?")
                .bind(g)
                .fetch_optional(&t.state.pool)
                .await
                .unwrap();
        sqlx::query("INSERT INTO settings (\"group\", value, version) VALUES (?, ?, 1) ON CONFLICT (\"group\") DO UPDATE SET value = excluded.value").bind(g).bind(v).execute(&t.state.pool).await.unwrap();
        t.say("fact", format!("{g} = {v}"));
        t.rules(EIGHT).await;
        t.tasks().await;
        sqlx::query("DELETE FROM work_work_task")
            .execute(&t.state.pool)
            .await
            .unwrap();
        match old {
            Some(o) => sqlx::query("UPDATE settings SET value = ? WHERE \"group\" = ?")
                .bind(o)
                .bind(g)
                .execute(&t.state.pool)
                .await
                .unwrap(),
            None => sqlx::query("DELETE FROM settings WHERE \"group\" = ?")
                .bind(g)
                .execute(&t.state.pool)
                .await
                .unwrap(),
        };
    }
    for table in [
        "leads_lead",
        "appointments_booking",
        "work_work_task",
        "appointments_provider",
    ] {
        t.drop_indexes(table).await;
    }
    for (table, at) in [
        ("leads_lead", "2026-12-22T04:00:00Z"),
        ("leads_lead", "2026-11-01T04:00:00Z"),
        ("appointments_booking", "2026-12-22T04:00:00Z"),
        ("appointments_provider", "2026-12-22T04:00:00Z"),
        ("work_work_task", "2026-12-22T04:00:00Z"),
    ] {
        t.raw(table, "broken", at, "not json").await;
        t.say("broken row", format!("{table} {at}"));
        t.rules(EIGHT).await;
        t.job().await;
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "DELETE FROM {table} WHERE id = 'broken'"
        )))
        .execute(&t.state.pool)
        .await
        .unwrap();
        t.tasks().await;
        sqlx::query("DELETE FROM work_work_task")
            .execute(&t.state.pool)
            .await
            .unwrap();
    }
    t.rules(EIGHT).await;
    t.tasks().await;
}
#[tokio::test]
async fn k_languages() {
    for (lang, name) in [("fa", "lang-fa"), ("en", "lang-en"), ("pt", "lang-pt")] {
        let t = T::new(name).await;
        t.on(true, true).await;
        t.provider().await;
        let r = t
            .cmd(
                EIGHT,
                ActorKind::Human,
                "settings.update",
                json!({"group": "languages", "version": 0, "value": {"base": lang, "enabled": []}}),
            )
            .await;
        t.say("languages", format!("{r:?}"));
        for (g, v) in [
            ("notify", json!({"bale_chat_id": "777"})),
            (
                "brief",
                json!({"enabled": true, "hour": 8, "quiet_line": false}),
            ),
        ] {
            t.ok(
                "settings.update",
                json!({"group": g, "version": 0, "value": v}),
            )
            .await;
        }
        for i in 1..4 {
            t.lead(&uid(i), "2026-12-22T04:00:00Z", "new").await;
        }
        t.proposal("p1", json!({"id": uid(2)}), "2099-01-01T00:00:00.000Z")
            .await;
        t.booking("b1", "2026-12-24", "booked").await;
        t.rules(EIGHT).await;
        t.tasks().await;
        t.schema(lang).await;
        let r = t
            .cmd(EIGHT, ActorKind::System, "brief.send", json!({}))
            .await;
        t.say("brief", format!("{r:?}"));
        let b: Vec<String> = sqlx::query_scalar("SELECT body FROM outbox ORDER BY rowid")
            .fetch_all(&t.state.pool)
            .await
            .unwrap();
        for b in b {
            t.say("  sent", b.replace('\n', " / "));
        }
        t.say_api("GET", "/v1/entities/work_task", Value::Null)
            .await;
        t.say_api("GET", "/v1/brief", Value::Null).await;
    }
}
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn l_two_at_once() {
    let t = T::new("two-at-once").await;
    t.on(true, true).await;
    t.provider().await;
    for round in 0..12u64 {
        for i in 0..25 {
            t.lead(&uid(round * 100 + i), "2026-12-22T04:00:00Z", "new")
                .await;
        }
        if round > 0 {
            for i in 0..25 {
                t.lead(
                    &uid((round - 1) * 100 + i),
                    "2026-12-22T04:00:00Z",
                    if i % 2 == 0 { "contacted" } else { "new" },
                )
                .await;
            }
        }
        t.booking(&format!("b{round}"), "2026-12-24", "booked")
            .await;
        let go = || t.cmd(EIGHT, ActorKind::System, "work.rules", json!({}));
        let (a, b, c) = tokio::join!(go(), go(), go());
        let n = |r: &Result<Value, String>| {
            r.as_ref()
                .map(|v| v["changed"].as_u64().unwrap())
                .map_err(Clone::clone)
        };
        let all = [n(&a), n(&b), n(&c)];
        let sum: u64 = all.iter().filter_map(|r| r.as_ref().ok()).sum();
        let bad: Vec<_> = all.iter().filter(|r| r.is_err()).collect();
        t.say(
            "three passes at once",
            format!("changed together {sum}, failed {bad:?}"),
        );
        let dup: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) - COUNT(DISTINCT json_extract(data, '$.key')) FROM work_work_task",
        )
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
        t.say("made twice", dup);
    }
    t.tasks().await;
    let ev: Vec<String> = sqlx::query_scalar("SELECT command || ' ' || event || ' ' || COUNT(*) FROM event_log WHERE entity_type = 'work_task' GROUP BY 1, event ORDER BY 1").fetch_all(&t.state.pool).await.unwrap_or_else(|e| vec![e.to_string()]);
    t.say("events", ev.join("; "));
}
struct Rng(u64);
impl Rng {
    fn n(&mut self, m: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % m
    }
    fn pick<'a>(&mut self, v: &[&'a str]) -> &'a str {
        v[self.n(v.len() as u64) as usize]
    }
}
#[tokio::test]
async fn m_random_walk() {
    let t = T::new("walk").await;
    t.on(true, true).await;
    t.provider().await;
    let mut r = Rng(88172645463325252);
    let mut now: DateTime<Utc> = EIGHT.parse().unwrap();
    let mut p = 0;
    for step in 0..400u64 {
        for _ in 0..1 + r.n(4) {
            match r.n(9) {
                0 | 1 => {
                    let i = r.n(60);
                    let at = to_db(now - Duration::hours(r.n(24 * 10) as i64));
                    let s = r.pick(&["new", "new", "new", "contacted", "won", ""]);
                    t.lead(&uid(i), &at, s).await;
                }
                2 => {
                    sqlx::query("DELETE FROM leads_lead WHERE id = ?")
                        .bind(uid(r.n(60)))
                        .execute(&t.state.pool)
                        .await
                        .unwrap();
                }
                3 | 4 => {
                    let d = (now + Duration::days(r.n(4) as i64))
                        .date_naive()
                        .to_string();
                    let b = format!("b{}", r.n(40));
                    let s = r.pick(&[
                        "booked",
                        "booked",
                        "confirmed",
                        "pending_approval",
                        "cancelled",
                        "held",
                    ]);
                    t.booking(&b, &d, s).await;
                }
                5 => {
                    p += 1;
                    t.proposal(
                        &format!("p{p}"),
                        json!({"id": uid(r.n(60))}),
                        "2099-01-01T00:00:00.000Z",
                    )
                    .await;
                }
                6 => {
                    let s = r.pick(&["approved", "rejected"]);
                    sqlx::query("UPDATE proposal SET status = ? WHERE rowid % 3 = ?")
                        .bind(s)
                        .bind(r.n(3) as i64)
                        .execute(&t.state.pool)
                        .await
                        .unwrap();
                }
                7 => {
                    let s = r.pick(&["done", "dropped", "open"]);
                    sqlx::query("UPDATE work_work_task SET data = json_set(data, '$.state', ?) WHERE rowid = ?").bind(s).bind(1 + r.n(60) as i64).execute(&t.state.pool).await.unwrap();
                }
                _ => now += Duration::minutes(r.n(60 * 9) as i64),
            }
        }
        if step % 25 == 24 {
            let m = r.pick(&["leads", "appointments"]);
            let on = r.n(2) == 0;
            let _ = t
                .cmd(
                    EIGHT,
                    ActorKind::Human,
                    "modules.set_enabled",
                    json!({"module": m, "enabled": on}),
                )
                .await;
            t.say("switch", format!("{m} {on}"));
        }
        t.say("step", format!("{step} {}", to_db(now)));
        t.rules(&to_db(now)).await;
        if step % 20 == 0 {
            t.tasks().await;
        }
    }
    t.tasks().await;
    let ev: Vec<String> = sqlx::query_scalar("SELECT json_array(at, command, event, before, after, changed, cause) FROM event_log WHERE entity_type = 'work_task' ORDER BY at, command, event, after").fetch_all(&t.state.pool).await.unwrap();
    for e in ev {
        t.say("  event", e);
    }
}
/// BYUSE_DIR: a site of the other version. BYUSE_STAGE: make | open.
#[tokio::test]
async fn n_upgrade() {
    let (Ok(dir), Ok(stage)) = (std::env::var("BYUSE_DIR"), std::env::var("BYUSE_STAGE")) else {
        return;
    };
    let t = T::open("carried-over", Path::new(&dir), stage == "make").await;
    if stage == "make" {
        t.on(true, true).await;
        t.provider().await;
        for i in 1..5 {
            t.lead(&uid(i), "2026-12-22T04:00:00Z", "new").await;
        }
        t.booking("b1", "2026-12-24", "booked").await;
        t.rules(EIGHT).await;
        t.job().await;
        t.state.pool.close().await;
        return;
    }
    t.say_api("GET", "/v1/settings/task_rules", Value::Null)
        .await;
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM job_state WHERE name = 'work.rules'")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    t.say("job rows", n);
    t.rules(EIGHT).await;
    t.lead(&uid(1), "2026-12-22T04:00:00Z", "contacted").await;
    t.lead(&uid(9), "2026-12-22T04:00:00Z", "new").await;
    t.booking("b2", "2026-12-24", "booked").await;
    t.rules(EIGHT).await;
    t.job().await;
    t.tasks().await;
    t.on(false, true).await;
    t.rules(EIGHT).await;
}
#[tokio::test]
async fn o_groups_in_order() {
    let t = T::new("groups").await;
    let (_, v) = t.api("GET", "/v1/schema", Value::Null).await;
    for g in v["groups"].as_array().unwrap() {
        t.say("group", g["group"].as_str().unwrap());
    }
    let (_, v) = t.api("GET", "/v1/commands", Value::Null).await;
    let n: Vec<String> = v["commands"]
        .as_array()
        .or(v["items"].as_array())
        .or(v.as_array())
        .into_iter()
        .flatten()
        .filter(|c| c["name"].as_str().is_some_and(|n| n.starts_with("work")))
        .map(|c| c.to_string())
        .collect();
    for c in n {
        t.say("command", c);
    }
    for j in t.state.jobs.states().await.unwrap() {
        t.say("job", format!("{} {}", j.name, j.module));
    }
}
#[tokio::test]
async fn p_speed() {
    for n in [100u64, 1000, 5000] {
        let t = T::new("speed").await;
        t.on(true, true).await;
        let at = to_db("2026-12-22T04:00:00Z".parse::<DateTime<Utc>>().unwrap());
        sqlx::query("WITH RECURSIVE k(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM k WHERE i<?1) INSERT INTO leads_lead (id,data,version,search_key,created_at,updated_at) SELECT printf('01900000-0000-7000-8000-%012d', i), json_object('name','x','phone','09120000000','status','new','message',printf('%0400d',1)), 1, '', ?2, ?2 FROM k").bind(n as i64).bind(&at).execute(&t.state.pool).await.unwrap();
        sqlx::query("INSERT INTO work_work_task (id,data,version,search_key,created_at,updated_at) SELECT 't' || id, json_object('title','تماس با درخواست تازه','kind','call','due','2026-12-23','assignee','','state','open','about','request','about_id',id,'rule','new_request','key','request:' || id), 1, '', created_at, created_at FROM leads_lead").execute(&t.state.pool).await.unwrap();
        let mut v = Vec::new();
        for _ in 0..7 {
            let a = std::time::Instant::now();
            let r = t
                .cmd(EIGHT, ActorKind::System, "work.rules", json!({}))
                .await;
            assert_eq!(r.unwrap()["changed"], 0);
            v.push(a.elapsed().as_secs_f64() * 1000.0);
        }
        v.sort_by(f64::total_cmp);
        println!("SPEED {n} open requests {:.1} ms", v[3]);
    }
}
