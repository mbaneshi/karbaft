//! One service notice to several clients (module crm): who counts as a
//! client, who is left out and why, what is queued, that the same notice
//! never reaches one twice, the day's cap, and that only a person sends.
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
    site::SiteModule,
};
use karb_server::app::{AppState, build_app_with};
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

#[tokio::test]
async fn a_notice_reaches_each_client_once_and_names_who_it_left_out() {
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
    let listed: Vec<&str> = list["clients"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["business"].as_str().unwrap())
        .collect();
    assert!(
        !listed.contains(&not_yet.as_str()),
        "not a client yet: {list}"
    );
    assert_eq!(listed.len(), 4, "{list}");
    assert!(!list.to_string().contains("0912"), "no number: {list}");

    let all = json!([alef, be, said_no, landline, not_yet]);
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
    assert!(queued(&t).await.is_empty(), "a preview sends nothing");

    let input = json!({"key": "n1", "body": "سلام {name}", "businesses": all, "sms_part_rial": 900});
    let out = t.run("crm.notice.send", input.clone()).await;
    assert_eq!(out["queued"], 2, "{out}");
    let rows = queued(&t).await;
    assert_eq!(
        rows,
        [
            (
                "sms".to_owned(),
                "09120000001".to_owned(),
                "سلام الف\nلغو: ۱۱".to_owned()
            ),
            ("bale".to_owned(), "555".to_owned(), "سلام ب".to_owned()),
        ]
    );
    let again = t.run("crm.notice.send", input).await;
    assert_eq!(
        (&again["queued"], &again["already"]),
        (&json!(0), &json!(2)),
        "{again}"
    );
    assert_eq!(queued(&t).await.len(), 2);

    let result = t.run("crm.notice.result", json!({"key": "n1"})).await;
    assert_eq!(result["messages"][0]["state"], "pending", "{result}");
    assert_eq!(
        t.run("crm.notice.clients", json!({})).await["sms_part_rial"],
        900
    );

    // The same key names one text.
    let (status, _) = t
        .api(
            "POST",
            "/v1/commands/crm.notice.send",
            json!({"key": "n1", "body": "دیگر", "businesses": [alef]}),
        )
        .await;
    assert!(!status.is_success());

    // Only a person.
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
            .run(
                &ctx,
                "crm.notice.send",
                json!({"key": "n2", "body": "x", "businesses": [alef]}),
            )
            .await;
        assert!(out.is_err(), "{out:?}");
    }
}

#[tokio::test]
async fn over_the_days_cap_the_rest_wait_for_another_send() {
    let t = T::new().await;
    open_hours(&t, 1).await;
    let a = business(&t, "الف", "09120000001", "active").await;
    let b = business(&t, "ب", "09120000002", "active").await;
    let input = json!({"key": "n1", "body": "خبر", "businesses": [a, b]});
    let out = t.run("crm.notice.send", input.clone()).await;
    assert_eq!(out["queued"], 1, "{out}");
    assert_eq!(out["left_out"][0]["why"], "cap_daily", "{out}");
    open_hours(&t, 5).await;
    let out = t.run("crm.notice.send", input).await;
    assert_eq!(
        (&out["queued"], &out["already"]),
        (&json!(1), &json!(1)),
        "{out}"
    );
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
