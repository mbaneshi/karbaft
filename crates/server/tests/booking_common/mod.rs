//! Shared by the booking flow tests: a clinic on a frozen clock and a
//! published page `book` with the booking block `bk`; SMS goes to a fake
//! provider that records each message.
#![allow(dead_code)]

use async_trait::async_trait;
use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{Request, StatusCode, header},
};
use chrono::{DateTime, Utc};
use http_body_util::BodyExt;
use karb_core::{
    auth::{Actor, ActorKind},
    capability::{Capabilities, CapabilityError, SmsProvider},
    clock::FixedClock,
    config::{AppointmentsConfig, Config, EndUsersConfig},
    ctx::Ctx,
    module::Module,
};
use karb_server::app::{AppState, build_state};
use karb_site::SiteModule;
use serde_json::{Value, json};
use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tower::ServiceExt;

/// Records messages; can be switched to fail like a provider outage.
#[derive(Default)]
pub struct Sms {
    pub sent: Mutex<Vec<(String, String)>>,
    pub down: AtomicBool,
    /// While set, a message is on its way and not yet taken.
    pub slow: AtomicBool,
    pub asked: AtomicBool,
}

#[async_trait]
impl SmsProvider for Sms {
    fn id(&self) -> &'static str {
        "test"
    }
    async fn send(&self, to: &str, text: &str) -> Result<String, CapabilityError> {
        if self.down.load(Ordering::SeqCst) {
            return Err(CapabilityError::Unavailable("down".into()));
        }
        self.asked.store(true, Ordering::SeqCst);
        while self.slow.load(Ordering::SeqCst) {
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        }
        let mut s = self.sent.lock().unwrap();
        s.push((to.to_owned(), text.to_owned()));
        Ok(format!("m{}", s.len()))
    }
}

impl Sms {
    pub fn count(&self) -> usize {
        self.sent.lock().unwrap().len()
    }
    /// The 6-digit code in the last message.
    pub fn last_code(&self) -> String {
        let sent = self.sent.lock().unwrap();
        let text = &sent.last().expect("an sms").1;
        let digits: String = text.chars().filter(char::is_ascii_digit).collect();
        digits[digits.len() - 6..].to_owned()
    }
    pub fn set_down(&self, down: bool) {
        self.down.store(down, Ordering::SeqCst);
    }
}

pub const NAME: &str = "مریم آزمایشی";
pub const MOBILE: &str = "09121234567";
pub const WED: &str = "2026-12-16";

/// Saturday 2026-12-12 11:30 in Tehran.
pub fn now() -> DateTime<Utc> {
    "2026-12-12T08:00:00Z".parse().unwrap()
}

pub struct T {
    pub app: Router,
    pub state: AppState,
    pub svc: String,
    pub p1: String,
    pub sms: Arc<Sms>,
    _dir: tempfile::TempDir,
}

/// The public routes, the modules' addresses and end-user sign-in, on `state`.
fn router(state: &AppState) -> Router {
    let ours = karb_server::public::public_router().merge(karb_server::end_users::routes());
    karb_server::addresses::mount(state, ours)
        .unwrap()
        .with_state(state.clone())
        .layer(axum::middleware::from_fn(karb_server::to_the_end::run))
}

pub fn owner() -> Ctx {
    Ctx {
        clock: Arc::new(FixedClock(now())),
        ..Ctx::system(Actor {
            sub: "owner".into(),
            username: "owner".into(),
            perms: vec!["*:*".into()],
            kind: ActorKind::Human,
        })
    }
}

pub async fn create(state: &AppState, type_: &str, data: Value) -> String {
    let out = state
        .commands
        .run(
            &owner(),
            &format!("{type_}.create"),
            json!({ "data": data }),
        )
        .await
        .unwrap_or_else(|e| panic!("creating a {type_}: {e:?}"));
    out["id"].as_str().unwrap().to_owned()
}

pub struct Setup {
    pub settings: Value,
    pub service: Value,
    /// Link the doctors to the service.
    pub link: bool,
    /// Fix the block to the service.
    pub fixed: bool,
    /// `[appointments] codes_per_hour`; None: the default.
    pub codes_per_hour: Option<u32>,
    /// No SMS provider at all.
    pub no_sms: bool,
}

impl Default for Setup {
    fn default() -> Self {
        Setup {
            settings: json!({}),
            service: json!({}),
            link: true,
            fixed: false,
            codes_per_hour: None,
            no_sms: false,
        }
    }
}

