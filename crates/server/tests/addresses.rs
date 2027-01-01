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
use karb_core::sdk::{
    Address, AgentRefused, Answer, Audit, Autonomy, Caller, Column, Command, CommandError, Db,
    Entity, KeyHolder, ModuleBuilder, PublicPage, Refuse, SideTable, Submitted, Tx, Who,
    async_trait,
};
use karb_core::sdk::{Method as Asks, Takes};
use karb_core::{
    auth::{Actor, ActorKind, create_user},
    config::Config,
    ctx::Ctx,
    end_user,
    module::Module,
    wallet::{self, PriceList, UnitPrice, WalletCtx},
};
use karb_server::app::{AppState, build_app_with};
use serde_json::{Map, Value, json};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};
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
            Who::Person(_) | Who::Staff | Who::Anyone | Who::Member(_) | Who::MaybeMember(_) => {
                None
            }
            Who::Key | Who::Machine => None,
        })
        .collect();
    let cancel = ("/b/cancel/{token}", "appointment:visit");
    let mut listed = vec![("/d/{tag}", "crm:demo_open")];
    // A picture of the site, led to where the store keeps it.
    listed.push(("/media/{id}", "storage:media"));
    // A share link: whoever holds it, and it spends a download.
    listed.push(("/s/{token}", "storage:link"));
    // The code of a held time, and where its form is sent.
    let code = ("/b/{slug}/{block_id}/code/{booking}", "appointment:visit");
    let confirm = ("/b/{slug}/{block_id}/confirm", "appointment:visit");
    if cfg!(feature = "appointments") {
        listed.extend([cancel, code, confirm]);
    }
    listed.sort();
    let mut visitors = visitors;
    visitors.sort();
    assert_eq!(visitors, listed);
    let customers: Vec<(&str, &str)> = all
        .iter()
        .filter_map(|(_, a)| match a.who {
            Who::Member(right) => Some((a.path, right)),
            Who::Person(_) | Who::Staff | Who::Anyone | Who::Visitor(_) => None,
            Who::MaybeMember(_) | Who::Key | Who::Machine => None,
        })
        .collect();
    // A customer's own files: no route of their own, the host leads there.
    let own = [
        "/files",
        "/files/{id}/download",
        "/files/{id}/preview",
        "/files/{id}",
        "/quota",
    ];
    let own = own.map(|path| format!("/v1/storage/own{path}"));
    let own: Vec<_> = own.iter().map(|p| (p.as_str(), "storage:own")).collect();
    assert_eq!(customers, own);
    let may_be: Vec<(&str, &str)> = all
        .iter()
        .filter_map(|(_, a)| match a.who {
            Who::MaybeMember(right) => Some((a.path, right)),
            _ => None,
        })
        .collect();
    let plans = ["/plans", "/plans/{slug}/buy", "/plans/receipt/{id}"];
    assert_eq!(may_be, plans.map(|path| (path, "plans:buy")));
    // Open to any person signed in, with no right asked.
    let staff = all.iter().filter(|(_, a)| a.who == Who::Staff);
    let staff: Vec<_> = staff.map(|(_, a)| a.path).collect();
    assert_eq!(
        staff,
        [
            "/v1/inbox",
            "/v1/views",
            "/v1/reads/{name}",
            "/v1/daftar/tables",
            "/v1/daftar/tables/{table}/rows",
            "/v1/daftar/tables/{table}/rows/{key}",
            "/v1/daftar/tables/{table}/rows/{key}/history",
            // The assistant's: the caller's own commands and chat links, asked
            // of a session with no right while the server served them too.
            "/v1/agent/tools",
            "/v1/bot/links",
            "/v1/bot/links/{id}",
        ]
    );
    // The failed messages are asked of a person with the right.
    let failed = all.iter().find(|(_, a)| a.path == "/v1/outbox/failures");
    let failed = failed.map(|(_, a)| a.who);
    assert_eq!(failed, Some(Who::Person(&["outbox:retry"])));
    // Anyone's addresses are the pages, which `h0_safety` lists one by one,
    // and these texts of the shared program for the public side.
    // The fleet module's demo door is no text: it sends a visitor on.
    let anyone = all.iter().filter(|(_, a)| a.who == Who::Anyone);
    let (pages, texts): (Vec<_>, Vec<_>) = anyone.partition(|(_, a)| a.page.is_some());
    // A page with a form for a command is a visitor's with a right, listed above.
    let with_right = |a: &karb_core::address::Declared| a.page.is_some() && a.who != Who::Anyone;
    let sends = all.iter().filter(|(_, a)| with_right(a)).count();
    assert_eq!(pages.len() + sends, t.state.modules.public_pages().len());
    let texts: Vec<_> = texts.iter().map(|(owner, a)| (*owner, a.path)).collect();
    let ours = ["/robots.txt", "/rss.xml", "/sitemap.xml", "/whats-new"];
    // The fleet module's demo door is no text: it sends a visitor on.
    let mut expected = ours.map(|path| ("public", path)).to_vec();
    expected.push(("fleet", "/demo/{trade}"));
    assert_eq!(texts, expected);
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
    let ours = [
        "/media/{id}",
        "/s/{token}",
        "/v1/storage/files/{id}/preview",
        "/v1/storage/own/files/{id}/preview",
        "/plans/{slug}/buy",
        "/d/{tag}",
        "/demo/{trade}",
    ];
    assert_eq!(leaves, ours);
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
async fn after_the_subscription_ends_staff_still_read_and_the_public_link_is_gone() {
    let t = site(true).await;
    let admin = signed_in(&t, "admin").await;
    let feature = json!({"feature": "module:crm"});
    job(&t, "entitlement:grant", "entitlement.grant", feature).await;
    let id = draft(&t, &admin).await;
    let uri = format!("/v1/offers/{id}/preview");
    assert_eq!(call(&t, Method::GET, &uri, &admin).await.0, StatusCode::OK);
    let link = format!("/d/{}", demo_link(&t).await);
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
    assert_eq!(status, StatusCode::OK);
    assert_private(&headers, "ended");
    let (status, _, _) = call(&t, Method::GET, &link, "").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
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
        Ok(Answer::Leave {
            to: "https://elsewhere.example/".to_owned(),
            keep: None,
        })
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

/// A visitor's address that takes one use a minute of each caller.
struct Once(&'static str);

#[async_trait]
impl Address for Once {
    fn path(&self) -> &'static str {
        self.0
    }
    fn who(&self) -> Who {
        Who::Visitor("probe:see")
    }
    async fn answer(&self, req: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        let _counted = req.limit(&[("once", req.caller())])?;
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
        m.address(Once("/v1/once"));
        m.address(Once("/once"));
        m.limit("once", 1, std::time::Duration::from_secs(60));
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
        // It has a form, so it names itself to this site only.
        assert_eq!(headers[header::CACHE_CONTROL], "no-store", "{agent}");
        assert_eq!(headers[header::REFERRER_POLICY], "same-origin", "{agent}");
        assert_eq!(headers["x-robots-tag"], "noindex", "{agent}");
        let want = format!("asked-by-{by}");
        assert!(body.contains(&want), "{agent}: {body}");
    }
    // A refused send draws the page again: it too is told who asks. A private
    // page draws it where the send is sent back to.
    let robot = "TelegramBot (like TwitterBot)";
    let req = Request::post("/seen/k3y")
        .header(header::USER_AGENT, robot)
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from(""))
        .unwrap();
    let (status, headers, body) = send(&t, req).await;
    assert_eq!(status, StatusCode::SEE_OTHER, "{body}");
    let req = Request::get(headers[header::LOCATION].to_str().unwrap())
        .header(header::USER_AGENT, robot)
        .body(Body::empty())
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

/// A page that answers in the way its address names.
struct Ways;

static WAYS: PublicPage = PublicPage {
    path: "/ways/{as}",
    load: |_, _| Box::pin(async { Ok(json!({})) }),
    template: "ways/page.html",
    intake: None,
};

#[async_trait]
impl Address for Ways {
    fn path(&self) -> &'static str {
        WAYS.path
    }
    fn who(&self) -> Who {
        Who::Anyone
    }
    fn page(&self) -> Option<&PublicPage> {
        Some(&WAYS)
    }
    async fn answer(&self, req: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        if req.param("as") == "unknown" {
            return Err(CommandError::EntityNotFound.into());
        }
        let mut read = req.read().await?;
        let write = sqlx::query("CREATE TABLE ways_left (n INTEGER)");
        let wrote = write.execute(read.conn()).await.is_ok();
        Ok(Answer::Published {
            template: WAYS.template,
            data: json!({ "wrote": wrote }),
        })
    }
}

impl Module for Ways {
    fn manifest(&self) -> &'static str {
        "id = \"ways\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.address(Ways);
        m.templates(&[(
            "ways/page.html",
            "wrote-{% if data.wrote %}yes{% else %}no{% endif %}",
        )]);
    }
}

async fn with(module: impl Module + 'static) -> T {
    let dir = tempfile::tempdir().unwrap();
    let mut all = modules();
    all.push(Box::new(module));
    let (app, state) = build_app_with(Config::minimal(dir.path()), all, Default::default())
        .await
        .unwrap();
    T {
        app,
        state,
        _dir: dir,
    }
}

/// The server itself counts a module's page, with no help from the browser:
/// once for each view, and neither what was not found nor a robot's.
#[tokio::test]
async fn a_modules_page_is_counted_as_a_visit() {
    let t = with(Ways).await;
    let person = "Mozilla/5.0 (Android 14) Firefox/130.0";
    for (uri, agent) in [
        ("/ways/here", person),
        ("/ways/here", person),
        ("/ways/unknown", person),
        ("/ways/robot", "TelegramBot (like TwitterBot)"),
    ] {
        let req = Request::get(uri).header(header::USER_AGENT, agent);
        send(&t, req.body(Body::empty()).unwrap()).await;
    }
    let pool = &t.state.pool;
    t.state.analytics.flush(pool).await.unwrap();
    t.state
        .bazdid
        .flush(pool, t.state.clock.now())
        .await
        .unwrap();
    for sql in [
        "SELECT path, sum(views) FROM pageview_daily WHERE path LIKE '/ways/%' GROUP BY path",
        "SELECT path, sum(views) FROM visit_daily_page WHERE path LIKE '/ways/%' GROUP BY path",
    ] {
        let counted: Vec<(String, i64)> = sqlx::query_as(sql).fetch_all(pool).await.unwrap();
        assert_eq!(counted, [("/ways/here".to_owned(), 2)], "{sql}");
    }
}

/// What a page asked for and did not find is the site's "not found" page.
#[tokio::test]
async fn a_page_that_finds_nothing_is_not_found() {
    let t = with(Ways).await;
    let (status, _, _) = call(&t, Method::GET, "/ways/unknown", "").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

/// The connection behind a page's read refuses a write by itself.
#[tokio::test]
async fn a_pages_read_cannot_write() {
    let t = with(Ways).await;
    let (status, _, body) = call(&t, Method::GET, "/ways/here", "").await;
    assert_eq!((status, body.as_str()), (StatusCode::OK, "wrote-no"));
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
        m.address(Sending("/v1/sends", Asks::Put, json, PERSON));
        m.address(Sending("/v1/sends", Asks::Delete, Takes::Nothing, PERSON));
        m.address(Sending("/sends/form", Asks::Delete, Takes::Nothing, PERSON));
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

/// Says whether the site's forms are closed.
struct Closed(Asks);

#[async_trait]
impl Address for Closed {
    fn path(&self) -> &'static str {
        "/v1/closed"
    }
    fn who(&self) -> Who {
        Who::Person(&["closed:see"])
    }
    fn method(&self) -> Asks {
        self.0
    }
    async fn answer(&self, req: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        let body = json!({ "closed": req.forms_closed });
        Ok(Answer::Data { status: 200, body })
    }
}

struct Closing;

impl Module for Closing {
    fn manifest(&self) -> &'static str {
        "id = \"closed\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.address(Closed(Asks::Post));
    }
}

