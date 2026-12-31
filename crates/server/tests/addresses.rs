//! What the server holds about the modules' addresses: the ones for visitors,
//! the ones that may write on a GET or leave the site are listed here (a new
//! one is read before it is added); who is let in, in which order, with which
//! headers; and no address takes another's route.

use axum::{
    Router,
    body::Body,
    http::{HeaderMap, Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::sdk::{Address, Answer, ModuleBuilder, PublicPage, Refuse, Who, async_trait};
use karb_core::sdk::{Method as Asks, Takes};
use karb_core::{
    auth::{Actor, ActorKind, create_user},
    config::Config,
    ctx::Ctx,
    module::Module,
    wallet::{self, PriceList, UnitPrice, WalletCtx},
};
use karb_server::app::{AppState, build_app_with};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicUsize, Ordering};
use tower::ServiceExt;

fn modules() -> Vec<Box<dyn Module>> {
    karb_modules::all()
}

struct T {
    app: Router,
    state: AppState,
    _dir: tempfile::TempDir,
}

async fn send(t: &T, req: Request<Body>) -> (StatusCode, HeaderMap, String) {
    let res = t.app.clone().oneshot(req).await.unwrap();
    let (status, headers) = (res.status(), res.headers().clone());
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, headers, String::from_utf8_lossy(&body).into_owned())
}

async fn call(t: &T, method: Method, uri: &str, cookie: &str) -> (StatusCode, HeaderMap, String) {
    let mut req = Request::builder().method(method).uri(uri);
    if !cookie.is_empty() {
        req = req.header(header::COOKIE, cookie);
    }
    send(t, req.body(Body::empty()).unwrap()).await
}

async fn post(t: &T, uri: &str, cookie: &str, body: Value) -> (StatusCode, HeaderMap, String) {
    let req = Request::post(uri)
        .header(header::COOKIE, cookie)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    send(t, req).await
}

async fn signed_in(t: &T, role: &str) -> String {
    // A run-time password: no secret literal in the source.
    let password = format!("{:x}{:x}", rand::random::<u64>(), rand::random::<u64>());
    create_user(&t.state.pool, role, &password, role)
        .await
        .unwrap();
    let body = json!({"username": role, "password": password});
    let (status, headers, _) = post(t, "/v1/auth/login", "", body).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let cookie = headers[header::SET_COOKIE].to_str().unwrap();
    cookie.split(';').next().unwrap().to_owned()
}

/// A site; with `sold`, one where the module `crm` is paid for by time.
async fn site(sold: bool) -> T {
    let dir = tempfile::tempdir().unwrap();
    if sold {
        let pool = karb_core::db::open(dir.path()).await.unwrap();
        let ctx = Ctx::system(Actor::system());
        let list = PriceList {
            units: vec![UnitPrice {
                capability: "feature:module:crm".into(),
                unit: "30d".into(),
                rial_per_unit: 700,
            }],
            ..PriceList::default()
        };
        wallet::set_prices(&WalletCtx::new(&pool, &ctx), &list)
            .await
            .unwrap();
        pool.close().await;
    }
    let (app, state) = build_app_with(Config::minimal(dir.path()), modules(), Default::default())
        .await
        .unwrap();
    T {
        app,
        state,
        _dir: dir,
    }
}

async fn job(t: &T, right: &str, name: &str, input: Value) {
    let ctx = Ctx::system(Actor::job(&[right]));
    t.state.commands.run(&ctx, name, input).await.unwrap();
}

async fn command(t: &T, cookie: &str, name: &str, input: Value) -> (StatusCode, Value) {
    let (status, _, body) = post(t, &format!("/v1/commands/{name}"), cookie, input).await;
    (status, serde_json::from_str(&body).unwrap_or(Value::Null))
}

/// A business, its deal and a draft offer for it: the offer's id.
async fn draft(t: &T, cookie: &str) -> i64 {
    let make = async |type_: &str, data: Value| {
        let uri = format!("/v1/entities/{type_}");
        let (status, _, body) = post(t, &uri, cookie, json!({ "data": data })).await;
        assert!(status.is_success(), "{type_}: {status} {body}");
        serde_json::from_str::<Value>(&body).unwrap()["id"].clone()
    };
    let business = make(
        "crm_business",
        json!({"name": "آرایشگاه نمونهٔ خیالی", "category": "salon", "phone": "07100000000"}),
    )
    .await;
    let deal = make(
        "crm_opportunity",
        json!({"business": business, "title": "سایت نمونه", "stage": "responded"}),
    )
    .await;
    let input = json!({"opportunity": deal, "what_we_do": "یک سایت خیالی", "included": "صفحهٔ نمونه",
                       "not_included": "عکاسی", "price_rial": 1000, "payment_terms": "نقدی",
                       "valid_days": 14});
    let (status, out) = command(t, cookie, "crm.offer.save", input).await;
    assert_eq!(status, StatusCode::OK, "{out}");
    out["id"].as_i64().unwrap()
}

fn assert_private(headers: &HeaderMap, what: &str) {
    assert_eq!(headers[header::CACHE_CONTROL], "no-store", "{what}");
    assert_eq!(headers[header::REFERRER_POLICY], "no-referrer", "{what}");
    assert_eq!(headers["x-robots-tag"], "noindex", "{what}");
}

