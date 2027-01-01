//! A public sample (the `public_sample` setting) takes a visitor's forms and
//! keeps and sends nothing; a customer's demo takes them like any site. The showcase pack has every public form (needs the
//! default build).
#![cfg(all(
    feature = "leads",
    feature = "appointments",
    feature = "shop",
    feature = "licenses",
    feature = "journeys",
    feature = "redirects",
    feature = "seo",
    feature = "aliases"
))]

use assert_cmd::Command;
use async_trait::async_trait;
use axum::{
    Router,
    body::Body,
    http::{HeaderMap, Method, Request, StatusCode, header},
};
use chrono::Utc;
use http_body_util::BodyExt;
use karb_core::{
    auth::{Actor, ActorKind},
    capability::{Capabilities, CapabilityError, SmsProvider},
    clock::to_db,
    config::Config,
    ctx::Ctx,
    module::Module,
};
use karb_server::{
    app::{AppState, build_app_with},
    sample_site::{INTAKE_DISCARDED, INTAKE_HEADER},
};
use karb_site::SiteModule;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::{Arc, Mutex};
use tower::ServiceExt;

const SENTENCE: &str = "این یک سایت نمونه است؛ درخواست شما جایی ثبت نشد.";
const FORM: &str = "application/x-www-form-urlencoded";
const JSON: &str = "application/json";

#[derive(Default)]
struct Sms(Mutex<usize>);

#[async_trait]
impl SmsProvider for Sms {
    fn id(&self) -> &'static str {
        "test"
    }
    async fn send(&self, _: &str, _: &str) -> Result<String, CapabilityError> {
        *self.0.lock().unwrap() += 1;
        Ok("m".into())
    }
}

impl Sms {
    fn count(&self) -> usize {
        *self.0.lock().unwrap()
    }
}

/// A site's folder with end-user sign-in, and nothing in it.
fn empty_folder() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("site.toml"),
        format!(
            "data_dir = {:?}\nbind = \"127.0.0.1:0\"\nbase_url = \"http://127.0.0.1/\"\n\n[end_users]\n",
            dir.path().join("data")
        ),
    )
    .unwrap();
    dir
}

/// The showcase pack with its demo rows, applied with `flags` besides
/// `--demo`.
fn folder(flags: &[&str]) -> tempfile::TempDir {
    let dir = empty_folder();
    let pack = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs/showcase");
    Command::cargo_bin("karb")
        .unwrap()
        .args(["pack", "apply", "--demo"])
        .args(flags)
        .arg("--config")
        .arg(dir.path().join("site.toml"))
        .arg("--pack")
        .arg(pack)
        .assert()
        .success();
    dir
}

struct Site {
    app: Router,
    state: AppState,
    sms: Arc<Sms>,
}

async fn start(dir: &Path) -> Site {
    let config = Config::load(&dir.join("site.toml")).unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let sms = Arc::new(Sms::default());
    let caps = Capabilities::default().with_sms(sms.clone());
    let (app, state) = build_app_with(config, modules, caps).await.unwrap();
    Site { app, state, sms }
}

struct Res {
    status: StatusCode,
    headers: HeaderMap,
    body: String,
}

async fn send(
    app: &Router,
    method: Method,
    uri: &str,
    headers: &[(header::HeaderName, &str)],
    body: String,
) -> Res {
    let mut r = Request::builder().method(method).uri(uri);
    for (name, value) in headers {
        r = r.header(name, *value);
    }
    let res = app
        .clone()
        .oneshot(r.body(Body::from(body)).unwrap())
        .await
        .unwrap();
    let (status, headers) = (res.status(), res.headers().clone());
    let body = res.into_body().collect().await.unwrap().to_bytes();
    Res {
        status,
        headers,
        body: String::from_utf8_lossy(&body).into_owned(),
    }
}

async fn get(app: &Router, uri: &str) -> Res {
    send(app, Method::GET, uri, &[], String::new()).await
}