/// An address asked by POST is told when the site is a public sample.
#[tokio::test]
async fn a_post_is_told_that_the_forms_are_closed() {
    let t = with(Closing).await;
    let admin = signed_in(&t, "admin").await;
    let (_, _, body) = post(&t, "/v1/closed", &admin, json!({})).await;
    assert_eq!(body, r#"{"closed":false}"#);
    karb_server::sample_site::close_forms(&t.state)
        .await
        .unwrap();
    let (_, _, body) = post(&t, "/v1/closed", &admin, json!({})).await;
    assert_eq!(body, r#"{"closed":true}"#);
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
async fn a_body_from_anyone_or_on_a_get_stops_the_start() {
    let person = Who::Person(&["unbuilt:do"]);
    for (method, takes, who, why) in [
        (Asks::Post, Takes::Json(8), Who::Anyone, "for anyone"),
        (Asks::Post, Takes::Nothing, Who::Anyone, "for anyone"),
        (Asks::Put, Takes::Json(8), Who::Anyone, "for anyone"),
        (Asks::Delete, Takes::Nothing, Who::Anyone, "for anyone"),
        (Asks::Get, Takes::Json(8), person, "takes no body"),
        (Asks::Get, Takes::Form(8), person, "takes no body"),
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
    assert!(body.contains("\"code\":\"module.disabled\""), "{body}");
}

/// A page whose answer leads on to what it is asked to, or says a status.
struct Onward;

static ONWARD: PublicPage = PublicPage {
    path: "/onward",
    load: |_, _| Box::pin(async { Ok(json!({})) }),
    template: "onward/page.html",
    intake: None,
};

fn onward(req: &karb_core::sdk::Request) -> Result<Answer, Refuse> {
    if let Some(wait) = req.query.get("wait") {
        return Err(Refuse::FullPage {
            wait: std::time::Duration::from_millis(wait.parse().unwrap()),
            template: "onward/page.html",
            data: json!({}),
        });
    }
    Ok(match (req.query.get("to"), req.query.get("status")) {
        (Some(to), _) => Answer::Go(to.clone()),
        (_, status) => Answer::Page {
            status: status.map_or(200, |s| s.parse().unwrap()),
            template: "onward/page.html",
            data: json!({}),
            path: "/told",
        },
    })
}

#[async_trait]
impl Address for Onward {
    fn path(&self) -> &'static str {
        ONWARD.path
    }
    fn who(&self) -> Who {
        Who::Anyone
    }
    fn page(&self) -> Option<&PublicPage> {
        Some(&ONWARD)
    }
    async fn answer(&self, req: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        onward(&req)
    }
}

/// The same from an address that is no page of the site: it is told by its
/// path, since such a one is given no query.
struct Leads(&'static str, Who);

#[async_trait]
impl Address for Leads {
    fn path(&self) -> &'static str {
        self.0
    }
    fn who(&self) -> Who {
        self.1
    }
    async fn answer(&self, mut req: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        let (to, status) = (req.param("to").to_owned(), req.param("status").to_owned());
        match to.as_str() {
            "-" => req.query.insert("status".into(), status),
            "wait" => req.query.insert("wait".into(), status),
            _ => req.query.insert("to".into(), to),
        };
        onward(&req)
    }
}

/// To another site, after a look and after a send.
struct Away(&'static str, karb_core::sdk::Method, Who);

#[async_trait]
impl Address for Away {
    fn path(&self) -> &'static str {
        self.0
    }
    fn who(&self) -> Who {
        self.2
    }
    fn method(&self) -> karb_core::sdk::Method {
        self.1
    }
    fn leaves_site(&self) -> bool {
        true
    }
    async fn answer(&self, _: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        Ok(Answer::Leave {
            to: "https://elsewhere.example/pay".to_owned(),
            keep: (self.0 != "/away-once").then_some(300),
        })
    }
}

impl Module for Onward {
    fn manifest(&self) -> &'static str {
        "id = \"onward\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.address(Onward);
        let visitor = Who::Visitor("onward:see");
        m.address(Leads("/leads/{to}/{status}", visitor));
        m.address(Leads("/staff-leads/{to}/{status}", Who::Person(&["*:*"])));
        let (get, post) = (karb_core::sdk::Method::Get, karb_core::sdk::Method::Post);
        m.address(Away("/away", get, visitor));
        m.address(Away("/away", post, visitor));
        m.address(Away("/away-once", get, visitor));
        m.address(Away("/away-staff", get, Who::Person(&["*:*"])));
        m.templates(&[("onward/page.html", "drawn at {{ page.path|safe }}")]);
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
    for uri in ["/onward?to=%2Fthere%3Fa%3D1", "/leads/%2Fthere%3Fa%3D1/0"] {
        let (status, headers, body) = call(&t, Method::GET, uri, "").await;
        assert_eq!(
            (status, body.as_str()),
            (StatusCode::SEE_OTHER, ""),
            "{uri}"
        );
        assert_eq!(headers[header::LOCATION], "/there?a=1", "{uri}");
    }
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
        for uri in [
            format!("/onward?to={elsewhere}"),
            format!("/leads/{elsewhere}/0"),
        ] {
            let (status, headers, _) = call(&t, Method::GET, &uri, "").await;
            assert!(!headers.contains_key(header::LOCATION), "{uri}");
            assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{uri}");
        }
    }
    // A page asked for in a second language leads on in it.
    with_english(&t).await;
    let (status, headers, _) = call(&t, Method::GET, "/en/onward?to=%2Fthere", "").await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    assert_eq!(headers[header::LOCATION], "/en/there");
    let (status, _, body) = call(&t, Method::GET, "/en/onward?status=404", "").await;
    let drawn = (StatusCode::NOT_FOUND, "drawn at /en/told");
    assert_eq!((status, body.as_str()), drawn);
}

/// A page says it is there or why it is not, and nothing else.
#[tokio::test]
async fn a_page_says_a_status_a_page_can_have() {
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
    for (said, sent) in [
        (200, 200),
        (400, 400),
        (403, 403),
        (404, 404),
        (409, 409),
        (410, 410),
        (422, 422),
        (503, 503),
        // They mean something to a browser, or need a time to wait.
        (401, 500),
        (408, 500),
        (429, 500),
        (500, 500),
        // No body, a redirect, and no status at all.
        (204, 500),
        (303, 500),
        (304, 500),
        (0, 500),
        (999, 500),
    ] {
        for uri in [format!("/onward?status={said}"), format!("/leads/-/{said}")] {
            let (status, headers, body) = call(&t, Method::GET, &uri, "").await;
            assert_eq!(status.as_u16(), sent, "{uri}");
            let drawn = said == sent && said != 500;
            assert_eq!(body == "drawn at /told", drawn, "{uri}: {body}");
            let kind = headers[header::CONTENT_TYPE].to_str().unwrap();
            assert!(kind.starts_with("text/html"), "{uri}: {kind}");
        }
    }
}

/// Too many calls on the module's own page, with the time that is left.
#[tokio::test]
async fn a_full_page_is_the_modules_own_and_says_how_long() {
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
    for (wait, says) in [(90_000, "90"), (1_001, "2"), (0, "1")] {
        for uri in [
            format!("/onward?wait={wait}"),
            format!("/leads/wait/{wait}"),
        ] {
            let (status, headers, body) = call(&t, Method::GET, &uri, "").await;
            assert_eq!(status, StatusCode::TOO_MANY_REQUESTS, "{uri}");
            assert_eq!(headers[header::RETRY_AFTER], says, "{uri}");
            let path = uri.split('?').next().unwrap();
            assert_eq!(body, format!("drawn at {path}"), "{uri}");
        }
    }
}

/// A page for a person at an address is kept by nobody on the way.
#[tokio::test]
async fn a_persons_page_is_never_stored() {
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
    let admin = signed_in(&t, "admin").await;
    for (rest, sent) in [
        ("-/200", 200),
        ("-/410", 410),
        ("wait/9", 429),
        ("%2Fa/0", 303),
    ] {
        let uri = format!("/staff-leads/{rest}");
        let (status, headers, _) = call(&t, Method::GET, &uri, &admin).await;
        assert_eq!(status.as_u16(), sent, "{uri}");
        assert_eq!(headers[header::CACHE_CONTROL], "no-store", "{uri}");
        // A visitor's says nothing of it, as before.
        let uri = format!("/leads/{rest}");
        let (status, headers, _) = call(&t, Method::GET, &uri, "").await;
        assert_eq!(status.as_u16(), sent, "{uri}");
        assert!(!headers.contains_key(header::CACHE_CONTROL), "{uri}");
    }
}

/// After a send the other site is asked with a GET, whatever was sent.
#[tokio::test]
async fn a_send_that_leaves_the_site_is_a_303() {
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
    for (method, sent) in [(Method::GET, 302), (Method::POST, 303)] {
        let (status, headers, _) = call(&t, method.clone(), "/away", "").await;
        assert_eq!(status.as_u16(), sent, "{method}");
        assert_eq!(headers[header::LOCATION], "https://elsewhere.example/pay");
        if method == Method::POST {
            // A payment gateway may ask where a buyer comes from.
            assert!(!headers.contains_key(header::REFERRER_POLICY));
            assert!(!headers.contains_key(header::CACHE_CONTROL));
        }
    }
    let staff = signed_in(&t, "admin").await;
    for (uri, cookie, kept) in [
        ("/away", "", "public, max-age=300"),
        ("/away-staff", staff.as_str(), "private, max-age=300"),
        ("/away-once", "", "no-store"),
    ] {
        let (status, headers, _) = call(&t, Method::GET, uri, cookie).await;
        assert_eq!(status, StatusCode::FOUND, "{uri}");
        assert_eq!(headers[header::CACHE_CONTROL], kept, "{uri}");
        assert_eq!(headers[header::REFERRER_POLICY], "no-referrer", "{uri}");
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
            keep: (req.param("as") == "kept").then_some(300),
        };
        Ok(match req.param("as") {
            "csv" => file("گزارش.csv", "text/csv"),
            "page" => file("../a\"\r\nx: y.html", "Text/HTML; charset=utf-8"),
            "plain" | "kept" => text("text/plain"),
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
        m.address(Hands("/open-hands/{as}", Who::Anyone));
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
        ("csv", "text/csv; charset=utf-8", "<b>1</b>"),
        // Never handed to the browser as a page of the site.
        ("page", "application/octet-stream", "<b>1</b>"),
        ("plain", "text/plain; charset=utf-8", "سلام"),
        ("map", "application/xml; charset=utf-8", "سلام"),
        ("feed", "application/rss+xml; charset=utf-8", "سلام"),
    ] {
        for (uri, cookie, person) in [
            (format!("/v1/hands/{asked}"), admin.as_str(), true),
            (format!("/hands/{asked}"), "", false),
            (format!("/open-hands/{asked}"), "", false),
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

    // A text a reader may keep: the kernel makes its tag and says "unchanged".
    let asked = async |uri: &str, held: Option<&str>| {
        let mut req = Request::get(uri).header(header::COOKIE, admin.as_str());
        if let Some(held) = held {
            req = req.header(header::IF_NONE_MATCH, held);
        }
        let res = t.app.clone().oneshot(req.body(Body::empty()).unwrap());
        let res = res.await.unwrap();
        let (status, headers) = (res.status(), res.headers().clone());
        let body = res.into_body().collect().await.unwrap().to_bytes();
        (status, headers, String::from_utf8_lossy(&body).into_owned())
    };
    let (status, headers, body) = asked("/open-hands/kept", None).await;
    assert_eq!((status, body.as_str()), (StatusCode::OK, "سلام"));
    assert_eq!(headers[header::CACHE_CONTROL], "public, max-age=300");
    let tag = headers[header::ETAG].to_str().unwrap().to_owned();
    for (held, want) in [
        (tag.clone(), StatusCode::NOT_MODIFIED),
        (format!("\"x\", W/{tag}"), StatusCode::NOT_MODIFIED),
        ("\"x\"".to_owned(), StatusCode::OK),
    ] {
        let (status, headers, body) = asked("/open-hands/kept", Some(&held)).await;
        assert_eq!(status, want, "{held}");
        assert_eq!(body.is_empty(), want == StatusCode::NOT_MODIFIED, "{held}");
        assert_eq!(headers[header::ETAG], tag.as_str(), "{held}");
    }
    // Never a person's.
    let (status, _, body) = asked("/v1/hands/kept", None).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(!body.contains("سلام"), "{body}");
}

/// PUT and DELETE write, ask for the same origin, and a PUT reads its body.
#[tokio::test]
async fn put_and_delete_are_asked_like_a_post() {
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
    let (here, away) = ("http://here.example", "https://evil.example");
    for (method, uri, cookie, origin, body, want, holds) in [
        (Method::PUT, "/v1/sends", "", here, "{\"n\":2}", 401, ""),
        (
            Method::PUT,
            "/v1/sends",
            &admin,
            away,
            "{\"n\":2}",
            403,
            "cross_origin",
        ),
        (
            Method::DELETE,
            "/v1/sends",
            &admin,
            away,
            "",
            403,
            "cross_origin",
        ),
        (
            Method::DELETE,
            "/sends/form",
            &admin,
            away,
            "",
            403,
            "cross_origin",
        ),
        (
            Method::PUT,
            "/v1/sends",
            &admin,
            here,
            "{\"n\":2}",
            200,
            "\"n\":2,\"wrote\":true",
        ),
        (
            Method::DELETE,
            "/v1/sends",
            &admin,
            here,
            "",
            200,
            "\"n\":0,\"wrote\":true",
        ),
    ] {
        let req = Request::builder()
            .method(method.clone())
            .uri(uri)
            .header(header::COOKIE, cookie)
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::HOST, "here.example")
            .header(header::ORIGIN, origin)
            .body(Body::from(body))
            .unwrap();
        let (status, _, got) = send(&t, req).await;
        assert_eq!(status.as_u16(), want, "{method} {uri}: {got}");
        assert!(got.contains(holds), "{method} {uri}: {got}");
    }
}

/// A module of one address under a name of its own.
struct Lone(&'static str, &'static str, Asks);

impl Module for Lone {
    fn manifest(&self) -> &'static str {
        self.0
    }
    fn register(&self, m: &mut ModuleBuilder) {
        let who = Who::Person(&["lone:do"]);
        m.address(Sending(self.1, self.2, Takes::Nothing, who));
    }
}

#[tokio::test]
async fn two_methods_on_one_path_are_one_modules_own() {
    const FIRST: &str = "id = \"first\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n";
    const SECOND: &str =
        "id = \"second\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n";
    let get = Lone(FIRST, "/v1/shared", Asks::Get);
    let another: Vec<Box<dyn Module>> = vec![
        Box::new(get),
        Box::new(Lone(SECOND, "/v1/shared", Asks::Post)),
    ];
    // The server only reads here.
    let servers: Vec<Box<dyn Module>> = vec![Box::new(Lone(SECOND, "/healthz", Asks::Post))];
    for (added, path) in [(another, "/v1/shared"), (servers, "/healthz")] {
        let dir = tempfile::tempdir().unwrap();
        let mut all = modules();
        all.extend(added);
        let built = build_app_with(Config::minimal(dir.path()), all, Default::default()).await;
        let refused = built.map(drop).unwrap_err().to_string();
        let want = format!("module second: the address {path} is taken by another route");
        assert_eq!(refused, want);
    }
}

#[tokio::test]
async fn a_used_up_limit_is_a_429_with_the_wait() {
    let t = probed().await;
    let get = async |path: &str| call(&t, Method::GET, path, "").await;
    assert_eq!(get("/v1/once").await.0, StatusCode::NOT_FOUND);
    // The module's two addresses share the limit; a page and the API say so.
    for (path, says) in [
        ("/v1/once", "rate_limited"),
        ("/once", "intake.rate_limited"),
    ] {
        let (status, headers, body) = get(path).await;
        assert_eq!(status, StatusCode::TOO_MANY_REQUESTS, "{path}");
        let wait: u64 = headers[header::RETRY_AFTER]
            .to_str()
            .unwrap()
            .parse()
            .unwrap();
        assert!((1..=60).contains(&wait), "{wait}");
        assert!(body.contains(says), "{body}");
    }
}

/// A page's form that says what to write into a send and where it leads, by
/// the address it was posted to.
struct Told;

/// A private page with no form.
static SHOWN: PublicPage = PublicPage {
    path: "/shown",
    load: |_, _| Box::pin(async { Ok(json!({})) }),
    template: "told/page.html",
    intake: None,
};

struct Shown;

#[async_trait]
impl Address for Shown {
    fn path(&self) -> &'static str {
        SHOWN.path
    }
    fn who(&self) -> Who {
        Who::Anyone
    }
    fn private(&self) -> bool {
        true
    }
    fn page(&self) -> Option<&PublicPage> {
        Some(&SHOWN)
    }
    async fn answer(&self, req: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        SHOWN.answer(req).await
    }
}

static TOLD: PublicPage = PublicPage {
    path: "/told/{how}",
    load: |_, _| Box::pin(async { Ok(json!({})) }),
    template: "told/page.html",
    intake: Some("told_ask"),
};

#[derive(serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
struct ToldAsk {
    name: String,
    #[serde(default)]
    message: String,
    #[serde(default)]
    status: String,
}

impl karb_core::sdk::Entity for ToldAsk {
    const TYPE: &'static str = "told_ask";
    const LABEL: &'static str = "x";
    const LABEL_PLURAL: &'static str = "x";
    const TITLE_FIELD: &'static str = "name";
    const INTAKE_FIELDS: &'static [&'static str] = &["name", "message"];
}

#[async_trait]
impl Address for Told {
    fn path(&self) -> &'static str {
        TOLD.path
    }
    fn who(&self) -> Who {
        Who::Anyone
    }
    fn private(&self) -> bool {
        true
    }
    fn page(&self) -> Option<&PublicPage> {
        Some(&TOLD)
    }
    fn fill(&self, sent: &mut Map<String, Value>, path: &str, key: &str) {
        match path {
            "/told/foreign" => sent.insert("status".to_owned(), json!("done")),
            _ => sent.insert("message".to_owned(), json!(key)),
        };
    }
    fn then(&self, sent: &Map<String, Value>, path: &str) -> String {
        match path {
            "/told/away" => "//evil.example".to_owned(),
            _ => format!("/there/{}", sent["message"].as_str().unwrap_or("")),
        }
    }
    async fn answer(&self, req: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        TOLD.answer(req).await
    }
}