#[tokio::test]
async fn visitors_writing_on_a_get_and_leaving_the_site_are_listed() {
    let t = site(false).await;
    let all = t.state.modules.addresses();
    let visitors: Vec<(&str, &str)> = all
        .iter()
        .filter_map(|(_, a)| match a.who {
            Who::Visitor(right) => Some((a.path, right)),
            Who::Person(_) | Who::Anyone => None,
        })
        .collect();
    assert_eq!(visitors, [("/d/{tag}", "crm:demo_open")]);
    // Anyone's addresses are the pages, which `h0_safety` lists one by one.
    let anyone = all.iter().filter(|(_, a)| a.who == Who::Anyone);
    assert!(anyone.clone().all(|(_, a)| a.page.is_some()));
    assert_eq!(anyone.count(), t.state.modules.public_pages().len());
    let writes: Vec<(&str, &[&str])> = all
        .iter()
        .filter(|(_, a)| !a.writes_on_get().is_empty())
        .map(|(_, a)| (a.path, a.writes_on_get()))
        .collect();
    let demo: &[&str] = &["crm.demo_link.open"];
    assert_eq!(writes, [("/d/{tag}", demo)]);
    let leaves: Vec<&str> = all
        .iter()
        .filter(|(_, a)| a.leaves_site)
        .map(|(_, a)| a.path)
        .collect();
    assert_eq!(leaves, ["/d/{tag}"]);
}

#[tokio::test]
async fn signed_in_then_module_on_then_right_and_every_answer_private() {
    let t = site(false).await;
    let admin = signed_in(&t, "admin").await;
    let writer = signed_in(&t, "writer").await;
    let id = draft(&t, &admin).await;
    let uri = format!("/v1/offers/{id}/preview");
    let asked = async |method: Method, uri: &str, cookie: &str, want: StatusCode| {
        let (status, headers, body) = call(&t, method.clone(), uri, cookie).await;
        assert_eq!(status, want, "{method} {uri}");
        assert_private(&headers, &format!("{method} {uri} {status}"));
        body
    };
    asked(Method::GET, &uri, "", StatusCode::UNAUTHORIZED).await;
    asked(Method::GET, &uri, &writer, StatusCode::FORBIDDEN).await;
    asked(Method::GET, &uri, &admin, StatusCode::OK).await;
    let head = asked(Method::HEAD, &uri, &admin, StatusCode::OK).await;
    assert!(head.is_empty());
    asked(Method::HEAD, &uri, "", StatusCode::UNAUTHORIZED).await;
    let bad = "/v1/offers/abc/preview";
    asked(Method::GET, bad, "", StatusCode::UNAUTHORIZED).await;
    asked(Method::GET, bad, &writer, StatusCode::FORBIDDEN).await;
    asked(Method::GET, bad, &admin, StatusCode::NOT_FOUND).await;
    asked(Method::POST, &uri, &admin, StatusCode::METHOD_NOT_ALLOWED).await;
    asked(
        Method::POST,
        "/d/000000000000",
        "",
        StatusCode::METHOD_NOT_ALLOWED,
    )
    .await;
    let off = json!({"module": "crm", "enabled": false});
    let (status, out) = command(&t, &admin, "modules.set_enabled", off).await;
    assert_eq!(status, StatusCode::OK, "{out}");
    asked(Method::GET, &uri, "", StatusCode::UNAUTHORIZED).await;
    asked(Method::GET, &uri, &writer, StatusCode::NOT_FOUND).await;
    asked(Method::GET, &uri, &admin, StatusCode::NOT_FOUND).await;
    asked(Method::GET, "/d/000000000000", "", StatusCode::NOT_FOUND).await;
}

#[tokio::test]
async fn after_the_subscription_ends_the_address_is_gone_and_the_command_still_reads() {
    let t = site(true).await;
    let admin = signed_in(&t, "admin").await;
    let feature = json!({"feature": "module:crm"});
    job(&t, "entitlement:grant", "entitlement.grant", feature).await;
    let id = draft(&t, &admin).await;
    let uri = format!("/v1/offers/{id}/preview");
    assert_eq!(call(&t, Method::GET, &uri, &admin).await.0, StatusCode::OK);
    // The end has passed.
    sqlx::query(
        "UPDATE site_entitlement SET starts_at = '2020-01-01T00:00:00.000Z',
         expires_at = '2020-02-01T00:00:00.000Z'",
    )
    .execute(&t.state.pool)
    .await
    .unwrap();
    job(&t, "entitlement:system", "entitlement.expire", json!({})).await;
    let (status, headers, _) = call(&t, Method::GET, &uri, &admin).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_private(&headers, "ended");
    let (status, out) = command(&t, &admin, "crm.offer.preview", json!({ "id": id })).await;
    assert_eq!(status, StatusCode::OK, "{out}");
}