async fn post(app: &Router, uri: &str, body: &str) -> Res {
    let h = [(header::CONTENT_TYPE, FORM)];
    send(app, Method::POST, uri, &h, body.to_owned()).await
}

/// Every table's row count.
async fn rows(state: &AppState) -> BTreeMap<String, i64> {
    let tables: Vec<String> =
        // `subscription_bookmark` is the kernel's own scan job's position and
        // `heartbeat` its sign of life (first written just after the start):
        // both are written in the background whatever the requests do.
        sqlx::query_scalar(
            "SELECT name FROM sqlite_master WHERE type = 'table'
             AND name NOT IN ('subscription_bookmark', 'heartbeat')",
        )
            .fetch_all(&state.pool)
            .await
            .unwrap();
    let mut out = BTreeMap::new();
    for t in tables {
        let n = sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM \"{t}\"")))
            .fetch_one(&state.pool)
            .await
            .unwrap();
        out.insert(t, n);
    }
    out
}

/// Does now what the site still has to do for what came before: its waiting
/// messages, and the follow-ups its scan books. Left alone it does so within
/// ten seconds, on a slow machine in the middle of a comparison.
async fn settle(state: &AppState) {
    let job = Ctx::system(Actor::job(&["subscription:system", "outbox:system"]));
    for _ in 0..200 {
        for command in ["subscription.scan", "outbox.send"] {
            state.commands.run(&job, command, json!({})).await.unwrap();
        }
        while state.jobs.run_due().await.unwrap() > 0 {}
        let left: i64 = sqlx::query_scalar(
            "SELECT (SELECT COUNT(*) FROM subscription_bookmark
                     WHERE seq < (SELECT COALESCE(MAX(seq), 0) FROM event_log))
                  + (SELECT COUNT(*) FROM job_once
                     WHERE status = 'running' OR (status = 'pending' AND run_at <= ?))
                  + (SELECT COUNT(*) FROM outbox WHERE status = 'pending')",
        )
        .bind(to_db(Utc::now()))
        .fetch_one(&state.pool)
        .await
        .unwrap();
        if left == 0 {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    panic!("the site still had work of its own to do");
}

/// The tables that gained rows, and how many.
fn gained(before: &BTreeMap<String, i64>, after: &BTreeMap<String, i64>) -> BTreeMap<String, i64> {
    after
        .iter()
        .map(|(t, n)| (t.clone(), n - before.get(t).copied().unwrap_or(0)))
        .filter(|(_, n)| *n != 0)
        .collect()
}

/// The first `value` of a control named `name`.
fn value(body: &str, name: &str) -> String {
    let at = body
        .split(&format!("name=\"{name}\" value=\""))
        .nth(1)
        .unwrap_or_else(|| panic!("no {name}"));
    at.split('"').next().unwrap().to_owned()
}

/// The booking steps a visitor takes, to the body of the hold.
async fn hold_body(app: &Router) -> String {
    let s = value(&get(app, "/nobat").await.body, "s");
    let p = value(&get(app, &format!("/nobat?s={s}")).await.body, "p");
    let days = get(app, &format!("/nobat?s={s}&p={p}")).await.body;
    for d in days.split("name=\"d\" value=\"").skip(1) {
        let d = d.split('"').next().unwrap();
        let page = get(app, &format!("/nobat?s={s}&p={p}&d={d}")).await.body;
        if page.contains("name=\"token\"") {
            let token = value(&page, "token").replace('+', "%2B");
            let k = value(&page, "k");
            return format!(
                "s={s}&p={p}&d={d}&k={k}&token={token}&name=Sara&mobile=09121234567&website="
            );
        }
    }
    panic!("no free slot");
}

const LEAD: &str = "name=Sara&phone=09121234567&message=hello&website=";
const SIGN_IN: &str = "phone=09121234567";

/// The owner's session cookie, by password.
async fn owner_cookie(site: &Site) -> String {
    let password = format!("pw-{:016x}", rand::random::<u64>());
    karb_core::auth::create_user(&site.state.pool, "owner", &password, "admin")
        .await
        .unwrap();
    let h = [(header::CONTENT_TYPE, JSON)];
    let body = json!({"username": "owner", "password": password}).to_string();
    let res = send(&site.app, Method::POST, "/v1/auth/login", &h, body).await;
    assert_eq!(res.status, StatusCode::NO_CONTENT, "{}", res.body);
    let cookie = res.headers[header::SET_COOKIE].to_str().unwrap();
    cookie.split(';').next().unwrap().to_owned()
}

/// The switch, as the panel saves it.
async fn switch(site: &Site, cookie: &str, closed: bool, version: i64) {
    let h = [(header::COOKIE, cookie), (header::CONTENT_TYPE, JSON)];
    let body = json!({"value": {"forms_closed": closed}, "version": version}).to_string();
    let uri = "/v1/settings/public_sample";
    let res = send(&site.app, Method::PUT, uri, &h, body).await;
    assert_eq!(res.status, StatusCode::OK, "{}", res.body);
}

#[tokio::test]
async fn a_customer_demo_takes_the_forms_until_the_panel_closes_them() {
    let dir = folder(&[]);
    let site = start(dir.path()).await;
    let hold = hold_body(&site.app).await;

    // Switch off: stored and sent, as on any site. Still marked a sample.
    let first = get(&site.app, "/").await;
    assert_eq!(first.headers["x-robots-tag"], "noindex");
    assert!(first.body.contains("class=\"sample-strip\""));
    assert!(!first.headers.contains_key(INTAKE_HEADER));

    let before = rows(&site.state).await;
    let res = post(&site.app, "/f/contact/form", LEAD).await;
    assert_eq!(res.status, StatusCode::SEE_OTHER, "{}", res.body);
    assert_eq!(res.headers[header::LOCATION], "/contact?sent=1#form");
    assert!(res.body.is_empty());
    assert!(!res.headers.contains_key(INTAKE_HEADER));
    let lead = gained(&before, &rows(&site.state).await);
    assert!(lead.keys().any(|t| t.contains("lead")), "{lead:?}");

    let before = rows(&site.state).await;
    let res = post(&site.app, "/b/nobat/nobat/hold", &hold).await;
    assert_eq!(res.status, StatusCode::SEE_OTHER, "{}", res.body);
    let to = res.headers[header::LOCATION].to_str().unwrap();
    assert!(to.starts_with("/b/nobat/nobat/done/"), "{to}");
    let held = gained(&before, &rows(&site.state).await);
    assert!(held.keys().any(|t| t.contains("appointment")), "{held:?}");

    settle(&site.state).await;
    let (before, sent) = (rows(&site.state).await, site.sms.count());
    let res = post(&site.app, "/u/sign-in", SIGN_IN).await;
    assert_eq!(res.status, StatusCode::OK, "{}", res.body);
    assert!(res.body.contains("name=\"code\""), "{}", res.body);
    assert_eq!(site.sms.count(), sent + 1);
    assert!(!gained(&before, &rows(&site.state).await).is_empty());

    // Switched on from the panel, on the running server.
    let cookie = owner_cookie(&site).await;
    switch(&site, &cookie, true, 0).await;
    let first = get(&site.app, "/").await;
    assert_eq!(first.headers[INTAKE_HEADER], INTAKE_DISCARDED);
    settle(&site.state).await;
    let (before, sent) = (rows(&site.state).await, site.sms.count());
    for (uri, body) in [
        ("/f/contact/form", LEAD),
        ("/b/nobat/nobat/hold", hold.as_str()),
        ("/b/nobat/nobat/confirm", "booking=x&code=123456"),
        ("/b/cancel/sometoken", ""),
        ("/products/bowl-turquoise", LEAD),
        ("/u/sign-in", SIGN_IN),
        ("/u/verify", "phone=09121234567&code=123456"),
        ("/plans/basic/buy", ""),
    ] {
        let res = post(&site.app, uri, body).await;
        assert_eq!(res.status, StatusCode::OK, "{uri}");
        assert!(res.body.contains(SENTENCE), "{uri}");
        assert!(
            res.body.contains("href=\"https://karbaft.ir/contact\""),
            "{uri}"
        );
        assert_eq!(res.headers[INTAKE_HEADER], INTAKE_DISCARDED, "{uri}");
        assert!(!res.headers.contains_key(header::SET_COOKIE), "{uri}");
    }
    assert_eq!(gained(&before, &rows(&site.state).await), BTreeMap::new());
    assert_eq!(site.sms.count(), sent);

    // And off again.
    switch(&site, &cookie, false, 1).await;
    let res = post(&site.app, "/f/contact/form", LEAD).await;
    assert_eq!(res.status, StatusCode::SEE_OTHER, "{}", res.body);
    assert!(!res.headers.contains_key(INTAKE_HEADER));
}

/// English on, with what it takes to be served: the site's name, the chrome
/// and the home page translated.
async fn english_ready(state: &AppState) {
    let ctx = Ctx::system(Actor {
        sub: "owner".into(),
        username: "owner".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Human,
    });
    let run = async |command: &str, input: serde_json::Value| {
        let done = state.commands.run(&ctx, command, input).await;
        done.unwrap_or_else(|e| panic!("{command}: {e:?}"));
    };
    let on = json!({"group": "languages", "version": 0,
        "value": {"base": "fa", "enabled": ["en"]}});
    run("settings.update", on).await;
    let site = json!({"group": "site", "version": 0, "value": {"name": "نمونه", "tagline": "",
        "primary_color": "#16235A", "show_tagline": true}});
    run("settings.update", site).await;
    let page = json!({"data": {"slug": "home", "title": "خانه", "published": true,
        "doc": {"sections": [{"blocks": [{"id": "t1", "type": "text",
            "props": {"markdown": "سلام"}}]}]}}});
    run("page.create", page).await;
    let home: String =
        sqlx::query_scalar("SELECT id FROM site_page WHERE json_extract(data, '$.slug') = 'home'")
            .fetch_one(&state.pool)
            .await
            .unwrap();
    for (type_, id, fields) in [
        ("settings", "site", json!({"name": "Sample"})),
        ("settings", "chrome", json!({})),
        (
            "page",
            home.as_str(),
            json!({"title": "Home", "block:t1/markdown": "Hello"}),
        ),
    ] {
        let input = json!({"target_type": type_, "target_id": id, "lang": "en",
            "fields": fields, "published": true});
        run("translation.set", input).await;
    }
}

/// Every path the router knows, as its `Debug` prints them (axum has no
/// other way to list routes), with its parameters filled.
fn routes(app: &Router) -> BTreeSet<String> {
    let text = format!("{app:?}");
    text.split('"')
        .filter(|s| s.starts_with('/'))
        .map(|s| {
            s.split('/')
                .map(|part| if part.starts_with('{') { "x" } else { part })
                .collect::<Vec<_>>()
                .join("/")
        })
        .collect()
}

#[tokio::test]
async fn no_write_on_any_route_changes_a_table() {
    let dir = folder(&["--public-sample"]);
    let site = start(dir.path()).await;
    let mut paths = routes(&site.app);
    for known in [
        "/f/x/x",
        "/b/x/x/hold",
        "/u/sign-in",
        "/a/e",
        "/v1/auth/code",
        "/v1/bot/chat",
    ] {
        assert!(paths.contains(known), "{known} missing: {paths:?}");
    }
    assert!(paths.len() > 100, "{}", paths.len());
    paths.insert("/no/such/path".into());
    paths.insert("/unknown".into());

    settle(&site.state).await;
    let before = rows(&site.state).await;
    let mut refused = 0;
    for path in &paths {
        // What the dashboard is left with; tried below without a session
        // for `/v1`, which refuses it like anything else.
        if path == "/v1/auth/login"
            || path == "/v1/auth/setup"
            || path == "/admin"
            || path.starts_with("/admin/")
            || path.starts_with("/blob/")
        {
            continue;
        }
        for method in [Method::POST, Method::PUT, Method::PATCH, Method::DELETE] {
            let what = format!("{method} {path}");
            let h = [(header::CONTENT_TYPE, FORM)];
            let res = send(&site.app, method, path, &h, LEAD.into()).await;
            if path == "/a/e" {
                assert_eq!(res.status, StatusCode::NO_CONTENT, "{what}");
                assert!(res.body.is_empty(), "{what}");
            } else if path.starts_with("/v1/") {
                assert_eq!(res.status, StatusCode::FORBIDDEN, "{what}");
                assert!(res.body.contains("sample.discarded"), "{what}");
            } else {
                assert_eq!(res.status, StatusCode::OK, "{what}");
                assert!(
                    res.body.contains("data-code=\"sample.discarded\""),
                    "{what}"
                );
            }
            assert_eq!(res.headers[INTAKE_HEADER], INTAKE_DISCARDED, "{what}");
            refused += 1;
        }
    }
    assert!(refused > 400, "{refused}");
    assert_eq!(gained(&before, &rows(&site.state).await), BTreeMap::new());
    assert_eq!(site.sms.count(), 0);
}

#[tokio::test]
async fn shapes_languages_and_the_owner() {
    // No `--demo` marker: the switch alone closes the forms.
    let dir = empty_folder();
    let site = start(dir.path()).await;
    assert!(
        karb_server::sample_site::close_forms(&site.state)
            .await
            .unwrap()
    );
    let app = &site.app;

    // Before any limiter or body read: never 413 or 429.
    let big = "a".repeat(1024 * 1024);
    for _ in 0..40 {
        let res = post(app, "/f/contact/form", &big).await;
        assert_eq!(res.status, StatusCode::OK);
    }

    // A script gets a problem with the sentence.
    let h = [(header::CONTENT_TYPE, JSON)];
    let code = json!({"phone": "09121234567"}).to_string();
    let res = send(app, Method::POST, "/v1/auth/code", &h, code.clone()).await;
    assert_eq!(res.status, StatusCode::FORBIDDEN);
    let body: serde_json::Value = serde_json::from_str(&res.body).unwrap();
    assert_eq!(body["detail"], SENTENCE);

    // The language of the address, or of the page the form was on.
    english_ready(&site.state).await;
    let english = "This is a sample site; your request was not recorded anywhere.";
    let res = post(app, "/en/b/nobat/nobat/hold", "").await;
    assert!(res.body.contains(english), "{}", res.body);
    let h = [
        (header::CONTENT_TYPE, FORM),
        (header::REFERER, "http://127.0.0.1/en/contact"),
    ];
    let res = send(app, Method::POST, "/f/contact/form", &h, LEAD.into()).await;
    assert!(res.body.contains(english), "{}", res.body);

    let res = get(app, "/").await;
    assert_eq!(res.headers[INTAKE_HEADER], INTAKE_DISCARDED);
    assert!(!res.headers.contains_key("x-robots-tag"));

    // The setup link we hand out works, and so does the password after it.
    let h = [(header::CONTENT_TYPE, JSON)];
    let body = json!({"token": "nothing", "password": "a-long-password-1"}).to_string();
    let res = send(app, Method::POST, "/v1/auth/setup", &h, body).await;
    assert!(res.body.contains("auth.link_"), "{}", res.body);
    let cookie = owner_cookie(&site).await;
    let cookie = cookie.as_str();
    let h = [
        (header::COOKIE, cookie),
        (header::CONTENT_TYPE, "text/plain"),
    ];
    let uri = "/v1/storage/small?filename=a.txt";
    let res = send(app, Method::POST, uri, &h, "x".into()).await;
    assert!(res.status.is_success(), "{} {}", res.status, res.body);
    // The visitor's routes stay closed even with a session.
    let h = [(header::COOKIE, cookie), (header::CONTENT_TYPE, JSON)];
    for uri in ["/v1/auth/code", "/v1/auth/code/verify", "/v1/bot/chat"] {
        let res = send(app, Method::POST, uri, &h, code.clone()).await;
        assert!(res.body.contains("sample.discarded"), "{uri}: {}", res.body);
    }
    assert_eq!(site.sms.count(), 0);
}

/// A recipe applied with `flags` to the site in `dir`; what it printed.
fn recipe(dir: &Path, flags: &[&str]) -> String {
    let file = dir.join("recipe.json");
    std::fs::write(&file, r#"{"recipe": 1, "pack": "professional"}"#).unwrap();
    let done = Command::cargo_bin("karb")
        .unwrap()
        .args(["pack", "apply"])
        .args(flags)
        .arg("--config")
        .arg(dir.join("site.toml"))
        .arg("--recipe")
        .arg(file)
        .assert()
        .success();
    String::from_utf8(done.get_output().stdout.clone()).unwrap()
}

/// Whether the site in `dir` says it keeps nothing a visitor sends.
async fn closed(dir: &Path) -> bool {
    let site = start(dir).await;
    let res = get(&site.app, "/").await;
    // The next `karb pack apply` wants the database to itself.
    site.state.pool.close().await;
    res.headers.contains_key(INTAKE_HEADER)
}

#[tokio::test]
async fn a_recipe_takes_the_public_sample_flag() {
    const LINE: &str = "setting public_sample on";
    let dir = empty_folder();
    assert!(!recipe(dir.path(), &[]).contains(LINE));
    assert!(!closed(dir.path()).await);

    let out = recipe(dir.path(), &["--public-sample", "--dry-run"]);
    assert!(out.contains(&format!("+ {LINE}")), "{out}");
    assert!(!closed(dir.path()).await);

    let out = recipe(dir.path(), &["--public-sample"]);
    assert!(out.contains(&format!("+ {LINE}")), "{out}");
    assert!(closed(dir.path()).await);
    let out = recipe(dir.path(), &["--public-sample"]);
    assert!(out.contains(&format!("= {LINE}")), "{out}");
}

/// Stores a value the setting's type refuses.
async fn unreadable(state: &AppState) {
    sqlx::query(
        "INSERT INTO settings (\"group\", value, version) VALUES ('public_sample', '{\"x\":1}', 1)
         ON CONFLICT (\"group\") DO UPDATE SET value = excluded.value",
    )
    .execute(&state.pool)
    .await
    .unwrap();
}

#[tokio::test]
async fn an_unreadable_switch_that_was_never_read_follows_the_sample_marker() {
    for (flags, marked) in [(&["--demo"][..], true), (&[][..], false)] {
        let dir = empty_folder();
        recipe(dir.path(), flags);
        let site = start(dir.path()).await;
        unreadable(&site.state).await;
        let res = post(&site.app, "/f/contact/form", LEAD).await;
        assert_eq!(
            res.headers.contains_key(INTAKE_HEADER),
            marked,
            "{}",
            res.body
        );
        assert_eq!(res.body.contains(SENTENCE), marked, "{}", res.body);
    }
}

#[tokio::test]
async fn an_unreadable_switch_keeps_the_last_value_read() {
    // Against the marker both times: a marked site read open stays open, an
    // unmarked one read closed stays closed.
    for (flags, was_closed) in [(&["--demo"][..], false), (&["--public-sample"][..], true)] {
        let dir = empty_folder();
        recipe(dir.path(), flags);
        let site = start(dir.path()).await;
        for _ in 0..2 {
            let res = get(&site.app, "/").await;
            assert_eq!(res.headers.contains_key(INTAKE_HEADER), was_closed);
            unreadable(&site.state).await;
        }
    }
}