impl Module for Told {
    fn manifest(&self) -> &'static str {
        "id = \"told\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<ToldAsk>();
        m.address(Told);
        m.address(Shown);
        m.templates(&[("told/page.html", "asked")]);
    }
}

/// English on and ready: the home page, the site's name and chrome are said
/// in it.
async fn with_english(t: &T) {
    let admin = signed_in(t, "admin").await;
    let set = json!({"group": "languages", "version": 0,
        "value": {"base": "fa", "enabled": ["en"]}});
    let say = |id: &str, fields: Value| {
        json!({"target_type": "settings", "target_id": id, "lang": "en",
            "fields": fields, "published": true})
    };
    let home = json!({"data": {"slug": "home", "title": "h", "published": true,
        "doc": {"sections": [{"blocks": [
            {"id": "t1", "type": "text", "props": {"markdown": "a"}}]}]}}});
    let (status, made) = command(t, &admin, "page.create", home).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let home = json!({"target_type": "page", "target_id": made["id"], "lang": "en",
        "fields": {"title": "Home", "block:t1/markdown": "a"}, "published": true});
    for (name, input) in [
        ("settings.update", set),
        ("translation.set", home),
        ("translation.set", say("site", json!({"name": "The Shop"}))),
        ("translation.set", say("chrome", json!({}))),
    ] {
        let (status, out) = command(t, &admin, name, input).await;
        assert_eq!(status, StatusCode::OK, "{name}: {out}");
    }
}

/// A form posted from the site's own page.
fn posted(uri: &str, body: &'static str) -> Request<Body> {
    Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .header(header::HOST, "here.example")
        .header(header::ORIGIN, "http://here.example")
        .body(Body::from(body))
        .unwrap()
}

#[tokio::test]
async fn a_pages_form_fills_only_intake_fields_and_leads_only_within_the_site() {
    let dir = tempfile::tempdir().unwrap();
    let mut all = modules();
    all.push(Box::new(Told));
    let (app, state) = build_app_with(Config::minimal(dir.path()), all, Default::default())
        .await
        .unwrap();
    let t = T {
        app,
        state,
        _dir: dir,
    };
    let good = "name=a";
    let stored = async || {
        let sql = "SELECT COUNT(*) FROM told_told_ask";
        let n: i64 = sqlx::query_scalar(sql)
            .fetch_one(&t.state.pool)
            .await
            .unwrap();
        n
    };
    let (_, headers, _) = call(&t, Method::GET, "/told/there", "").await;
    assert_eq!(headers[header::REFERRER_POLICY], "same-origin");
    let (status, headers, body) = call(&t, Method::GET, "/shown", "").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_private(&headers, "a private page without a form");
    with_english(&t).await;
    // `fill` hears the path without its language.
    for uri in ["/told/foreign", "/told/away", "/en/told/foreign"] {
        let (status, headers, _) = send(&t, posted(uri, good)).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{uri}");
        assert!(!headers.contains_key(header::LOCATION), "{uri}");
        assert_eq!(stored().await, 0, "{uri}");
    }
}

/// One site, few sends: every form has a limit.
#[tokio::test]
async fn a_pages_form_is_led_by_what_was_sent() {
    let dir = tempfile::tempdir().unwrap();
    let mut all = modules();
    all.push(Box::new(Told));
    let (app, state) = build_app_with(Config::minimal(dir.path()), all, Default::default())
        .await
        .unwrap();
    let t = T {
        app,
        state,
        _dir: dir,
    };
    let good = "name=a";
    let mut led = Vec::new();
    for body in [good, good, "name=b"] {
        let (status, headers, page) = send(&t, posted("/told/there", body)).await;
        assert_eq!(status, StatusCode::SEE_OTHER, "{page}");
        led.push(headers[header::LOCATION].to_str().unwrap().to_owned());
    }
    assert_eq!(led[0].len(), "/there/".len() + 48, "{led:?}");
    assert_eq!(led[0], led[1]);
    assert_ne!(led[0], led[2]);
    // Under a second language the server puts it before the address, once.
    with_english(&t).await;
    let (status, headers, page) = send(&t, posted("/en/told/there", good)).await;
    assert_eq!(status, StatusCode::SEE_OTHER, "{page}");
    let english = headers[header::LOCATION].to_str().unwrap();
    assert!(english.starts_with("/en/there/"), "{english}");
    // A page that says it is private sends a refusal back as a redirect.
    let (status, headers, _) = send(&t, posted("/told/there", "")).await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    let back = headers[header::LOCATION].to_str().unwrap().to_owned();
    assert!(back.starts_with("/told/there?again="), "{back}");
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

/// An address for a signed-in customer, and the command it runs for them.
struct Theirs;

#[async_trait]
impl Address for Theirs {
    fn path(&self) -> &'static str {
        "/v1/theirs"
    }
    fn who(&self) -> Who {
        Who::Member("theirs:see")
    }
    async fn answer(&self, req: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        let body = req.run(SeeTheirs::NAME, json!({})).await;
        let body = body.map_err(Refuse::Command)?;
        Ok(Answer::Data { status: 200, body })
    }
}