/// A percent-encoded id and tag are read as they always were.
#[tokio::test]
async fn an_encoded_id_and_tag_are_decoded_and_bad_bytes_refused() {
    let t = site(false).await;
    let admin = signed_in(&t, "admin").await;
    let id = draft(&t, &admin).await;
    let encoded: String = id
        .to_string()
        .bytes()
        .map(|b| format!("%{b:02X}"))
        .collect();
    let uri = format!("/v1/offers/{encoded}/preview");
    assert_eq!(call(&t, Method::GET, &uri, &admin).await.0, StatusCode::OK);
    let tag = demo_link(&t).await;
    let encoded: String = tag.bytes().map(|b| format!("%{b:02x}")).collect();
    let (status, headers, _) = call(&t, Method::GET, &format!("/d/{encoded}"), "").await;
    assert_eq!(status, StatusCode::FOUND);
    assert_eq!(headers[header::LOCATION], "https://sample.example/preview");
    for uri in ["/d/%FF", "/v1/offers/%FF/preview"] {
        let (status, headers, _) = call(&t, Method::GET, uri, &admin).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{uri}");
        assert_private(&headers, uri);
    }
}

/// The tracking link of a fresh deal: its tag.
async fn demo_link(t: &T) -> String {
    let owner = Ctx::system(Actor {
        sub: "owner-1".into(),
        username: "owner".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Human,
    });
    let run =
        async |name: &str, input: Value| t.state.commands.run(&owner, name, input).await.unwrap();
    let data = json!({"name": "کلینیک نمونه", "city": "شیراز"});
    let business = run("crm_business.create", json!({ "data": data })).await["id"].clone();
    let data = json!({"business": business, "title": "سایت"});
    let deal = run("crm_opportunity.create", json!({ "data": data })).await["id"].clone();
    let input = json!({"opportunity": deal, "demo_url": "https://sample.example/preview"});
    let out = run("crm.opportunity.attach_demo", input).await;
    out["tag"].as_str().unwrap().to_owned()
}

/// How often the handler of [`Probe`] ran.
static RAN: AtomicUsize = AtomicUsize::new(0);

/// A person's address under `/v1/` that counts its runs and asks to leave the
/// site without saying that it may.
struct Probe;

#[async_trait]
impl Address for Probe {
    fn path(&self) -> &'static str {
        "/v1/probe"
    }
    fn who(&self) -> Who {
        Who::Person(&["crm_opportunity:read"])
    }
    async fn answer(&self, _: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        RAN.fetch_add(1, Ordering::SeqCst);
        Ok(Answer::Leave("https://elsewhere.example/".to_owned()))
    }
}

/// A person's address the first time it is asked who may call, a visitor's
/// afterwards.
struct Turns(AtomicUsize);

#[async_trait]
impl Address for Turns {
    fn path(&self) -> &'static str {
        "/v1/turns"
    }
    fn who(&self) -> Who {
        match self.0.fetch_add(1, Ordering::SeqCst) {
            0 => Who::Person(&["crm_opportunity:read"]),
            _ => Who::Visitor("probe:see"),
        }
    }
    async fn answer(&self, _: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        Err(Refuse::NotFound)
    }
}

struct Probes;

impl Module for Probes {
    fn manifest(&self) -> &'static str {
        "id = \"probe\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.address(Probe);
        m.address(Turns(AtomicUsize::new(0)));
    }
}

async fn probed() -> T {
    let dir = tempfile::tempdir().unwrap();
    let mut all = modules();
    all.push(Box::new(Probes));
    let (app, state) = build_app_with(Config::minimal(dir.path()), all, Default::default())
        .await
        .unwrap();
    T {
        app,
        state,
        _dir: dir,
    }
}

#[tokio::test]
async fn no_handler_runs_before_the_checks_and_none_leaves_unasked() {
    let t = probed().await;
    let admin = signed_in(&t, "admin").await;
    let writer = signed_in(&t, "writer").await;
    let get = async |cookie: &str| call(&t, Method::GET, "/v1/probe", cookie).await;
    assert_eq!(get("").await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(get(&writer).await.0, StatusCode::FORBIDDEN);
    assert_eq!(RAN.load(Ordering::SeqCst), 0);
    let (status, headers, _) = get(&admin).await;
    assert_eq!(RAN.load(Ordering::SeqCst), 1);
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(headers.get(header::LOCATION).is_none());
    let off = json!({"module": "probe", "enabled": false});
    let (status, out) = command(&t, &admin, "modules.set_enabled", off).await;
    assert_eq!(status, StatusCode::OK, "{out}");
    assert_eq!(get(&admin).await.0, StatusCode::NOT_FOUND);
    assert_eq!(RAN.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn an_address_is_asked_who_may_call_once() {
    let t = probed().await;
    for _ in 0..2 {
        let (status, _, _) = call(&t, Method::GET, "/v1/turns", "").await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }
}

#[tokio::test]
async fn an_address_of_the_api_asks_for_the_same_origin() {
    let t = probed().await;
    let admin = signed_in(&t, "admin").await;
    for (path, origin, want) in [
        ("/v1/probe", "https://evil.example", StatusCode::FORBIDDEN),
        (
            "/v1/offers/1/preview",
            "https://evil.example",
            StatusCode::FORBIDDEN,
        ),
        (
            "/v1/probe",
            "http://here.example",
            StatusCode::METHOD_NOT_ALLOWED,
        ),
    ] {
        let req = Request::post(path)
            .header(header::COOKIE, &admin)
            .header(header::HOST, "here.example")
            .header(header::ORIGIN, origin)
            .body(Body::empty())
            .unwrap();
        assert_eq!(send(&t, req).await.0, want, "{path} from {origin}");
    }
}

/// A page that says whether it was asked for only to show a preview.
struct Seen;

static SEEN: PublicPage = PublicPage {
    path: "/seen/{key}",
    load: |_, _| Box::pin(async { Ok(json!({})) }),
    template: "seen/page.html",
    intake: Some("seen_ask"),
};

#[derive(serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
struct Ask {
    name: String,
}

impl karb_core::sdk::Entity for Ask {
    const TYPE: &'static str = "seen_ask";
    const LABEL: &'static str = "x";
    const LABEL_PLURAL: &'static str = "x";
    const TITLE_FIELD: &'static str = "name";
    const INTAKE_FIELDS: &'static [&'static str] = &["name"];
}

#[async_trait]
impl Address for Seen {
    fn path(&self) -> &'static str {
        SEEN.path
    }
    fn who(&self) -> Who {
        Who::Anyone
    }
    fn page(&self) -> Option<&PublicPage> {
        Some(&SEEN)
    }
    fn private(&self) -> bool {
        true
    }
    async fn answer(&self, req: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        ASKED_BY_HEAD.fetch_add(usize::from(req.head), Ordering::SeqCst);
        Ok(Answer::Published {
            template: SEEN.template,
            data: json!({"preview": req.link_preview()}),
        })
    }
}

impl Module for Seen {
    fn manifest(&self) -> &'static str {
        "id = \"seen\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Ask>();
        m.address(Seen);
        m.templates(&[(
            "seen/page.html",
            "asked-by-{% if data.preview %}robot{% else %}person{% endif %}",
        )]);
    }
}

