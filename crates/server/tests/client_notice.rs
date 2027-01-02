//! One message to several clients (module crm): who counts as a client, who
//! is left out and why, never more than the confirmed count and never twice,
//! the day's cap, stopping, offers only by consent, and only a person confirms.
//! Nothing leaves: no provider is configured. Names are invented.

use axum::{
    Router,
    body::Body,
    http::{HeaderMap, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::{Actor, ActorKind, create_user},
    config::Config,
    ctx::Ctx,
    module::Module,
};
use karb_server::app::{AppState, build_app_with};
use karb_site::SiteModule;
use serde_json::{Value, json};
use tower::ServiceExt;

struct T {
    app: Router,
    state: AppState,
    admin: String,
    _dir: tempfile::TempDir,
}

async fn send(app: &Router, req: Request<Body>) -> (StatusCode, HeaderMap, String) {
    let res = app.clone().oneshot(req).await.unwrap();
    let (status, headers) = (res.status(), res.headers().clone());
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, headers, String::from_utf8_lossy(&body).into_owned())
}

impl T {
    async fn new() -> T {
        let dir = tempfile::tempdir().unwrap();
        let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
        modules.extend(karb_modules::all());
        let (app, state) = build_app_with(Config::minimal(dir.path()), modules, Default::default())
            .await
            .unwrap();
        // A run-time password: no secret literal in the source.
        let password = format!("{:x}{:x}", rand::random::<u64>(), rand::random::<u64>());
        create_user(&state.pool, "admin", &password, "admin")
            .await
            .unwrap();
        let req = Request::post("/v1/auth/login")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({"username": "admin", "password": password}).to_string(),
            ))
            .unwrap();
        let (status, headers, _) = send(&app, req).await;
        assert!(status.is_success(), "login: {status}");
        let admin = headers[header::SET_COOKIE]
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
            _dir: dir,
        }
    }

    async fn api(&self, method: &str, uri: &str, body: Value) -> (StatusCode, Value) {
        let req = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::COOKIE, &self.admin)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        let (status, _, text) = send(&self.app, req).await;
        (status, serde_json::from_str(&text).unwrap_or(Value::Null))
    }

    async fn run(&self, command: &str, input: Value) -> Value {
        let (status, out) = self
            .api("POST", &format!("/v1/commands/{command}"), input)
            .await;
        assert!(status.is_success(), "{command}: {status} {out}");
        out
    }

    async fn create(&self, ty: &str, data: Value) -> String {
        let (status, out) = self
            .api(
                "POST",
                &format!("/v1/entities/{ty}"),
                json!({ "data": data }),
            )
            .await;
        assert!(status.is_success(), "create {ty}: {status} {out}");
        out["id"].as_str().unwrap().to_owned()
    }
}

/// Quiet hours two hours from now, whatever the wall clock says.
async fn open_hours(t: &T, daily_cap: u32) {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let hour = (secs / 3600 % 24) as u32;
    t.run(
        "crm.outreach.settings_set",
        json!({"timezone": "Etc/UTC", "quiet_from_hour": (hour + 2) % 24,
               "quiet_to_hour": (hour + 3) % 24, "daily_cap": daily_cap,
               "optout_line": "لغو: ۱۱"}),
    )
    .await;
}

/// A business with a deal at `stage`.
async fn business(t: &T, name: &str, phone: &str, stage: &str) -> String {
    let id = t
        .create(
            "crm_business",
            json!({"name": name, "phone": phone, "category": "کلینیک"}),
        )
        .await;
    t.create(
        "crm_opportunity",
        json!({"title": name, "business": id, "stage": stage}),
    )
    .await;
    id
}

async fn queued(t: &T) -> Vec<(String, String, String)> {
    sqlx::query_as("SELECT channel, recipient, body FROM outbox ORDER BY recipient")
        .fetch_all(&t.state.pool)
        .await
        .unwrap()
}

async fn feed(t: &T) -> Value {
    let ctx = Ctx::system(Actor {
        sub: "system".into(),
        username: "system".into(),
        perms: vec!["crm:system".into()],
        kind: ActorKind::System,
    });
    t.state
        .commands
        .run(&ctx, "crm.notice.feed", json!({}))
        .await
        .unwrap()
}

/// `(name, state, why)` of the latest notice.
async fn states(t: &T) -> Vec<(String, String, String)> {
    let result = t.run("crm.notice.result", json!({})).await;
    result["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| {
            let s = |k: &str| m[k].as_str().unwrap_or_default().to_owned();
            (s("name"), s("state"), s("why"))
        })
        .collect()
}

fn confirm(key: &str, ids: &[&String]) -> Value {
    json!({"key": key, "body": "سلام {نام}", "businesses": ids, "confirmed": ids.len(),
           "sms_part_rial": 900})
}