/// Reads the customer from who is acting: only a visitor may call it.
struct SeeTheirs;

#[async_trait]
impl Command for SeeTheirs {
    const NAME: &'static str = "theirs.see";
    const DESCRIPTION: &'static str = "What one customer may see.";
    const PERMISSION: &'static str = "theirs:see";
    const AUTONOMY: Autonomy = Autonomy::Never;
    const CALLERS: &'static [Caller] = &[Caller::Visitor];
    fn reads(&self) -> bool {
        true
    }
    type Input = Value;
    type Output = Value;
    async fn execute(&self, ctx: &Ctx, _: Value) -> Result<Value, CommandError> {
        Ok(json!({"customer": ctx.actor.customer()}))
    }
}

struct Customers;

impl Module for Customers {
    fn manifest(&self) -> &'static str {
        "id = \"theirs\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.command(SeeTheirs);
        m.address(Theirs);
        m.address(MayBeTheirs);
    }
}

/// Says who it sees and whether its command ran; or a page of a said status.
struct MayBeTheirs;

#[async_trait]
impl Address for MayBeTheirs {
    fn path(&self) -> &'static str {
        "/maybe"
    }
    fn who(&self) -> Who {
        Who::MaybeMember("theirs:see")
    }
    async fn answer(&self, req: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        if let Some(status) = req.query.get("said") {
            let data = json!({"code": "c", "title": "t", "message": "m"});
            return Ok(Answer::Page {
                status: status.parse().unwrap_or(0),
                template: "notice.html",
                data,
                path: "/maybe",
            });
        }
        let ran = req.run(SeeTheirs::NAME, json!({})).await.is_ok();
        let body = json!({"member": req.member(), "ran": ran});
        Ok(Answer::Data { status: 200, body })
    }
}

#[tokio::test]
async fn a_customer_who_may_be_signed_in_is_named_only_when_they_are() {
    for sign_in in [true, false] {
        let dir = tempfile::tempdir().unwrap();
        let mut all = modules();
        all.push(Box::new(Customers));
        let config = Config {
            end_users: sign_in.then(Default::default),
            ..Config::minimal(dir.path())
        };
        let (app, state) = build_app_with(config, all, Default::default())
            .await
            .unwrap();
        let t = T {
            app,
            state,
            _dir: dir,
        };
        let admin = signed_in(&t, "admin").await;
        let (one, cookie) = customer(&t, "09120000001").await;
        let nobody = json!({"member": null, "ran": false});
        let them = json!({"member": one, "ran": true});
        for (asked_with, want) in [
            ("", &nobody),
            ("karb_member=made-up", &nobody),
            (admin.as_str(), &nobody),
            // A site without customer sign-in has nobody signed in.
            (cookie.as_str(), if sign_in { &them } else { &nobody }),
        ] {
            let (status, headers, body) = call(&t, Method::GET, "/maybe", asked_with).await;
            assert_eq!(status, StatusCode::OK, "{sign_in}: {body}");
            assert_eq!(headers[header::CACHE_CONTROL], "no-store");
            assert_eq!(&serde_json::from_str::<Value>(&body).unwrap(), want);
        }
        // It alone answers a page with 401, and refusals are not kept either.
        for (said, sent) in [(401, 401), (407, 500), (408, 500)] {
            let uri = format!("/maybe?said={said}");
            let (status, headers, _) = call(&t, Method::GET, &uri, "").await;
            assert_eq!(status.as_u16(), sent);
            assert_eq!(headers[header::CACHE_CONTROL], "no-store", "{said}");
        }
    }
}

/// A customer signed in by a code: their id and their cookie.
async fn customer(t: &T, phone: &str) -> (String, String) {
    let now = t.state.clock.now();
    let code = end_user::issue_code(&t.state.pool, phone, now)
        .await
        .unwrap()
        .code;
    let ids = t.state.ids.clone();
    let inside = end_user::verify_code(&t.state.pool, phone, &code, now, ids.as_ref())
        .await
        .unwrap();
    let cookie = format!("karb_member={}", inside.token);
    (inside.subject_id, cookie)
}

#[tokio::test]
async fn a_customers_address_knows_who_they_are_and_nobody_else() {
    let dir = tempfile::tempdir().unwrap();
    let mut all = modules();
    all.push(Box::new(Customers));
    let config = Config {
        end_users: Some(Default::default()),
        ..Config::minimal(dir.path())
    };
    let (app, state) = build_app_with(config, all, Default::default())
        .await
        .unwrap();
    let t = T {
        app,
        state,
        _dir: dir,
    };
    let admin = signed_in(&t, "admin").await;
    let (one, first) = customer(&t, "09120000001").await;
    let (two, second) = customer(&t, "09120000002").await;
    assert_ne!(one, two);
    // Nobody, a made-up cookie and the owner's dashboard session are not one.
    for cookie in ["", "karb_member=made-up", admin.as_str()] {
        let (status, headers, _) = call(&t, Method::GET, "/v1/theirs", cookie).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{cookie:.12}");
        assert_private(&headers, "refused");
    }
    for (cookie, id, other) in [(&first, &one, &two), (&second, &two, &one)] {
        // Naming another customer in the address changes nothing.
        let uri = format!("/v1/theirs?customer={other}");
        let (status, headers, body) = call(&t, Method::GET, &uri, cookie).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_private(&headers, "given");
        let body: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(body, json!({"customer": id}));
    }
    // The command itself is not the owner's to run, whatever their rights: so
    // nobody writes in a customer's name.
    let (status, out) = command(&t, &admin, "theirs.see", json!({"customer": one})).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{out}");
    // A session past its end, and one whose account is gone, are nobody's.
    let ended = "UPDATE end_user_session SET expires_at = '2000-01-01T00:00:00.000Z' \
                 WHERE end_user_id = ?";
    let query = sqlx::query(ended).bind(&one);
    assert_eq!(
        query.execute(&t.state.pool).await.unwrap().rows_affected(),
        1
    );
    karb_server::end_users::erase_account(&t.state, &two, &Actor::system(), None)
        .await
        .unwrap();
    for cookie in [&first, &second] {
        let (status, _, _) = call(&t, Method::GET, "/v1/theirs", cookie).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }
}

/// With customer sign-in off, a session that is still there opens nothing.
#[tokio::test]
async fn a_customers_address_is_shut_where_sign_in_is_off() {
    let dir = tempfile::tempdir().unwrap();
    let mut all = modules();
    all.push(Box::new(Customers));
    let (app, state) = build_app_with(Config::minimal(dir.path()), all, Default::default())
        .await
        .unwrap();
    let t = T {
        app,
        state,
        _dir: dir,
    };
    let (_, cookie) = customer(&t, "09120000001").await;
    let (status, _, _) = call(&t, Method::GET, "/v1/theirs", &cookie).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

/// One record of the customer's, outside `/v1/`: the command says "not there"
/// for any other id.
struct OneOfTheirs;

#[async_trait]
impl Address for OneOfTheirs {
    fn path(&self) -> &'static str {
        "/theirs/{id}"
    }
    fn who(&self) -> Who {
        Who::Member("theirs:see")
    }
    async fn answer(&self, req: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        let input = json!({"id": req.param("id")});
        let body = req.run(TheirRecord::NAME, input).await;
        let body = body.map_err(Refuse::Command)?;
        Ok(Answer::Data { status: 200, body })
    }
}

struct TheirRecord;

#[async_trait]
impl Command for TheirRecord {
    const NAME: &'static str = "theirs.one";
    const DESCRIPTION: &'static str = "One record of a customer's.";
    const PERMISSION: &'static str = "theirs:see";
    const AUTONOMY: Autonomy = Autonomy::Never;
    const CALLERS: &'static [Caller] = &[Caller::Visitor];
    fn reads(&self) -> bool {
        true
    }
    type Input = Value;
    type Output = Value;
    async fn execute(&self, ctx: &Ctx, input: Value) -> Result<Value, CommandError> {
        let own = format!("of-{}", ctx.actor.customer().unwrap_or_default());
        match input["id"] == json!(own) {
            true => Ok(input),
            false => Err(CommandError::EntityNotFound),
        }
    }
}

static THEIR_PAGE: PublicPage = PublicPage {
    path: "/theirs/page",
    load: |_, _| Box::pin(async { Ok(json!({})) }),
    template: "lobby/page.html",
    intake: None,
};

struct TheirPage;

#[async_trait]
impl Address for TheirPage {
    fn path(&self) -> &'static str {
        THEIR_PAGE.path
    }
    fn who(&self) -> Who {
        Who::Member("theirs:see")
    }
    fn page(&self) -> Option<&PublicPage> {
        Some(&THEIR_PAGE)
    }
    async fn answer(&self, _: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        Err(Refuse::NotFound)
    }
}

struct Lobby;

impl Module for Lobby {
    fn manifest(&self) -> &'static str {
        "id = \"lobby\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.templates(&[("lobby/page.html", "")]);
        m.address(TheirPage);
    }
}

struct Records;

impl Module for Records {
    fn manifest(&self) -> &'static str {
        "id = \"records\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.command(TheirRecord);
        m.address(OneOfTheirs);
    }
}

#[tokio::test]
async fn a_page_for_a_signed_in_customer_stops_the_start() {
    let dir = tempfile::tempdir().unwrap();
    let mut all = modules();
    all.push(Box::new(Customers));
    all.push(Box::new(Lobby));
    let built = build_app_with(Config::minimal(dir.path()), all, Default::default()).await;
    let said = format!("{:#}", built.err().expect("the start is refused"));
    assert!(said.contains("a page is for anyone"), "{said}");
}

#[tokio::test]
async fn anothers_record_and_a_missing_one_look_the_same() {
    let dir = tempfile::tempdir().unwrap();
    let mut all = modules();
    all.push(Box::new(Customers));
    all.push(Box::new(Records));
    let config = Config {
        end_users: Some(Default::default()),
        ..Config::minimal(dir.path())
    };
    let (app, state) = build_app_with(config, all, Default::default())
        .await
        .unwrap();
    let t = T {
        app,
        state,
        _dir: dir,
    };
    let (one, cookie) = customer(&t, "09120000001").await;
    let (two, _) = customer(&t, "09120000002").await;
    let ask = async |id: String| {
        let (status, _, body) = call(&t, Method::GET, &format!("/theirs/{id}"), &cookie).await;
        (status, body.replace(&id, "ID"))
    };
    assert_eq!(ask(format!("of-{one}")).await.0, StatusCode::OK);
    let another = ask(format!("of-{two}")).await;
    assert_eq!(another.0, StatusCode::NOT_FOUND);
    assert_eq!(another, ask("of-nobody".to_owned()).await);
}

struct Writes;

#[async_trait]
impl Address for Writes {
    fn path(&self) -> &'static str {
        "/v1/theirs/writes"
    }
    fn who(&self) -> Who {
        Who::Member("theirs:see")
    }
    fn writes_on_get(&self) -> &'static [&'static str] {
        &["theirs.see"]
    }
    async fn answer(&self, _: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        Err(Refuse::NotFound)
    }
}

struct Writers;

impl Module for Writers {
    fn manifest(&self) -> &'static str {
        "id = \"writers\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.address(Writes);
    }
}

#[tokio::test]
async fn a_customers_address_that_writes_on_a_get_stops_the_start() {
    let dir = tempfile::tempdir().unwrap();
    let mut all = modules();
    all.push(Box::new(Customers));
    all.push(Box::new(Writers));
    let built = build_app_with(Config::minimal(dir.path()), all, Default::default()).await;
    let said = format!("{:#}", built.err().expect("the start is refused"));
    assert!(said.contains("writes nothing on a GET"), "{said}");
}