/// How often [`Seen`] was asked by a HEAD.
static ASKED_BY_HEAD: AtomicUsize = AtomicUsize::new(0);

/// The page's answer hears the request's own agent and method, and a page
/// that says it is private is answered as private.
#[tokio::test]
async fn a_page_is_told_who_asks() {
    let dir = tempfile::tempdir().unwrap();
    let mut all = modules();
    all.push(Box::new(Seen));
    let (app, state) = build_app_with(Config::minimal(dir.path()), all, Default::default())
        .await
        .unwrap();
    let t = T {
        app,
        state,
        _dir: dir,
    };
    for (agent, by) in [
        ("Mozilla/5.0 (Android 14) Firefox/130.0", "person"),
        ("TelegramBot (like TwitterBot)", "robot"),
    ] {
        let req = Request::get("/seen/k3y")
            .header(header::USER_AGENT, agent)
            .body(Body::empty())
            .unwrap();
        let (status, headers, body) = send(&t, req).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_private(&headers, agent);
        let want = format!("asked-by-{by}");
        assert!(body.contains(&want), "{agent}: {body}");
    }
    // A refused send draws the page again: it too is told who asks.
    let req = Request::post("/seen/k3y")
        .header(header::USER_AGENT, "TelegramBot (like TwitterBot)")
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from(""))
        .unwrap();
    let (status, _, body) = send(&t, req).await;
    assert!(body.contains("asked-by-robot"), "{status}: {body}");
    assert_eq!(ASKED_BY_HEAD.load(Ordering::SeqCst), 0);
    let (status, _, _) = call(&t, Method::HEAD, "/seen/k3y", "").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(ASKED_BY_HEAD.load(Ordering::SeqCst), 1);
}

/// A key in a private address is kept by no table: not by the server's count,
/// not by what the browser reports, not by a click on a link to it.
#[tokio::test]
async fn a_private_address_is_counted_by_its_pattern() {
    const KEY: &str = "k3y9f1c07a5e2b84d6a1";
    let dir = tempfile::tempdir().unwrap();
    let mut all = modules();
    all.push(Box::new(Seen));
    let (app, state) = build_app_with(Config::minimal(dir.path()), all, Default::default())
        .await
        .unwrap();
    let t = T {
        app,
        state,
        _dir: dir,
    };
    let browser = "Mozilla/5.0 (Android 14) Firefox/130.0";
    let req = Request::get(format!("/seen/{KEY}"))
        .header(header::USER_AGENT, browser)
        .body(Body::empty())
        .unwrap();
    assert_eq!(send(&t, req).await.0, StatusCode::OK);
    for (page, link) in [
        (format!("/seen/{KEY}"), "/".to_owned()),
        ("/".to_owned(), format!("/seen/{KEY}")),
    ] {
        let beacon = json!({"p": page, "s": 3, "f": 1, "w": 400, "c": [["l", link]]});
        let req = Request::post("/a/e")
            .header(header::USER_AGENT, browser)
            .header(header::HOST, "here.example")
            .header(header::ORIGIN, "http://here.example")
            .body(Body::from(beacon.to_string()))
            .unwrap();
        assert_eq!(send(&t, req).await.0, StatusCode::NO_CONTENT);
    }
    let (pool, now) = (&t.state.pool, t.state.clock.now());
    t.state.analytics.flush(pool).await.unwrap();
    t.state.bazdid.flush(pool, now).await.unwrap();
    let sql = "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'";
    let tables: Vec<String> = sqlx::query_scalar(sql).fetch_all(pool).await.unwrap();
    let mut counted = 0;
    for table in tables {
        let columns = format!("SELECT name FROM pragma_table_info('{table}')");
        let columns: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(columns))
            .fetch_all(pool)
            .await
            .unwrap();
        for column in columns {
            let cells = format!("SELECT CAST(\"{column}\" AS BLOB) FROM \"{table}\"");
            let cells: Vec<Option<Vec<u8>>> = sqlx::query_scalar(sqlx::AssertSqlSafe(cells))
                .fetch_all(pool)
                .await
                .unwrap();
            for cell in cells.into_iter().flatten() {
                let cell = String::from_utf8_lossy(&cell);
                assert!(!cell.contains(KEY), "{table}.{column}: {cell}");
                counted += usize::from(cell.contains("/seen/{key}"));
            }
        }
    }
    assert!(counted > 0, "the private address was counted nowhere");
}