/// A clinic (one 30-minute service, two doctors open 09:00–12:00 every
/// day but Friday) and a published page `book` with the block `bk`. The
/// public router runs on a frozen clock.
pub async fn setup(o: Setup) -> T {
    let dir = tempfile::tempdir().unwrap();
    let mut config = Config {
        end_users: Some(EndUsersConfig::default()),
        ..Config::minimal(dir.path())
    };
    if let Some(n) = o.codes_per_hour {
        config.appointments = AppointmentsConfig { codes_per_hour: n };
    }
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let sms = Arc::new(Sms::default());
    let caps = if o.no_sms {
        Capabilities::default()
    } else {
        Capabilities::default().with_sms(sms.clone())
    };
    // No background tasks: they would run on the real clock while the router
    // runs on a frozen one, and the bookings due runner would expire holds
    // made at the frozen time mid-test (a flake on slow CI). The tests drive
    // the router and commands directly; `run_due` is called by hand.
    let state = build_state(config, modules, caps).await.unwrap();
    let mut settings = json!({"key": "site", "sms_code": false});
    for (k, v) in o.settings.as_object().unwrap() {
        settings[k] = v.clone();
    }
    create(&state, "booking_settings", settings).await;
    let loc = create(
        &state,
        "location",
        json!({"name": "کلینیک", "timezone": "Asia/Tehran"}),
    )
    .await;
    let mut svc = json!({"name": "ویزیت دندان", "duration_min": 30, "location": loc});
    for (k, v) in o.service.as_object().unwrap() {
        svc[k] = v.clone();
    }
    let svc = create(&state, "service", svc).await;
    let mut ps = vec![];
    for n in ["دکتر الف", "دکتر ب"] {
        let p = create(&state, "provider", json!({"name": n, "location": loc})).await;
        for wd in ["sat", "sun", "mon", "tue", "wed", "thu"] {
            create(
                &state,
                "availability_rule",
                json!({"provider": p, "weekday": wd, "start": "09:00", "end": "12:00"}),
            )
            .await;
        }
        if o.link {
            create(
                &state,
                "provider_service",
                json!({"provider": p, "service": svc}),
            )
            .await;
        }
        ps.push(p);
    }
    let props = if o.fixed {
        json!({"title": "نوبت بگیرید", "service": svc})
    } else {
        json!({"title": "نوبت بگیرید"})
    };
    state
        .commands
        .run(
            &owner(),
            "page.create",
            json!({"data": {"slug": "book", "title": "نوبت", "published": true,
            "doc": {"sections": [{"blocks": [{"id": "bk", "type": "booking", "props": props}]}]}}}),
        )
        .await
        .unwrap();
    let mut fixed = state.clone();
    fixed.clock = Arc::new(FixedClock(now()));
    let app = router(&fixed);
    T {
        app,
        state: fixed,
        svc,
        p1: ps[0].clone(),
        sms,
        _dir: dir,
    }
}

pub fn enc(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

pub async fn get(t: &T, uri: &str) -> (StatusCode, Option<String>, String) {
    let res = t
        .app
        .clone()
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    read(res).await
}

pub async fn read(res: axum::response::Response) -> (StatusCode, Option<String>, String) {
    let status = res.status();
    let location = res
        .headers()
        .get(header::LOCATION)
        .map(|v| v.to_str().unwrap().to_owned());
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, location, String::from_utf8(body.to_vec()).unwrap())
}

pub async fn post(
    t: &T,
    uri: &str,
    fields: &[(&str, &str)],
) -> (StatusCode, Option<String>, String) {
    post_from(t, "203.0.113.7", uri, fields).await
}

/// [`post`] from the client address `ip`.
pub async fn post_from(
    t: &T,
    ip: &str,
    uri: &str,
    fields: &[(&str, &str)],
) -> (StatusCode, Option<String>, String) {
    let peer: SocketAddr = format!("{ip}:40000").parse().unwrap();
    let body = fields
        .iter()
        .map(|(k, v)| format!("{k}={}", enc(v)))
        .collect::<Vec<_>>()
        .join("&");
    let res = t
        .app
        .clone()
        .oneshot(
            Request::post(uri)
                .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                .extension(ConnectInfo(peer))
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .unwrap();
    read(res).await
}

/// The `<main>` of a page: where no script may appear.
pub fn main_of(html: &str) -> &str {
    let a = html.find("<main").expect("a main element");
    let b = html.find("</main>").expect("main closes");
    &html[a..b]
}

/// The slot tokens on a day page, in order.
pub fn tokens(html: &str) -> Vec<String> {
    html.split(r#"<button name="token" value=""#)
        .skip(1)
        .map(|s| s[..s.find('"').unwrap()].to_owned())
        .collect()
}

pub async fn day_page(t: &T) -> String {
    let (s, _, html) = get(t, &format!("/book?s={}&p={}&d={WED}", t.svc, t.p1)).await;
    assert_eq!(s, StatusCode::OK);
    html
}

pub async fn hold(
    t: &T,
    token: &str,
    mobile: &str,
    extra: &[(&str, &str)],
) -> (StatusCode, Option<String>, String) {
    let mut f: Vec<(&str, &str)> = vec![
        ("token", token),
        ("name", NAME),
        ("mobile", mobile),
        ("s", &t.svc),
        ("p", &t.p1),
        ("d", WED),
        ("website", ""),
    ];
    f.extend_from_slice(extra);
    post(t, "/b/book/bk/hold", &f).await
}

pub async fn booking_rows(t: &T) -> Vec<Value> {
    let rows: Vec<String> = sqlx::query_scalar("SELECT data FROM appointments_booking")
        .fetch_all(&t.state.pool)
        .await
        .unwrap();
    rows.iter()
        .map(|r| serde_json::from_str(r).unwrap())
        .collect()
}

/// Moves the public router's frozen clock `minutes` past [`now`].
pub fn advance(t: &mut T, minutes: i64) {
    t.state.clock = Arc::new(FixedClock(now() + chrono::Duration::minutes(minutes)));
    t.app = router(&t.state);
}