/// A machine's address that does what the header `x-do` says.
struct Machines(Asks);

#[async_trait]
impl Address for Machines {
    fn path(&self) -> &'static str {
        "/v1/theirs/machine"
    }
    fn who(&self) -> Who {
        Who::Machine
    }
    fn method(&self) -> Asks {
        self.0
    }
    fn takes(&self) -> Takes {
        match self.0 {
            Asks::Get => Takes::Nothing,
            _ => Takes::Bytes(16),
        }
    }
    async fn answer(&self, req: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        match req.header("x-do").unwrap_or("") {
            "data" => Ok(Answer::Data {
                status: 200,
                body: json!({}),
            }),
            "fail" => Err(Refuse::Failed("the disk".into())),
            "said" => Err(Refuse::Said {
                status: 418,
                code: "which",
                text: "why".into(),
            }),
            "full" => Err(Refuse::Full(std::time::Duration::from_secs(9))),
            "run" => {
                req.run("theirs.see", json!({})).await?;
                Ok(Answer::Data {
                    status: 200,
                    body: json!({}),
                })
            }
            _ => {
                req.bytes()?;
                Err(Refuse::NotFound)
            }
        }
    }
}

struct Machined(Asks);

impl Module for Machined {
    fn manifest(&self) -> &'static str {
        "id = \"machined\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.address(Machines(self.0));
    }
}

#[tokio::test]
async fn a_machine_is_told_nothing_but_its_data() {
    let dir = tempfile::tempdir().unwrap();
    let mut all = modules();
    all.push(Box::new(Machined(Asks::Post)));
    let (app, _) = build_app_with(Config::minimal(dir.path()), all, Default::default())
        .await
        .unwrap();
    let ask = async |what: &str, body: &'static str| {
        let req = Request::post("/v1/theirs/machine?a=1&a=2")
            .header("x-do", what)
            .body(Body::from(body))
            .unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        let (status, headers) = (res.status(), res.headers().clone());
        let body = res.into_body().collect().await.unwrap().to_bytes();
        let names: Vec<String> = headers.keys().map(ToString::to_string).collect();
        (status, names, body.to_vec())
    };
    assert_eq!(ask("data", "").await.0, StatusCode::OK);
    let refused = ask("", "").await;
    assert_eq!(refused.0, StatusCode::UNAUTHORIZED);
    assert!(refused.2.is_empty());
    for what in ["said", "full", "run"] {
        assert_eq!(ask(what, "").await, refused, "{what}");
    }
    assert_eq!(ask("", "more than sixteen bytes").await, refused);
    let failed = ask("fail", "").await;
    assert_eq!(failed.0, StatusCode::SERVICE_UNAVAILABLE);
    assert!(failed.2.is_empty());
}

#[tokio::test]
async fn a_machines_address_that_reads_stops_the_start() {
    let dir = tempfile::tempdir().unwrap();
    let mut all = modules();
    all.push(Box::new(Machined(Asks::Get)));
    let built = build_app_with(Config::minimal(dir.path()), all, Default::default()).await;
    let said = format!("{:#}", built.err().expect("the start is refused"));
    assert!(said.contains("is for a machine"), "{said}");
}

/// A record holding what a customer wrote.
#[derive(serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
struct Said {
    text: String,
}

impl Entity for Said {
    const TYPE: &'static str = "said";
    const LABEL: &'static str = "x";
    const LABEL_PLURAL: &'static str = "x";
    const TITLE_FIELD: &'static str = "text";
    const RETENTION_DAYS: Option<u32> = Some(30);
}

/// A customer's command: it writes in their name, so it wants one.
struct Say {
    db: Db,
}

#[async_trait]
impl Command for Say {
    const NAME: &'static str = "theirs.say";
    const DESCRIPTION: &'static str = "What a customer says.";
    const PERMISSION: &'static str = "theirs:see";
    const AUTONOMY: Autonomy = Autonomy::Never;
    const CALLERS: &'static [Caller] = &[Caller::Visitor];
    type Input = Value;
    type Output = Value;
    async fn execute(&self, ctx: &Ctx, _: Value) -> Result<Value, CommandError> {
        if ctx.actor.customer().is_none() {
            let reason = "for a signed-in customer".to_owned();
            return Err(CommandError::Forbidden { reason });
        }
        let mut tx = self.db.write(Self::NAME).await?;
        let data = json!({"text": "a-private-sentence"});
        let (id, _) = tx.create(ctx, Said::TYPE, data).await?;
        tx.commit().await?;
        Ok(json!({"id": id}))
    }
}

struct SayHere;

#[async_trait]
impl Address for SayHere {
    fn path(&self) -> &'static str {
        "/v1/theirs/say"
    }
    fn who(&self) -> Who {
        Who::Member("theirs:see")
    }
    fn method(&self) -> Asks {
        Asks::Post
    }
    fn takes(&self) -> Takes {
        Takes::Json(100)
    }
    async fn answer(&self, req: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        let body = req.run(Say::NAME, json!({})).await;
        let body = body.map_err(Refuse::Command)?;
        Ok(Answer::Data { status: 200, body })
    }
}

struct Sayings;

impl Module for Sayings {
    fn manifest(&self) -> &'static str {
        "id = \"sayings\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Said>();
        m.command_with(|db| Say { db });
        m.address(SayHere);
    }
}

#[tokio::test]
async fn the_log_names_the_customer_and_keeps_nothing_else_of_them() {
    let dir = tempfile::tempdir().unwrap();
    let mut all = modules();
    all.push(Box::new(Sayings));
    let config = Config {
        end_users: Some(Default::default()),
        ..Config::minimal(dir.path())
    };
    let (app, state) = build_app_with(config, all, Default::default())
        .await
        .unwrap();
    let t = T {
        app,
        state,
        _dir: dir,
    };
    let (one, cookie) = customer(&t, "09120000001").await;
    let (status, _, body) = post(&t, "/v1/theirs/say", &cookie, json!({})).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let who = "SELECT actor, actor_kind FROM event_log WHERE entity_type = 'said'";
    let row: (String, String) = sqlx::query_as(who).fetch_one(&t.state.pool).await.unwrap();
    assert_eq!(row, (format!("end_user:{one}"), "visitor".to_owned()));
    // The record says the same.
    let by = "SELECT created_by FROM sayings_said";
    let by: Option<String> = sqlx::query_scalar(by)
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(by, Some(format!("end_user:{one}")));
    // A staff session is not a customer's.
    let admin = signed_in(&t, "admin").await;
    let (status, out) = command(&t, &admin, "theirs.say", json!({})).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{out}");
    karb_server::end_users::erase_account(&t.state, &one, &Actor::system(), None)
        .await
        .unwrap();
    // After the account is gone the log holds their id and nothing of theirs.
    let held = "SELECT actor || entity_id || COALESCE(before, '') || COALESCE(after, '') \
                || COALESCE(cause, '') || COALESCE(changed, '') FROM event_log \
                UNION ALL SELECT entity_id || value || COALESCE(author, '') FROM revisions";
    let rows: Vec<String> = sqlx::query_scalar(held)
        .fetch_all(&t.state.pool)
        .await
        .unwrap();
    assert!(!rows.iter().any(|r| r.contains("a-private-sentence")));
    assert!(!rows.iter().any(|r| r.contains("9120000001")));
    let chain = karb_core::eventlog::verify(&t.state.pool).await.unwrap();
    assert_eq!(chain.first_bad_seq, None);
}

/// The same customer id on two sites is two strangers: each log holds its own.
#[tokio::test]
async fn two_sites_with_one_customer_id_hold_nothing_of_each_other() {
    let mut logs = Vec::new();
    for _ in 0..2 {
        let dir = tempfile::tempdir().unwrap();
        let mut all = modules();
        all.push(Box::new(Sayings));
        let (_, state) = build_app_with(Config::minimal(dir.path()), all, Default::default())
            .await
            .unwrap();
        let actor = end_user::actor("the-same-id", vec!["theirs:see".to_owned()]);
        let ctx = Ctx::system(actor);
        let said = state.commands.run(&ctx, "theirs.say", json!({})).await;
        let said = said.unwrap()["id"].as_str().unwrap().to_owned();
        let ids = "SELECT entity_id FROM event_log WHERE actor = 'end_user:the-same-id'";
        let ids: Vec<String> = sqlx::query_scalar(ids)
            .fetch_all(&state.pool)
            .await
            .unwrap();
        assert_eq!(ids, [said.as_str()]);
        logs.push(said);
    }
    assert_ne!(logs[0], logs[1]);
}

/// Gives any visitor the right a customer's address names.
struct OpenToAll;

#[async_trait]
impl Address for OpenToAll {
    fn path(&self) -> &'static str {
        "/v1/open"
    }
    fn who(&self) -> Who {
        Who::Visitor("theirs:see")
    }
    async fn answer(&self, _: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        Err(Refuse::NotFound)
    }
}

struct Opened;

impl Module for Opened {
    fn manifest(&self) -> &'static str {
        "id = \"opened\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.address(OpenToAll);
    }
}

#[tokio::test]
async fn a_customers_right_given_to_any_visitor_stops_the_start() {
    let dir = tempfile::tempdir().unwrap();
    let mut all = modules();
    all.push(Box::new(Customers));
    all.push(Box::new(Opened));
    let built = build_app_with(Config::minimal(dir.path()), all, Default::default()).await;
    let said = format!("{:#}", built.err().expect("the start is refused"));
    assert!(said.contains("/v1/theirs and /v1/open share"), "{said}");
}

/// A customer's address that names a right every visitor is given.
struct Named(&'static str);

#[async_trait]
impl Address for Named {
    fn path(&self) -> &'static str {
        "/v1/given"
    }
    fn who(&self) -> Who {
        Who::Member(self.0)
    }
    async fn answer(&self, _: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        Err(Refuse::NotFound)
    }
}

struct Naming(&'static str);

impl Module for Naming {
    fn manifest(&self) -> &'static str {
        "id = \"given\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.address(Named(self.0));
    }
}

#[tokio::test]
async fn a_customers_address_may_not_name_a_visitors_own_right() {
    for (right, why) in [
        ("lead:intake", "is an intake right"),
        ("appointment:visit", "is a visitor's"),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let mut all = modules();
        all.push(Box::new(Naming(right)));
        let built = build_app_with(Config::minimal(dir.path()), all, Default::default()).await;
        let said = format!("{:#}", built.err().expect("the start is refused"));
        assert!(said.contains(why), "{said}");
    }
}

/// `read.inbox` hands a module everything that waits for the person, of every
/// module, and `not_gone_out` asks a right and not for a person: who calls them
/// is named here, and whoever is added says why. Core is where they are made.
#[test]
fn the_inbox_and_the_failed_messages_have_the_callers_named_here() {
    fn sources(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            if path.is_dir() && !["core", "target", "tests"].contains(&name.as_str()) {
                sources(&path, out);
            } else if name.ends_with(".rs") {
                out.push(path);
            }
        }
    }
    let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    sources(&crates, &mut files);
    for call in [".inbox(", "not_gone_out("] {
        let calls = |f: &&std::path::PathBuf| std::fs::read_to_string(f).unwrap().contains(call);
        let callers: Vec<_> = files.iter().filter(calls).collect();
        let named = [crates.join("notices/src/lib.rs")];
        assert_eq!(callers, named.iter().collect::<Vec<_>>(), "{call}");
    }
}

/// A text the signed-in customer's module asks to have kept.
struct OwnText;