/// Data for a person, and every way of refusing it.
struct Gives;

struct Mine;

#[async_trait]
impl Address for Mine {
    fn path(&self) -> &'static str {
        "/v1/gives/{as}"
    }
    fn who(&self) -> Who {
        Who::Person(&["gives:see"])
    }
    async fn answer(&self, req: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        let body = json!({"n": 42});
        match req.param("as") {
            "made" => Ok(Answer::Data { status: 201, body }),
            "empty" => Ok(Answer::Data { status: 204, body }),
            "reset" => Ok(Answer::Data { status: 205, body }),
            "wrong" => Ok(Answer::Data { status: 404, body }),
            "gone" => Err(Refuse::NotFound),
            "full" => Err(Refuse::Full(std::time::Duration::from_millis(2500))),
            "broken" => Err(Refuse::Failed("inside words".into())),
            _ => Ok(Answer::Data { status: 200, body }),
        }
    }
}

impl Module for Gives {
    fn manifest(&self) -> &'static str {
        "id = \"gives\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.address(Mine);
    }
}

#[tokio::test]
async fn a_persons_data_is_given_and_never_kept() {
    let dir = tempfile::tempdir().unwrap();
    let mut all = modules();
    all.push(Box::new(Gives));
    let (app, state) = build_app_with(Config::minimal(dir.path()), all, Default::default())
        .await
        .unwrap();
    let t = T {
        app,
        state,
        _dir: dir,
    };
    let (status, _, _) = call(&t, Method::GET, "/v1/gives/mine", "").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let admin = signed_in(&t, "admin").await;
    for (asked, want, holds) in [
        ("mine", 200, "\"n\":42"),
        ("made", 201, "\"n\":42"),
        ("wrong", 500, "\"code\":\"internal\""),
        ("gone", 404, "\"code\":\"not_found\""),
        ("full", 429, "\"code\":\"rate_limited\""),
        ("broken", 500, "\"code\":\"internal\""),
    ] {
        let uri = format!("/v1/gives/{asked}");
        let (status, headers, body) = call(&t, Method::GET, &uri, &admin).await;
        assert_eq!(status.as_u16(), want, "{asked}: {body}");
        assert!(body.contains(holds), "{asked}: {body}");
        assert!(!body.contains("inside words"), "{body}");
        if status.is_success() {
            assert_eq!(headers[header::CACHE_CONTROL], "no-store", "{asked}");
        }
        if asked == "full" {
            assert_eq!(headers[header::RETRY_AFTER], "3");
        }
    }
}

/// What was sent comes back; a POST may write.
struct Sends;

#[derive(serde::Deserialize)]
struct Sent {
    n: u32,
}

/// `(path, method, takes, who)`: each is one address.
struct Sending(&'static str, Asks, Takes, Who);

#[async_trait]
impl Address for Sending {
    fn path(&self) -> &'static str {
        self.0
    }
    fn who(&self) -> Who {
        self.3
    }
    fn method(&self) -> Asks {
        self.1
    }
    fn takes(&self) -> Takes {
        self.2
    }
    async fn answer(&self, req: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        let n = match self.2 {
            Takes::Nothing => 0,
            _ => req.body::<Sent>()?.n,
        };
        // A command that writes: a POST runs it, a GET does not.
        let input = json!({"module": "sends", "enabled": true});
        let wrote = req.run("modules.set_enabled", input).await.is_ok();
        Ok(Answer::Data {
            status: 200,
            body: json!({"n": n, "wrote": wrote}),
        })
    }
}

const PERSON: Who = Who::Person(&["sends:do"]);

impl Module for Sends {
    fn manifest(&self) -> &'static str {
        "id = \"sends\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        let json = Takes::Json(64);
        m.address(Sending("/v1/sends", Asks::Get, Takes::Nothing, PERSON));
        m.address(Sending("/v1/sends", Asks::Post, json, PERSON));
        m.address(Sending("/sends/form", Asks::Post, Takes::Form(64), PERSON));
    }
}