/// `answer` without its ids. They are random, and one can hold the digits
/// `0912` by chance.
fn without_ids(answer: &Value) -> Value {
    let id = |s: &str| s.len() == 36 && s.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-');
    match answer {
        Value::String(s) if id(s) => Value::Null,
        Value::Array(a) => a.iter().map(without_ids).collect(),
        Value::Object(o) => o
            .iter()
            .map(|(k, v)| (k.clone(), without_ids(v)))
            .collect::<serde_json::Map<_, _>>()
            .into(),
        other => other.clone(),
    }
}

#[tokio::test]
async fn who_said_no_gets_nothing_and_the_preview_says_who_is_left_out() {
    let t = T::new().await;
    open_hours(&t, 50).await;
    let alef = business(&t, "الف", "09120000001", "active").await;
    let be = business(&t, "ب", "09120000002", "delivered").await;
    let said_no = business(&t, "پ", "09120000003", "active").await;
    t.create(
        "crm_contact",
        json!({"business": said_no, "name": "کسی", "do_not_contact": true}),
    )
    .await;
    let landline = business(&t, "ت", "02100000000", "payment_received").await;
    let not_yet = business(&t, "ث", "09120000005", "proposal").await;
    // Bale wins over SMS.
    t.create(
        "crm_contact",
        json!({"business": be, "name": "کسی", "bale_id": "555"}),
    )
    .await;

    let list = t.run("crm.notice.clients", json!({})).await;
    assert_eq!(list["clients"].as_array().unwrap().len(), 4, "{list}");
    assert!(
        !list.to_string().contains(&not_yet),
        "not a client yet: {list}"
    );
    // Each number in any form it is written with, anywhere; then what is left
    // of one (a part, a masked one), outside the ids, which are random.
    let raw = list.to_string();
    assert!(
        !raw.contains("912000000")
            && !raw.contains("2100000000")
            && !without_ids(&list).to_string().contains("0912"),
        "no number: {list}"
    );

    let all = [&alef, &be, &said_no, &landline, &not_yet];
    let seen = t
        .run(
            "crm.notice.preview",
            json!({"body": "سلام {name}", "businesses": all, "sms_part_rial": 900}),
        )
        .await;
    assert_eq!(seen["recipients"].as_array().unwrap().len(), 2, "{seen}");
    assert_eq!(seen["sms_parts"], 1, "{seen}");
    assert_eq!(seen["cost_rial"], 900, "{seen}");
    let why: Vec<&str> = seen["left_out"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l["why"].as_str().unwrap())
        .collect();
    assert_eq!(why.len(), 2, "{seen}");
    assert!(
        why.contains(&"do_not_contact") && why.contains(&"no_way"),
        "{seen}"
    );

    // Confirming sends nothing by itself; the job does, with the text shown.
    let out = t.run("crm.notice.send", confirm("n1", &all)).await;
    assert_eq!(out["accepted"], 2, "{out}");
    assert!(queued(&t).await.is_empty());
    assert_eq!(feed(&t).await["queued"], 2);
    assert_eq!(
        queued(&t).await,
        [
            (
                "sms".to_owned(),
                "09120000001".to_owned(),
                "سلام الف\nلغو: ۱۱".to_owned()
            ),
            ("bale".to_owned(), "555".to_owned(), "سلام ب".to_owned()),
        ]
    );
    assert!(states(&t).await.iter().all(|s| s.1 == "pending"));
}

#[tokio::test]
async fn never_more_than_confirmed_and_never_twice() {
    let t = T::new().await;
    open_hours(&t, 50).await;
    let a = business(&t, "الف", "09120000001", "active").await;
    let b = business(&t, "ب", "09120000002", "active").await;
    // The person saw one receiver; a second id in the list adds nobody.
    let input = json!({"key": "n1", "body": "خبر", "businesses": [a, b], "confirmed": 1});
    let out = t.run("crm.notice.send", input.clone()).await;
    assert_eq!(out["accepted"], 1, "{out}");
    assert_eq!(out["left_out"][0]["why"], "over_count", "{out}");
    assert_eq!(feed(&t).await["queued"], 1);
    // Confirmed again and fed again, as after a restart: nothing more.
    let mut again = input;
    again["confirmed"] = json!(2);
    assert_eq!(t.run("crm.notice.send", again).await["accepted"], 1);
    assert_eq!(feed(&t).await["queued"], 0);
    assert_eq!(queued(&t).await.len(), 1);
}