#[async_trait]
impl Address for OwnText {
    fn path(&self) -> &'static str {
        "/v1/own-text"
    }
    fn who(&self) -> Who {
        Who::Member("own:text")
    }
    async fn answer(&self, _: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        Ok(Answer::Text {
            content_type: "text/plain",
            body: "a".into(),
            keep: Some(60),
        })
    }
}

struct OwnTexts;

impl Module for OwnTexts {
    fn manifest(&self) -> &'static str {
        "id = \"own\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.address(OwnText);
    }
}

#[tokio::test]
async fn a_customers_text_is_never_one_to_keep() {
    let dir = tempfile::tempdir().unwrap();
    let mut all = modules();
    all.push(Box::new(OwnTexts));
    let config = Config {
        end_users: Some(Default::default()),
        ..Config::minimal(dir.path())
    };
    let (app, state) = build_app_with(config, all, Default::default())
        .await
        .unwrap();
    let t = T {
        app,
        state,
        _dir: dir,
    };
    let (_, cookie) = customer(&t, "09120000001").await;
    let ask = Request::get("/v1/own-text")
        .header(header::COOKIE, cookie.as_str())
        .header(header::IF_NONE_MATCH, "*");
    let res = t.app.clone().oneshot(ask.body(Body::empty()).unwrap());
    let res = res.await.unwrap();
    assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert!(!res.headers().contains_key(header::ETAG));
}

/// A customer's record with no age at which it goes.
#[derive(serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
struct Ageless {
    title: String,
    subject_id: Option<String>,
}

impl karb_core::sdk::Entity for Ageless {
    const TYPE: &'static str = "ageless";
    const LABEL: &'static str = "x";
    const LABEL_PLURAL: &'static str = "x";
    const TITLE_FIELD: &'static str = "title";
    const CUSTOMER: Option<karb_core::sdk::Customer> = Some(karb_core::sdk::Customer::GoesWith {
        field: "subject_id",
        gives: &["title"],
    });
}

struct KeepsAgeless;

impl Module for KeepsAgeless {
    fn manifest(&self) -> &'static str {
        "id = \"ageless\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Ageless>();
    }
}

#[tokio::test]
async fn the_start_checks_what_is_declared_a_customers_record() {
    let dir = tempfile::tempdir().unwrap();
    let mut all = modules();
    all.push(Box::new(KeepsAgeless));
    let built = build_app_with(Config::minimal(dir.path()), all, Default::default()).await;
    let said = format!("{:#}", built.err().expect("the start is refused"));
    assert!(said.contains("needs RETENTION_DAYS"), "{said}");
}

/// Takes the bytes as they came and says what it was given.
struct Raw(&'static str, Arc<AtomicUsize>);

#[async_trait]
impl Address for Raw {
    fn path(&self) -> &'static str {
        self.0
    }
    fn who(&self) -> Who {
        Who::Person(&["sends:do"])
    }
    fn method(&self) -> Asks {
        Asks::Post
    }
    fn takes(&self) -> Takes {
        Takes::Bytes(8)
    }
    async fn answer(&self, req: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        let said = req.header("X-Said").unwrap_or_default().to_owned();
        if said == "slow" {
            tokio::time::sleep(std::time::Duration::from_millis(200)).await;
            self.1.fetch_add(1, Ordering::SeqCst);
        }
        let Ok(bytes) = req.bytes() else {
            return Err(Refuse::Said {
                status: 400,
                code: "raw.body",
                text: "too large".into(),
            });
        };
        let (status, body) = match bytes {
            b"" => (202, Value::Null),
            _ => (200, json!({"len": bytes.len(), "said": said})),
        };
        Ok(Answer::Data { status, body })
    }
}

struct Raws(Arc<AtomicUsize>);

impl Module for Raws {
    fn manifest(&self) -> &'static str {
        "id = \"raws\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.address(Raw("/v1/raws", self.0.clone()));
    }
}

#[tokio::test]
async fn bytes_come_as_sent_and_a_post_outlives_its_caller() {
    let dir = tempfile::tempdir().unwrap();
    let done = Arc::new(AtomicUsize::new(0));
    let mut all = modules();
    all.push(Box::new(Raws(done.clone())));
    let (app, state) = build_app_with(Config::minimal(dir.path()), all, Default::default())
        .await
        .unwrap();
    let t = T {
        app,
        state,
        _dir: dir,
    };
    let admin = signed_in(&t, "admin").await;
    let ask = |said: &str, body: &str| {
        Request::post("/v1/raws")
            .header(header::COOKIE, &admin)
            .header("x-said", said)
            .body(Body::from(body.to_owned()))
            .unwrap()
    };
    // No content type is asked for, and the header is read by any case.
    let (status, _, got) = send(&t, ask("hi", "{not")).await;
    assert_eq!(status.as_u16(), 200, "{got}");
    assert!(got.contains("\"len\":4") && got.contains("\"said\":\"hi\""));
    let (status, headers, got) = send(&t, ask("", "")).await;
    assert_eq!((status.as_u16(), got.as_str()), (202, ""));
    assert!(!headers.contains_key(header::CONTENT_TYPE), "{headers:?}");
    let (status, _, got) = send(&t, ask("", "123456789")).await;
    assert_eq!(status.as_u16(), 400, "{got}");
    assert!(
        got.contains("\"raw.body\"") && got.contains("/errors/raw.body"),
        "{got}"
    );
    let wait = std::time::Duration::from_millis(50);
    let gone = tokio::time::timeout(wait, send(&t, ask("slow", "x"))).await;
    assert!(gone.is_err(), "the caller left before the answer");
    assert_eq!(done.load(Ordering::SeqCst), 0);
    tokio::time::sleep(std::time::Duration::from_millis(600)).await;
    assert_eq!(done.load(Ordering::SeqCst), 1, "the work went on");
}

/// Two keys of one person: one for everything, one for products alone.
struct Keyed(&'static str, Arc<OnceLock<String>>);

#[async_trait]
impl Address for Keyed {
    fn path(&self) -> &'static str {
        self.0
    }
    fn who(&self) -> Who {
        Who::Key
    }
    fn method(&self) -> Asks {
        Asks::Post
    }
    async fn key(
        &self,
        _db: &Db,
        _now: chrono::DateTime<chrono::Utc>,
        token: &str,
    ) -> Result<Option<KeyHolder>, CommandError> {
        let types = match token {
            "all" => None,
            "narrow" => Some(vec!["shop_category".to_owned()]),
            _ => return Ok(None),
        };
        Ok(Some(KeyHolder {
            person: self.1.get().expect("a person").clone(),
            id: token.to_owned(),
            cause: format!("keyed:{token}"),
            types,
            unpublished: false,
            commands: None,
            also: Vec::new(),
            share: false,
        }))
    }
    async fn answer(&self, req: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        let input = json!({"module": "keyed", "enabled": true});
        let ran = req.run("modules.set_enabled", input).await.is_ok();
        let door = req.agent()?;
        let names: Vec<String> = door.offered().into_iter().map(|o| o.command).collect();
        let others = door
            .submit("shop_product.find", &json!({"rows": "all"}), "mcp", "s")
            .await;
        let found = match door
            .submit("shop_product.find", &json!({}), "mcp", "s")
            .await
        {
            Ok(Submitted::Ran(_)) => "ran",
            Ok(Submitted::Proposed(_)) => "proposed",
            Err(AgentRefused::NotOffered) => "not offered",
            Err(_) => "refused",
        };
        Ok(Answer::Data {
            status: 200,
            body: json!({
                "ran": ran,
                "reads": names.iter().any(|n| n == "shop_product.find"),
                "found": found,
                "others": others.is_ok(),
                "version": !req.site().version.is_empty(),
            }),
        })
    }
}

struct Keys(Arc<OnceLock<String>>);

impl Module for Keys {
    fn manifest(&self) -> &'static str {
        "id = \"keyed\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.address(Keyed("/v1/keyed", self.0.clone()));
    }
}

#[tokio::test]
async fn a_key_is_its_persons_agent_and_reaches_only_what_the_door_offers() {
    let dir = tempfile::tempdir().unwrap();
    let person = Arc::new(OnceLock::new());
    let mut all = modules();
    all.push(Box::new(Keys(person.clone())));
    let (app, state) = build_app_with(Config::minimal(dir.path()), all, Default::default())
        .await
        .unwrap();
    let t = T {
        app,
        state,
        _dir: dir,
    };
    let admin = signed_in(&t, "admin").await;
    let id: String = sqlx::query_scalar("SELECT id FROM users WHERE username = 'admin'")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    person.set(id).unwrap();
    let ask = |bearer: &str| {
        let mut req = Request::post("/v1/keyed");
        if !bearer.is_empty() {
            req = req.header(header::AUTHORIZATION, format!("Bearer {bearer}"));
        }
        send(&t, req.body(Body::empty()).unwrap())
    };
    for bad in ["", "wrong"] {
        let (status, headers, _) = ask(bad).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{bad}");
        assert_eq!(headers[header::WWW_AUTHENTICATE], "Bearer");
    }
    let said = async |key: &str| {
        let (status, headers, body) = ask(key).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        // What a key is told is its own: nobody on the way keeps it.
        assert_eq!(headers[header::CACHE_CONTROL], "no-store");
        serde_json::from_str::<Value>(&body).unwrap()
    };
    // A build without the shop has no product to read.
    let shop = cfg!(feature = "shop");
    let found = if shop { "ran" } else { "not offered" };
    let all = json!({"ran": false, "reads": shop, "found": found, "others": false,
        "version": true});
    assert_eq!(said("all").await, all);
    let narrow = json!({"ran": false, "reads": false, "found": "not offered",
        "others": false, "version": true});
    assert_eq!(said("narrow").await, narrow);
    let off = json!({"module": "keyed", "enabled": false});
    let (status, out) = command(&t, &admin, "modules.set_enabled", off).await;
    assert_eq!(status, StatusCode::OK, "{out}");
    let (status, _, body) = ask("").await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    assert!(body.contains("module.disabled"), "{body}");
}

/// An address that tries what it may write, and says what it was told.
struct Scribe(&'static str, Who, Asks, Arc<OnceLock<String>>);

#[derive(serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
struct Thing {
    name: String,
}

impl karb_core::sdk::Entity for Thing {
    const TYPE: &'static str = "scribe_thing";
    const LABEL: &'static str = "x";
    const LABEL_PLURAL: &'static str = "x";
    const TITLE_FIELD: &'static str = "name";
}

fn note() -> SideTable {
    SideTable::new("scribe_note")
        .key("k", Column::Id)
        .unlogged("a note")
        .kept_for_ever("test")
}

fn seen() -> SideTable {
    SideTable::new("scribe_seen")
        .key("k", Column::Id)
        .kept_for_ever("test")
}

fn system() -> Ctx {
    Ctx::system(Actor::system())
}

/// One write of a note and of what `also` names; whether it was kept.
async fn kept(mut tx: Tx, also: &str) -> Result<bool, CommandError> {
    tx.add_row(&note(), also, &[]).await?;
    if also.starts_with("record") {
        tx.create(&system(), "scribe_thing", json!({"name": "x"}))
            .await?;
    }
    if also == "table" {
        tx.add_row(&seen(), "x", &[]).await?;
    }
    if also == "conn" {
        let made = sqlx::query("CREATE TABLE scribe_extra (n INTEGER)");
        made.execute(tx.conn()).await.map_err(anyhow::Error::from)?;
    }
    if also.ends_with("audit") || also == "table" {
        let a = Audit {
            entity_type: "scribe",
            entity_id: "x",
            event: "scribe.done",
            changed: &["name"],
        };
        tx.audit(&system(), a).await?;
    }
    Ok(tx.commit().await.is_ok())
}

#[async_trait]
impl Address for Scribe {
    fn path(&self) -> &'static str {
        self.0
    }
    fn who(&self) -> Who {
        self.1
    }
    fn method(&self) -> Asks {
        self.2
    }
    async fn key(
        &self,
        db: &Db,
        _now: chrono::DateTime<chrono::Utc>,
        token: &str,
    ) -> Result<Option<KeyHolder>, CommandError> {
        // A copy of the handle is held to the same, and one for a caller.
        let copy = db.clone().caller(&system());
        if kept(copy.write("scribe.key").await?, "record").await? {
            return Ok(None);
        }
        Ok(Some(KeyHolder {
            person: self.3.get().expect("a person").clone(),
            id: token.to_owned(),
            cause: "scribe".to_owned(),
            types: None,
            unpublished: false,
            commands: None,
            also: Vec::new(),
            share: false,
        }))
    }
    async fn answer(&self, req: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        let mut wrote = Map::new();
        for also in ["quiet", "record", "record-audit", "audit", "table", "conn"] {
            let done = match req.write("scribe.note").await {
                Ok(tx) => json!(kept(tx, also).await?),
                Err(_) => json!("no door"),
            };
            wrote.insert(also.to_owned(), done);
        }
        let told = |name| req.header(name).is_some();
        Ok(Answer::Data {
            status: 200,
            body: json!({"wrote": wrote, "cookie": told("cookie"),
                "authorization": told("authorization"), "other": told("x-other")}),
        })
    }
}