#[tokio::test]
async fn a_post_is_read_within_its_size_after_the_right_is_judged() {
    let dir = tempfile::tempdir().unwrap();
    let mut all = modules();
    all.push(Box::new(Sends));
    let (app, state) = build_app_with(Config::minimal(dir.path()), all, Default::default())
        .await
        .unwrap();
    let t = T {
        app,
        state,
        _dir: dir,
    };
    let admin = signed_in(&t, "admin").await;
    let long = format!("{{\"n\":1,\"x\":\"{}\"}}", "a".repeat(100));
    let (json, form) = ("application/json", "application/x-www-form-urlencoded");
    let ask = |uri: &'static str, cookie: &str, kind: &str, origin: &str, body: &str| {
        let req = Request::post(uri)
            .header(header::COOKIE, cookie)
            .header(header::CONTENT_TYPE, kind)
            .header(header::HOST, "here.example")
            .header(header::ORIGIN, origin)
            .body(Body::from(body.to_owned()))
            .unwrap();
        send(&t, req)
    };
    let here = "http://here.example";
    let away = "https://evil.example";
    let (one, five) = ("{\"n\":1}", "{\"n\":5}");
    for (uri, cookie, kind, origin, body, want, holds) in [
        ("/v1/sends", "", json, here, long.as_str(), 401, ""),
        ("/v1/sends", &admin, json, away, one, 403, "cross_origin"),
        (
            "/sends/form",
            &admin,
            form,
            away,
            "n=1",
            403,
            "cross_origin",
        ),
        ("/v1/sends", &admin, form, here, "n=1", 415, ""),
        ("/v1/sends", &admin, json, here, long.as_str(), 413, ""),
        (
            "/v1/sends",
            &admin,
            json,
            here,
            "{\"n\":\"x\"}",
            422,
            "validation",
        ),
        ("/sends/form", &admin, form, here, "n=x", 422, "validation"),
        (
            "/v1/sends",
            &admin,
            json,
            here,
            five,
            200,
            "\"n\":5,\"wrote\":true",
        ),
        (
            "/sends/form",
            &admin,
            form,
            here,
            "n=7",
            200,
            "\"n\":7,\"wrote\":true",
        ),
    ] {
        let (status, _, got) = ask(uri, cookie, kind, origin, body).await;
        assert_eq!(status.as_u16(), want, "{uri} {body}: {got}");
        assert!(got.contains(holds), "{uri} {body}: {got}");
    }
    // The GET beside it, on the same path, writes nothing.
    let (status, _, got) = call(&t, Method::GET, "/v1/sends", &admin).await;
    assert_eq!(status, StatusCode::OK, "{got}");
    assert!(got.contains("\"wrote\":false"), "{got}");
}

#[tokio::test]
async fn a_status_without_a_body_is_answered_alone() {
    let dir = tempfile::tempdir().unwrap();
    let mut all = modules();
    all.push(Box::new(Gives));
    let (app, state) = build_app_with(Config::minimal(dir.path()), all, Default::default())
        .await
        .unwrap();
    let t = T {
        app,
        state,
        _dir: dir,
    };
    let admin = signed_in(&t, "admin").await;
    for (asked, want) in [("empty", 204), ("reset", 205)] {
        let uri = format!("/v1/gives/{asked}");
        let (status, headers, body) = call(&t, Method::GET, &uri, &admin).await;
        assert_eq!((status.as_u16(), body.as_str()), (want, ""), "{asked}");
        assert!(!headers.contains_key(header::CONTENT_TYPE), "{headers:?}");
        let length = headers.get(header::CONTENT_LENGTH);
        assert!(length.is_none_or(|l| l == "0"), "{headers:?}");
        assert_eq!(headers[header::CACHE_CONTROL], "no-store", "{asked}");
    }
}

/// An address that says it takes data, or is asked otherwise than by GET.
struct Unbuilt(Asks, Takes, Who);

#[async_trait]
impl Address for Unbuilt {
    fn path(&self) -> &'static str {
        "/v1/unbuilt"
    }
    fn who(&self) -> Who {
        self.2
    }
    fn method(&self) -> Asks {
        self.0
    }
    fn takes(&self) -> Takes {
        self.1
    }
    async fn answer(&self, _: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        Err(Refuse::NotFound)
    }
}

impl Module for Unbuilt {
    fn manifest(&self) -> &'static str {
        "id = \"unbuilt\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.address(Unbuilt(self.0, self.1, self.2));
    }
}

/// Why the start of a site with this one address is refused.
async fn refusal(method: Asks, takes: Takes, who: Who) -> String {
    let dir = tempfile::tempdir().unwrap();
    let mut all = modules();
    all.push(Box::new(Unbuilt(method, takes, who)));
    let built = build_app_with(Config::minimal(dir.path()), all, Default::default()).await;
    built.map(drop).unwrap_err().to_string()
}

#[tokio::test]
async fn an_address_saying_what_is_not_built_stops_the_start() {
    let person = Who::Person(&["unbuilt:do"]);
    for (method, takes) in [(Asks::Put, Takes::Json(8)), (Asks::Delete, Takes::Nothing)] {
        let refused = refusal(method, takes, person).await;
        assert!(refused.contains("not built yet"), "{method:?}: {refused}");
    }
}

#[tokio::test]
async fn a_body_from_anyone_or_on_a_get_stops_the_start() {
    let person = Who::Person(&["unbuilt:do"]);
    for (method, takes, who, why) in [
        (Asks::Post, Takes::Json(8), Who::Anyone, "for anyone"),
        (Asks::Get, Takes::Json(8), person, "takes no body"),
        (Asks::Get, Takes::Form(8), person, "takes no body"),
        (Asks::Get, Takes::File(8), person, "takes no body"),
        (Asks::Post, Takes::File(8), Who::Anyone, "for anyone"),
    ] {
        let refused = refusal(method, takes, who).await;
        assert!(refused.contains(why), "{method:?} {takes:?}: {refused}");
    }
}