#[tokio::test]
async fn a_run_waits_at_the_days_cap_goes_on_and_can_be_stopped() {
    let t = T::new().await;
    open_hours(&t, 1).await;
    let a = business(&t, "الف", "09120000001", "active").await;
    let b = business(&t, "ب", "09120000002", "active").await;
    let c = business(&t, "پ", "09120000003", "active").await;
    t.run("crm.notice.send", confirm("n1", &[&a, &b, &c])).await;
    assert_eq!(feed(&t).await["queued"], 1);
    assert_eq!(feed(&t).await["queued"], 0, "the day is full");
    open_hours(&t, 2).await;
    assert_eq!(feed(&t).await["queued"], 1);
    assert_eq!(
        t.run("crm.notice.stop", json!({"key": "n1"})).await["stopped"],
        1
    );
    open_hours(&t, 50).await;
    assert_eq!(feed(&t).await["queued"], 0);
    let got: Vec<String> = states(&t).await.into_iter().map(|s| s.1).collect();
    assert_eq!(got.iter().filter(|s| *s == "pending").count(), 2, "{got:?}");
    assert_eq!(got.iter().filter(|s| *s == "stopped").count(), 1, "{got:?}");
}

#[tokio::test]
async fn a_no_said_after_the_confirmation_still_counts() {
    let t = T::new().await;
    open_hours(&t, 50).await;
    let a = business(&t, "الف", "09120000001", "active").await;
    t.run("crm.notice.send", confirm("n1", &[&a])).await;
    t.create(
        "crm_contact",
        json!({"business": a, "name": "کسی", "do_not_contact": true}),
    )
    .await;
    assert_eq!(feed(&t).await["queued"], 0);
    assert!(queued(&t).await.is_empty());
    assert_eq!(states(&t).await[0].1, "left");
}

#[tokio::test]
async fn an_offer_goes_only_to_a_contact_who_agreed() {
    let t = T::new().await;
    open_hours(&t, 50).await;
    // The business's own number is not anyone's yes.
    let a = business(&t, "الف", "09120000001", "active").await;
    let b = business(&t, "ب", "09120000002", "active").await;
    t.create(
        "crm_contact",
        json!({"business": b, "name": "کسی", "phone": "09120000009", "offers_ok": true}),
    )
    .await;
    let seen = t
        .run(
            "crm.notice.preview",
            json!({"kind": "offer", "body": "پیشنهاد", "businesses": [a, b]}),
        )
        .await;
    assert_eq!(seen["left_out"][0]["why"], "no_consent", "{seen}");
    let mut input = confirm("n1", &[&a, &b]);
    input["kind"] = json!("offer");
    assert_eq!(t.run("crm.notice.send", input).await["accepted"], 1);
    feed(&t).await;
    assert_eq!(queued(&t).await[0].1, "09120000009");
}

#[tokio::test]
async fn only_a_person_confirms() {
    let t = T::new().await;
    let a = business(&t, "الف", "09120000001", "active").await;
    for kind in [ActorKind::Agent, ActorKind::Visitor, ActorKind::System] {
        let ctx = Ctx::system(Actor {
            sub: "x".into(),
            username: "x".into(),
            perms: vec!["*:*".into()],
            kind,
        });
        let out = t
            .state
            .commands
            .run(&ctx, "crm.notice.send", confirm("n2", &[&a]))
            .await;
        assert!(out.is_err(), "{out:?}");
    }
}

#[cfg(feature = "leads")]
#[tokio::test]
async fn a_site_we_run_makes_a_business_a_client() {
    let t = T::new().await;
    let id = t
        .create(
            "crm_business",
            json!({"name": "الف", "phone": "09120000001"}),
        )
        .await;
    assert_eq!(
        t.run("crm.notice.clients", json!({})).await["clients"],
        json!([])
    );
    t.create(
        "fleet_customer_site",
        json!({"site_id": "s1", "host_id": "h1", "business_id": id, "domain": "a.example"}),
    )
    .await;
    let list = t.run("crm.notice.clients", json!({})).await;
    assert_eq!(list["clients"][0]["channel"], "sms", "{list}");
}

/// The sender got no clear answer: the outbox says `failed` with its delivery
/// unknown. The person may have the message, so the list doesn't say it failed.
#[tokio::test]
async fn a_message_that_may_have_arrived_is_not_said_to_have_failed() {
    let t = T::new().await;
    open_hours(&t, 50).await;
    let mut ids = vec![];
    for (name, phone) in [("الف", "09120000001"), ("ب", "09120000002")] {
        ids.push(business(&t, name, phone, "payment_received").await);
    }
    let input = json!({"key": "k1", "body": "سلام", "businesses": ids, "confirmed": 2});
    assert_eq!(t.run("crm.notice.send", input).await["accepted"], 2);
    feed(&t).await;
    for (business, delivery) in [(&ids[0], None), (&ids[1], Some("unknown"))] {
        let done = sqlx::query(
            "UPDATE outbox SET status = 'failed', delivery = ?
             WHERE id = (SELECT outbox_id FROM crm_notice_to WHERE business_id = ?)",
        )
        .bind(delivery)
        .bind(business)
        .execute(&t.state.pool)
        .await
        .unwrap();
        assert_eq!(done.rows_affected(), 1);
    }
    let said: Vec<String> = states(&t).await.into_iter().map(|(_, s, _)| s).collect();
    assert_eq!(said, ["failed", "unknown"]);
}