struct Scribes(Arc<OnceLock<String>>);

impl Module for Scribes {
    fn manifest(&self) -> &'static str {
        "id = \"scribe\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Thing>();
        m.setup(note());
        m.setup(seen());
        let person = || self.0.clone();
        m.address(Scribe("/v1/scribe/post", Who::Key, Asks::Post, person()));
        m.address(Scribe("/v1/scribe/get", Who::Key, Asks::Get, person()));
        let signed = Who::Person(&["mcp:manage"]);
        m.address(Scribe("/v1/scribe/person", signed, Asks::Post, person()));
    }
}

#[tokio::test]
async fn a_keys_address_writes_quiet_notes_only_and_no_module_is_told_a_session() {
    let dir = tempfile::tempdir().unwrap();
    let person = Arc::new(OnceLock::new());
    let mut all = modules();
    all.push(Box::new(Scribes(person.clone())));
    let (app, state) = build_app_with(Config::minimal(dir.path()), all, Default::default())
        .await
        .unwrap();
    let t = T {
        app,
        state,
        _dir: dir,
    };
    let admin = signed_in(&t, "admin").await;
    let id: String = sqlx::query_scalar("SELECT id FROM users WHERE username = 'admin'")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    person.set(id).unwrap();
    let ask = async |method: Method, path: &str| {
        let req = Request::builder()
            .method(method)
            .uri(path)
            .header(header::AUTHORIZATION, "Bearer one")
            .header(header::COOKIE, &admin)
            .header("x-other", "1");
        let (status, _, body) = send(&t, req.body(Body::empty()).unwrap()).await;
        assert_eq!(status, StatusCode::OK, "{path}: {body}");
        serde_json::from_str::<Value>(&body).unwrap()
    };
    let none = json!({"quiet": "no door", "record": "no door", "record-audit": "no door",
        "audit": "no door", "table": "no door", "conn": "no door"});
    let got = ask(Method::POST, "/v1/scribe/post").await;
    let only = json!({"quiet": true, "record": false, "record-audit": false,
        "audit": false, "table": false, "conn": false});
    let told = |wrote, authorization| {
        json!({"wrote": wrote, "cookie": false,
            "authorization": authorization, "other": true})
    };
    assert_eq!(got, told(only, true));
    assert_eq!(
        ask(Method::GET, "/v1/scribe/get").await,
        told(none.clone(), true)
    );
    assert_eq!(
        ask(Method::POST, "/v1/scribe/person").await,
        told(none, false)
    );
    let rows = "SELECT (SELECT COUNT(*) FROM scribe_note), (SELECT COUNT(*) FROM scribe_seen), \
                (SELECT COUNT(*) FROM scribe_scribe_thing)";
    let rows: (i64, i64, i64) = sqlx::query_as(rows).fetch_one(&t.state.pool).await.unwrap();
    // A refused write keeps nothing, its own note with it.
    assert_eq!(rows, (1, 0, 0));
    let made = "SELECT COUNT(*) FROM sqlite_master WHERE name = 'scribe_extra'";
    let made: i64 = sqlx::query_scalar(made)
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(made, 0);
}

/// One address of each kind of caller.
struct Gate(&'static str, Who);

#[async_trait]
impl Address for Gate {
    fn path(&self) -> &'static str {
        self.0
    }
    fn who(&self) -> Who {
        self.1
    }
    async fn key(
        &self,
        _db: &Db,
        _now: chrono::DateTime<chrono::Utc>,
        _token: &str,
    ) -> Result<Option<KeyHolder>, CommandError> {
        Ok(None)
    }
    async fn answer(&self, _: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        let body = json!({});
        Ok(Answer::Data { status: 200, body })
    }
}

struct Gates;

impl Module for Gates {
    fn manifest(&self) -> &'static str {
        "id = \"gates\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.address(Gate("/v1/gates/person", Who::Person(&["modules:manage"])));
        m.address(Gate("/v1/gates/key", Who::Key));
        m.address(Gate("/v1/gates/anyone", Who::Anyone));
        m.address(Gate("/v1/gates/visitor", Who::Visitor("gates:see")));
        m.address(Gate("/v1/gates/member", Who::Member("gates:own")));
    }
}

/// The 404 of a switched-off module says which it is only where the address is
/// for staff or a key: by whom the address is for, not by who is signed in.
/// Whoever is not known learns nothing. The door for a key says it before it
/// reads a key.
#[tokio::test]
async fn a_switched_off_address_answers_by_whom_it_is_for() {
    let dir = tempfile::tempdir().unwrap();
    let mut all = modules();
    all.push(Box::new(Gates));
    let config = Config {
        end_users: Some(Default::default()),
        ..Config::minimal(dir.path())
    };
    let (app, state) = build_app_with(config, all, Default::default())
        .await
        .unwrap();
    let t = T {
        app,
        state,
        _dir: dir,
    };
    let admin = signed_in(&t, "admin").await;
    let (_, member) = customer(&t, "09120000003").await;
    let off = json!({"module": "gates", "enabled": false});
    let (status, out) = command(&t, &admin, "modules.set_enabled", off).await;
    assert_eq!(status, StatusCode::OK, "{out}");
    let lines = [
        ("person", "", 401, "auth.unauthenticated"),
        ("person", admin.as_str(), 404, "module.disabled"),
        ("key", "", 404, "module.disabled"),
        ("anyone", "", 404, "not_found"),
        ("anyone", admin.as_str(), 404, "not_found"),
        ("visitor", "", 404, "not_found"),
        ("visitor", admin.as_str(), 404, "not_found"),
        ("member", "", 401, "auth.unauthenticated"),
        ("member", member.as_str(), 404, "not_found"),
    ];
    for (who, cookie, want, code) in lines {
        let uri = format!("/v1/gates/{who}");
        let (status, _, body) = call(&t, Method::GET, &uri, cookie).await;
        let body: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(status.as_u16(), want, "{who} {cookie:.12}: {body}");
        assert_eq!(body["code"], code, "{who} {cookie:.12}");
    }
}

/// Says what query it got and whether its read holds the inbox.
struct Peek(&'static str, Who, Arc<OnceLock<String>>);

#[async_trait]
impl Address for Peek {
    fn path(&self) -> &'static str {
        self.0
    }
    fn who(&self) -> Who {
        self.1
    }
    async fn key(
        &self,
        _db: &Db,
        _now: chrono::DateTime<chrono::Utc>,
        token: &str,
    ) -> Result<Option<KeyHolder>, CommandError> {
        Ok(Some(KeyHolder {
            person: self.2.get().expect("a person").clone(),
            id: token.to_owned(),
            cause: format!("peek:{token}"),
            types: None,
            unpublished: false,
            commands: None,
            also: Vec::new(),
            share: false,
        }))
    }
    async fn answer(&self, req: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        let held = req.read().await?.inbox(&req).await.is_ok();
        let body = json!({"held": held, "query": req.query});
        Ok(Answer::Data { status: 200, body })
    }
}

struct Peeks(Arc<OnceLock<String>>);

impl Module for Peeks {
    fn manifest(&self) -> &'static str {
        "id = \"peek\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        let person = &self.0;
        let of = |path, who| Peek(path, who, person.clone());
        m.address(of("/peek-page", Who::Anyone));
        m.address(of("/v1/peek/person", Who::Person(&["modules:manage"])));
        m.address(of("/v1/peek/staff", Who::Staff));
        m.address(of("/v1/peek/key", Who::Key));
        m.address(of("/v1/peek/anyone", Who::Anyone));
        m.address(of("/v1/peek/visitor", Who::Visitor("peek:see")));
    }
}

/// The inbox is handed to a signed-in member of staff's call and to no other; a
/// query key that comes twice is refused by name under `/v1/`, and at a page's
/// address the last one counts.
#[tokio::test]
async fn only_staff_are_handed_the_inbox_and_a_doubled_query_key_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let person = Arc::new(OnceLock::new());
    let mut all = modules();
    all.push(Box::new(Peeks(person.clone())));
    let (app, state) = build_app_with(Config::minimal(dir.path()), all, Default::default())
        .await
        .unwrap();
    let t = T {
        app,
        state,
        _dir: dir,
    };
    let admin = signed_in(&t, "admin").await;
    let id: String = sqlx::query_scalar("SELECT id FROM users WHERE username = 'admin'")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    person.set(id).unwrap();
    let asked = async |who: &str, query: &str| {
        let mut req = Request::get(format!("/v1/peek/{who}{query}"));
        req = match who {
            "key" => req.header(header::AUTHORIZATION, "Bearer k"),
            _ => req.header(header::COOKIE, &admin),
        };
        let (status, _, body) = send(&t, req.body(Body::empty()).unwrap()).await;
        (status, serde_json::from_str::<Value>(&body).unwrap())
    };
    for (who, held) in [
        ("person", true),
        ("staff", true),
        ("key", false),
        ("anyone", false),
        ("visitor", false),
    ] {
        let (status, body) = asked(who, "?by=a&is=b").await;
        assert_eq!(status, StatusCode::OK, "{who}: {body}");
        assert_eq!(
            body,
            json!({"held": held, "query": {"by": "a", "is": "b"}}),
            "{who}"
        );
        let (status, body) = asked(who, "?limit=1&limit=2").await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{who}: {body}");
        assert_eq!(body["code"], "validation.failed", "{who}");
        assert!(
            body["errors"].to_string().contains("/limit"),
            "{who}: {body}"
        );
    }
    let page = Request::get("/peek-page?utm_source=a&utm_source=b");
    let (status, _, body) = send(&t, page.body(Body::empty()).unwrap()).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let body: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(body["query"], json!({"utm_source": "b"}));
}

#[tokio::test]
async fn a_link_with_a_tag_twice_still_opens() {
    let t = site(false).await;
    let demo = format!("/d/{}", demo_link(&t).await);
    for (uri, expected) in [
        ("/robots.txt", StatusCode::OK),
        ("/rss.xml", StatusCode::OK),
        (demo.as_str(), StatusCode::FOUND),
    ] {
        let twice = format!("{uri}?utm_source=a&utm_source=b");
        let (status, _, body) = call(&t, Method::GET, &twice, "").await;
        assert_eq!(status, expected, "{uri}: {body}");
    }
}