/// Under /v1/ a module that is off answers as JSON too.
#[tokio::test]
async fn a_module_that_is_off_refuses_its_data_in_json() {
    let dir = tempfile::tempdir().unwrap();
    let mut all = modules();
    all.push(Box::new(Gives));
    let (app, state) = build_app_with(Config::minimal(dir.path()), all, Default::default())
        .await
        .unwrap();
    let t = T {
        app,
        state,
        _dir: dir,
    };
    let admin = signed_in(&t, "admin").await;
    let off = json!({"module": "gives", "enabled": false});
    let (status, out) = command(&t, &admin, "modules.set_enabled", off).await;
    assert_eq!(status, StatusCode::OK, "{out}");
    let (status, _, body) = call(&t, Method::GET, "/v1/gives/mine", &admin).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(body.contains("\"code\":\"not_found\""), "{body}");
}

/// A page whose answer leads on to what it is asked to.
struct Onward;

static ONWARD: PublicPage = PublicPage {
    path: "/onward",
    load: |_, asked| Box::pin(async move { Ok(json!({"see_other": asked.query.get("to")})) }),
    template: "onward/page.html",
    intake: None,
};

impl Module for Onward {
    fn manifest(&self) -> &'static str {
        "id = \"onward\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.address(ONWARD);
        m.templates(&[("onward/page.html", "stayed")]);
    }
}

#[tokio::test]
async fn a_page_leads_on_only_within_its_own_site() {
    let dir = tempfile::tempdir().unwrap();
    let mut all = modules();
    all.push(Box::new(Onward));
    let (app, state) = build_app_with(Config::minimal(dir.path()), all, Default::default())
        .await
        .unwrap();
    let t = T {
        app,
        state,
        _dir: dir,
    };
    let (status, headers, _) = call(&t, Method::GET, "/onward?to=%2Fthere", "").await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    assert_eq!(headers[header::LOCATION], "/there");
    for elsewhere in [
        "%2F%2Fevil.example",
        "%2F%5Cevil.example",
        "%5C%5Cevil.example",
        "https%3A%2F%2Fevil.example",
        "javascript%3Aalert(1)",
        "evil.example",
        "%2F%09%2Fevil.example",
        "%2F%0A%2Fevil.example",
    ] {
        let uri = format!("/onward?to={elsewhere}");
        let (status, headers, body) = call(&t, Method::GET, &uri, "").await;
        assert!(!headers.contains_key(header::LOCATION), "{elsewhere}");
        assert_eq!(
            (status, body.as_str()),
            (StatusCode::OK, "stayed"),
            "{elsewhere}"
        );
    }
}

/// Gives a file or a text, by the last part of its path: `.0` is the path,
/// `.1` who may call.
struct Hands(&'static str, Who);

#[async_trait]
impl Address for Hands {
    fn path(&self) -> &'static str {
        self.0
    }
    fn who(&self) -> Who {
        self.1
    }
    async fn answer(&self, req: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        let file = |name: &str, content_type: &str| Answer::File {
            name: name.into(),
            content_type: content_type.into(),
            bytes: b"<b>1</b>".to_vec(),
        };
        let text = |content_type| Answer::Text {
            content_type,
            body: "سلام".into(),
        };
        Ok(match req.param("as") {
            "csv" => file("گزارش.csv", "text/csv"),
            "page" => file("../a\"\r\nx: y.html", "Text/HTML; charset=utf-8"),
            "plain" => text("text/plain"),
            "map" => text("application/xml"),
            "feed" => text("application/rss+xml"),
            _ => text("text/html"),
        })
    }
}

struct HandsOut;

impl Module for HandsOut {
    fn manifest(&self) -> &'static str {
        "id = \"hands\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.address(Hands("/v1/hands/{as}", Who::Person(&["*:*"])));
        m.address(Hands("/hands/{as}", Who::Visitor("hands:see")));
    }
}

#[tokio::test]
async fn a_file_is_a_download_and_a_text_is_of_a_known_type() {
    let dir = tempfile::tempdir().unwrap();
    let mut all = modules();
    all.push(Box::new(HandsOut));
    let (app, state) = build_app_with(Config::minimal(dir.path()), all, Default::default())
        .await
        .unwrap();
    let t = T {
        app,
        state,
        _dir: dir,
    };
    let (status, _, _) = call(&t, Method::GET, "/v1/hands/csv", "").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let admin = signed_in(&t, "admin").await;
    for (asked, sent_as, holds) in [
        ("csv", "text/csv", "<b>1</b>"),
        // Never handed to the browser as a page of the site.
        ("page", "application/octet-stream", "<b>1</b>"),
        ("plain", "text/plain; charset=utf-8", "سلام"),
        ("map", "application/xml; charset=utf-8", "سلام"),
        ("feed", "application/rss+xml; charset=utf-8", "سلام"),
    ] {
        for (uri, cookie, person) in [
            (format!("/v1/hands/{asked}"), admin.as_str(), true),
            (format!("/hands/{asked}"), "", false),
        ] {
            let (status, headers, body) = call(&t, Method::GET, &uri, cookie).await;
            assert_eq!(status, StatusCode::OK, "{uri}: {body}");
            assert_eq!(body, holds, "{uri}");
            assert_eq!(headers[header::CONTENT_TYPE], sent_as, "{uri}");
            assert_eq!(headers[header::X_CONTENT_TYPE_OPTIONS], "nosniff", "{uri}");
            assert_eq!(
                headers[header::CONTENT_SECURITY_POLICY],
                "default-src 'none'; sandbox",
                "{uri}"
            );
            let kept = headers.get(header::CACHE_CONTROL);
            assert_eq!(kept.is_some_and(|v| v == "no-store"), person, "{uri}");
            let named = headers.get(header::CONTENT_DISPOSITION);
            let named = named.map(|v| v.to_str().unwrap());
            match asked {
                "csv" => assert_eq!(
                    named,
                    Some(
                        "attachment; filename=\"_____.csv\"; \
                         filename*=UTF-8''%DA%AF%D8%B2%D8%A7%D8%B1%D8%B4.csv"
                    )
                ),
                "page" => {
                    assert!(named.unwrap().starts_with("attachment; "), "{named:?}");
                    assert!(!named.unwrap().contains(".."), "{named:?}");
                    assert!(!headers.contains_key("x"), "{uri}");
                }
                _ => assert_eq!(named, None, "{uri}"),
            }
        }
    }
    let (status, _, body) = call(&t, Method::GET, "/hands/other", "").await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(!body.contains("سلام"), "{body}");
}

/// Takes a file of up to `.1` bytes at `.0` and hands it back under the name
/// the query gives.
struct Keeps(&'static str, usize);

#[async_trait]
impl Address for Keeps {
    fn path(&self) -> &'static str {
        self.0
    }
    fn who(&self) -> Who {
        PERSON
    }
    fn method(&self) -> Asks {
        Asks::Post
    }
    fn takes(&self) -> Takes {
        Takes::File(self.1)
    }
    async fn answer(&self, req: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        let (content_type, bytes) = req.file()?;
        Ok(Answer::File {
            name: req.query.get("filename").cloned().unwrap_or_default(),
            content_type: content_type.into(),
            bytes: bytes.to_vec(),
        })
    }
}

struct Keeper;

impl Module for Keeper {
    fn manifest(&self) -> &'static str {
        "id = \"keeper\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.address(Keeps("/v1/keeps", 8));
        m.address(Keeps("/v1/keeps/large", 4 << 20));
    }
}

#[tokio::test]
async fn one_file_is_taken_within_its_size_with_its_type_and_name() {
    let dir = tempfile::tempdir().unwrap();
    let mut all = modules();
    all.push(Box::new(Keeper));
    let (app, state) = build_app_with(Config::minimal(dir.path()), all, Default::default())
        .await
        .unwrap();
    let t = T {
        app,
        state,
        _dir: dir,
    };
    let admin = signed_in(&t, "admin").await;
    let put = async |uri: &str, cookie: &str, site: &str, kind: Option<&str>, body: Vec<u8>| {
        let mut req = Request::post(uri)
            .header(header::COOKIE, cookie)
            .header("sec-fetch-site", site);
        if let Some(kind) = kind {
            req = req.header(header::CONTENT_TYPE, kind);
        }
        send(&t, req.body(Body::from(body)).unwrap()).await
    };
    let (own, png) = ("same-origin", Some("image/png"));
    let named = "/v1/keeps?filename=a.png";

    let (status, headers, body) = put(named, &admin, own, png, b"12345678".to_vec()).await;
    assert_eq!((status, body.as_str()), (StatusCode::OK, "12345678"));
    assert_eq!(headers[header::CONTENT_TYPE], "image/png");
    assert_eq!(
        headers[header::CONTENT_DISPOSITION],
        "attachment; filename=\"a.png\"; filename*=UTF-8''a.png"
    );
    // A caller who names no type or name still sends a file.
    let (status, headers, _) = put("/v1/keeps", &admin, own, None, b"1".to_vec()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers[header::CONTENT_TYPE], "application/octet-stream");

    let (status, _, _) = put(named, &admin, own, png, b"123456789".to_vec()).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    // Too large as well, but who may not call has no body read.
    let (status, _, _) = put(named, "", own, png, b"123456789".to_vec()).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _, _) = put(named, &admin, "cross-site", png, b"1".to_vec()).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // The address's own limit counts, not the server's usual 2 MiB.
    let large = vec![b'x'; 3 << 20];
    let (status, _, body) = put("/v1/keeps/large", &admin, own, png, large).await;
    assert_eq!((status, body.len()), (StatusCode::OK, 3 << 20));
}

/// A module whose address is a route the server already has.
struct Taken;

struct Health;

#[async_trait]
impl Address for Health {
    fn path(&self) -> &'static str {
        "/healthz"
    }
    fn who(&self) -> Who {
        Who::Visitor("taken:see")
    }
    async fn answer(&self, _: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        Err(Refuse::NotFound)
    }
}

impl Module for Taken {
    fn manifest(&self) -> &'static str {
        "id = \"taken\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.address(Health);
    }
}

#[tokio::test]
async fn an_address_that_takes_a_route_of_the_server_is_refused_at_start() {
    let dir = tempfile::tempdir().unwrap();
    let mut all = modules();
    all.push(Box::new(Taken));
    let built = build_app_with(Config::minimal(dir.path()), all, Default::default()).await;
    let refused = built.map(drop).unwrap_err().to_string();
    assert_eq!(
        refused,
        "module taken: the address /healthz is taken by another route"
    );
}