/// A machine's key opens a door: the doors it opens are listed here.
#[tokio::test]
async fn the_machines_addresses_are_these() {
    let dir = tempfile::tempdir().unwrap();
    let rooms = karb_server::app::modules_of_a_room(dir.path());
    let (_, state) = build_app_with(Config::minimal(dir.path()), rooms, Default::default())
        .await
        .unwrap();
    let all = state.modules.addresses();
    let machines = all.iter().filter(|(_, a)| a.who == Who::Machine);
    let machines: Vec<&str> = machines.map(|(_, a)| a.path).collect();
    assert_eq!(machines, ["/v1/fleet/checkin"]);
}

/// A picture with a tag, of the kind its address names.
struct Shows;

#[async_trait]
impl Address for Shows {
    fn path(&self) -> &'static str {
        "/v1/shows/{as}"
    }
    fn who(&self) -> Who {
        Who::Person(&["shows:see"])
    }
    async fn answer(&self, req: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        let tag = "r1-abc".to_owned();
        if req.holds(&tag) {
            return Ok(Answer::Held(tag));
        }
        Ok(Answer::Picture {
            content_type: match req.param("as") {
                "png" => "image/png",
                _ => "image/svg+xml",
            },
            bytes: b"made up".to_vec(),
            tag,
        })
    }
}

impl Module for Shows {
    fn manifest(&self) -> &'static str {
        "id = \"shows\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.address(Shows);
    }
}

/// The browser keeps a picture and asks again each time; nobody on the way
/// keeps it, and a kind that can run is never sent.
#[tokio::test]
async fn a_picture_is_kept_by_its_browser_and_asked_for_again() {
    let t = with(Shows).await;
    let cookie = signed_in(&t, "admin").await;
    let see = async |uri: &str, held: &str| {
        let req = Request::get(uri)
            .header(header::COOKIE, &cookie)
            .header(header::IF_NONE_MATCH, held);
        send(&t, req.body(Body::empty()).unwrap()).await
    };
    for (held, status, body) in [
        ("\"other\"", StatusCode::OK, "made up"),
        ("r1-abc", StatusCode::OK, "made up"),
        ("\"other\", \"r1-abc\"", StatusCode::NOT_MODIFIED, ""),
    ] {
        let (got, headers, sent) = see("/v1/shows/png", held).await;
        assert_eq!((got, sent.as_str()), (status, body), "{held}");
        assert_eq!(headers[header::ETAG], "\"r1-abc\"");
        assert_eq!(headers[header::CACHE_CONTROL], "private, no-cache");
        assert_eq!(headers[header::X_CONTENT_TYPE_OPTIONS], "nosniff");
    }
    let (status, _, sent) = see("/v1/shows/svg", "").await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(!sent.contains("made up"));
    let (status, _, _) = call(&t, Method::GET, "/v1/shows/png", "").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

/// A page whose form runs a command of its module's own.
static STEP: PublicPage = PublicPage {
    path: "/step/{place}",
    load: |_, _| Box::pin(async { Ok(json!({})) }),
    template: "steps/page.html",
    intake: None,
};

/// `.0` is who may call, `.1` whether it says it is private.
struct Step(Who, bool);

#[async_trait]
impl Address for Step {
    fn path(&self) -> &'static str {
        STEP.path
    }
    fn who(&self) -> Who {
        self.0
    }
    fn private(&self) -> bool {
        self.1
    }
    fn page(&self) -> Option<&PublicPage> {
        Some(&STEP)
    }
    fn runs(&self) -> Option<&'static str> {
        Some(TakeStep::NAME)
    }
    fn fill(&self, sent: &mut Map<String, Value>, path: &str, _key: &str) {
        sent.insert("path".into(), json!(path));
    }
    fn then(&self, sent: &Map<String, Value>, path: &str) -> String {
        match sent["n"].as_str() {
            Some("9") => "/next".to_owned(),
            Some("8") => "//evil.example".to_owned(),
            _ => format!("{path}?sent=1"),
        }
    }
    async fn answer(&self, req: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        let place = req.param("place");
        if place == "few" {
            let _ = req.limit(&[("steps", req.caller())])?;
        }
        Ok(Answer::Page {
            status: if place == "shut" { 410 } else { 200 },
            template: STEP.template,
            data: json!({"place": place}),
            path: "/told",
        })
    }
}

static STEPS_TAKEN: AtomicUsize = AtomicUsize::new(0);

struct TakeStep;

#[async_trait]
impl Command for TakeStep {
    const NAME: &'static str = "steps.take";
    const DESCRIPTION: &'static str = "One step.";
    const PERMISSION: &'static str = "steps:take";
    const AUTONOMY: Autonomy = Autonomy::Never;
    const CALLERS: &'static [Caller] = &[Caller::Visitor];
    type Input = Value;
    type Output = Value;
    async fn execute(&self, ctx: &Ctx, input: Value) -> Result<Value, CommandError> {
        STEPS_TAKEN.fetch_add(1, Ordering::SeqCst);
        let n = input["n"].as_str().unwrap_or("");
        if n == "busy" {
            return Err(CommandError::Busy);
        }
        if n.parse::<u8>().is_err() {
            let mut e = karb_core::sdk::FieldErrors::default();
            e.insert("/n".into(), "choice".into(), "not a number".into());
            return Err(CommandError::Invalid(e));
        }
        Ok(
            json!({"place": input["place"], "n": n, "path": input["path"],
                  "lang": ctx.lang.map(|l| l.as_str())}),
        )
    }
}

struct Steps(Who, bool);

impl Module for Steps {
    fn manifest(&self) -> &'static str {
        "id = \"steps\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.command(TakeStep);
        m.limit("steps", 2, std::time::Duration::from_secs(600));
        m.address(Step(self.0, self.1));
        m.templates(&[(
            "steps/page.html",
            "{{ data.place }},{{ data.n }},{{ data.path|safe }},{{ data.lang or '' }},\
             {{ 'sent' if sent else 'open' }},{{ values.n }},{{ 'wrong' if errors.n else 'right' }}",
        )]);
    }
}

#[tokio::test]
async fn a_pages_own_form_runs_its_command_and_shows_what_it_gave() {
    let dir = tempfile::tempdir().unwrap();
    let mut all = modules();
    all.push(Box::new(Steps(Who::Visitor("steps:take"), true)));
    let config = Config::minimal(dir.path());
    let built = build_app_with(config, all, Default::default()).await;
    let (app, state) = built.unwrap();
    let t = T {
        app,
        state,
        _dir: dir,
    };
    let to = |headers: &HeaderMap| headers[header::LOCATION].to_str().unwrap().to_owned();
    let open = async |uri: &str| {
        let (status, _, body) = call(&t, Method::GET, uri, "").await;
        (status.as_u16(), body)
    };

    // The address's own parameter stands, whatever was sent under its name.
    let (status, headers, _) = send(&t, posted("/step/a", "n=2&place=evil&path=evil")).await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    let there = to(&headers);
    assert!(there.starts_with("/step/a?sent="), "{there}");
    let shown = (200, "a,2,/step/a,,sent,,right".to_owned());
    assert_eq!(open(&there).await, shown);
    assert_eq!(open(&there).await, shown, "a reload sends nothing");
    // It is that page's alone, and a made-up name shows the page as it is.
    let id = there.split('=').next_back().unwrap();
    for uri in [format!("/step/b?sent={id}"), "/step/b?sent=made-up".into()] {
        assert_eq!(open(&uri).await.1, "b,,,,open,,right", "{uri}");
    }

    // Refused: back to the page, with the error and what was typed.
    let (status, headers, _) = send(&t, posted("/step/a", "n=x")).await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    let again = to(&headers);
    assert!(again.starts_with("/step/a?again="), "{again}");
    assert_eq!(open(&again).await.1, "a,,,,open,x,wrong");
    let (_, headers, _) = send(&t, posted("/step/a", "n=busy")).await;
    assert_eq!(open(&to(&headers)).await.0, 503);

    // On to another page, and never out of the site; nothing runs then.
    let (_, headers, _) = send(&t, posted("/step/a", "n=9")).await;
    assert_eq!(to(&headers), "/next");
    let before = STEPS_TAKEN.load(Ordering::SeqCst);
    let (status, headers, _) = send(&t, posted("/step/a", "n=8")).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(!headers.contains_key(header::LOCATION));
    // Nor where the page is not there to send from.
    let (status, headers, body) = send(&t, posted("/step/shut", "n=2")).await;
    assert_eq!(status, StatusCode::GONE, "{body}");
    assert_eq!(headers[header::CACHE_CONTROL], "no-store");
    let mut foreign = posted("/step/a", "n=2");
    let origin = "https://evil.example".parse().unwrap();
    foreign.headers_mut().insert(header::ORIGIN, origin);
    assert_eq!(send(&t, foreign).await.0, StatusCode::FORBIDDEN);
    assert_eq!(STEPS_TAKEN.load(Ordering::SeqCst), before);

    // In a second language it stays in it, and the command is told.
    with_english(&t).await;
    let (_, headers, _) = send(&t, posted("/en/step/a", "n=3")).await;
    let there = to(&headers);
    assert!(there.starts_with("/en/step/a?sent="), "{there}");
    assert_eq!(open(&there).await.1, "a,3,/step/a,en,sent,,right");
    let (_, headers, _) = send(&t, posted("/en/step/a", "n=9")).await;
    assert_eq!(to(&headers), "/en/next");

    // Switched off, neither the page nor what it kept is shown.
    let off = json!({"module": "steps", "enabled": false});
    let owner = Ctx::system(Actor {
        sub: "o".into(),
        username: "o".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Human,
    });
    let done = t.state.commands.run(&owner, "modules.set_enabled", off);
    done.await.unwrap();
    assert_eq!(open(&there).await.0, 404);
    let (status, _, _) = send(&t, posted("/step/a", "n=2")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

/// Two tries are two, each with its error shown; the third is one too many,
/// and so is a look then.
#[tokio::test]
async fn a_refused_send_counts_once_and_a_full_limit_is_a_429() {
    let dir = tempfile::tempdir().unwrap();
    let mut all = modules();
    all.push(Box::new(Steps(Who::Visitor("steps:take"), true)));
    let config = Config::minimal(dir.path());
    let built = build_app_with(config, all, Default::default()).await;
    let (app, state) = built.unwrap();
    let t = T {
        app,
        state,
        _dir: dir,
    };
    for _ in 0..2 {
        let (status, headers, _) = send(&t, posted("/step/few", "n=x")).await;
        assert_eq!(status, StatusCode::SEE_OTHER);
        let again = headers[header::LOCATION].to_str().unwrap().to_owned();
        for _ in 0..2 {
            let (status, _, body) = call(&t, Method::GET, &again, "").await;
            assert_eq!(status, StatusCode::OK, "{body}");
            assert_eq!(body, "few,,,,open,x,wrong");
        }
    }
    let third = send(&t, posted("/step/few", "n=x")).await;
    let look = call(&t, Method::GET, "/step/few", "").await;
    let made_up = call(&t, Method::GET, "/step/few?again=made-up", "").await;
    for (status, headers, body) in [third, look, made_up] {
        assert_eq!(status, StatusCode::TOO_MANY_REQUESTS, "{body}");
        let wait: u64 = headers[header::RETRY_AFTER]
            .to_str()
            .unwrap()
            .parse()
            .unwrap();
        assert!((1..=600).contains(&wait), "{wait}");
        assert!(body.contains("intake.rate_limited"), "{body}");
    }
}

#[tokio::test]
async fn a_page_that_runs_a_command_is_private_and_names_a_right() {
    for (who, private) in [(Who::Visitor("steps:take"), false), (Who::Anyone, true)] {
        let dir = tempfile::tempdir().unwrap();
        let mut all = modules();
        all.push(Box::new(Steps(who, private)));
        let built = build_app_with(Config::minimal(dir.path()), all, Default::default()).await;
        let e = format!("{:#}", built.err().expect("the start must stop"));
        assert!(e.contains("/step/{place}: a page that runs"), "{e}");
    }
}
