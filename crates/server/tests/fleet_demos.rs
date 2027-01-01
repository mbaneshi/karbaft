//! The public demo ledger: what may be listed, the door `GET /demo/{trade}`
//! and the control room's check. Every address is under the reserved `.test`
//! name and answered in memory, or by a server on this machine.

use async_trait::async_trait;
use axum::{
    Router,
    body::Body,
    http::{HeaderMap, Request, StatusCode, header},
    response::IntoResponse,
};
use chrono::{DateTime, Duration, Utc};
use http_body_util::BodyExt;
use karb_core::{
    auth::{Actor, ActorKind},
    capability::Capabilities,
    command::CommandError,
    config::Config,
    ctx::Ctx,
    module::Module,
};
use karb_server::app::{AppState, build_app_with};
use karb_server::fleet::{Answer, DemoProbe, HttpProbe, MAX_LINKS, PROBE_BODY_LIMIT, ProbeFailed};
use karb_server::problem::Problem;
use karb_server::sample_site;
use karb_site::SiteModule;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use tower::ServiceExt;

const ZONE: &str = "demo.example.test";
const ADDRESS: &str = "https://dental.demo.example.test";

struct World {
    probe: Arc<Asked>,
    app: Router,
    state: AppState,
    owner: Ctx,
    _dir: tempfile::TempDir,
}

fn actor(kind: ActorKind, perms: &[&str]) -> Actor {
    let mut a = Actor::system();
    a.kind = kind;
    a.sub = "someone".into();
    a.perms = perms.iter().map(|p| (*p).to_owned()).collect();
    a
}

/// A site in a fresh folder; `sample` leaves the sample marker first.
async fn site(sample: bool) -> World {
    let dir = tempfile::tempdir().unwrap();
    if sample {
        sample_site::mark(dir.path(), "dental", Utc::now()).unwrap();
    }
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    // The room's parts, so that the zone is read; no `[control_room]` in the
    // config, which would also start the real checker.
    let probe = Arc::new(Asked::default());
    modules.extend(karb_server::app::modules_with_probe(
        dir.path(),
        probe.clone(),
    ));
    let (app, state) = build_app_with(
        Config::minimal(dir.path()),
        modules,
        Capabilities::default(),
    )
    .await
    .unwrap();
    // The job runs by hand here, at the time a test names.
    sqlx::query("UPDATE job_state SET paused = 1 WHERE name = 'fleet.demo_check'")
        .execute(&state.pool)
        .await
        .unwrap();
    let owner = Ctx::system(actor(ActorKind::Human, &["*:*"]));
    World {
        probe,
        app,
        state,
        owner,
        _dir: dir,
    }
}

/// A site with the fleet module on and the provision zone saved.
async fn world() -> World {
    let w = site(false).await;
    w.enable(true).await;
    // The value is stored as the settings page would store it.
    sqlx::query("INSERT INTO settings (\"group\", value, version) VALUES ('control_room', ?, 1)")
        .bind(json!({"provision_zone": ZONE}).to_string())
        .execute(&w.state.pool)
        .await
        .unwrap();
    w
}

impl World {
    async fn enable(&self, on: bool) {
        self.run(
            "modules.set_enabled",
            json!({"module": "fleet", "enabled": on}),
        )
        .await
        .unwrap();
    }

    async fn run(&self, command: &str, input: Value) -> Result<Value, CommandError> {
        self.state.commands.run(&self.owner, command, input).await
    }

    async fn create(&self, data: Value) -> Result<String, CommandError> {
        let out = self
            .run("fleet_demo.create", json!({ "data": data }))
            .await?;
        Ok(out["id"].as_str().unwrap().to_owned())
    }

    async fn row(&self, id: &str) -> (i64, Value) {
        let (version, data): (i64, String) =
            sqlx::query_as("SELECT version, data FROM fleet_fleet_demo WHERE id = ?")
                .bind(id)
                .fetch_one(&self.state.pool)
                .await
                .unwrap();
        (version, serde_json::from_str(&data).unwrap())
    }

    async fn set(&self, id: &str, field: &str, value: Value) -> Result<Value, CommandError> {
        let (version, mut data) = self.row(id).await;
        data[field] = value;
        self.run(
            "fleet_demo.update",
            json!({"id": id, "data": data, "version": version}),
        )
        .await
    }

    /// A site request as «ساخت دمو» records one.
    async fn prospect(&self, name: &str) {
        self.run(
            "fleet.site.request",
            json!({"site": name, "pack": "dental", "business_name": "مطب", "city": "تهران",
                   "phone": "09121234567", "consent": true, "host_id": "h1"}),
        )
        .await
        .unwrap();
    }

    async fn check<P: DemoProbe + Clone + 'static>(&self, probe: &P, now: DateTime<Utc>) {
        *self.probe.0.lock().unwrap() = Some(Arc::new(probe.clone()));
        let mut ctx = Ctx::system(actor(ActorKind::System, &["fleet_demo:write"]));
        ctx.clock = Arc::new(karb_core::clock::FixedClock(now));
        match self
            .state
            .commands
            .run(&ctx, "fleet.demo.check", json!({}))
            .await
        {
            Ok(_) | Err(CommandError::ModuleDisabled) => {}
            Err(e) => panic!("the check did not run: {e:?}"),
        }
    }

    async fn get(&self, uri: &str) -> (StatusCode, HeaderMap, String) {
        get(&self.app, uri).await
    }
}

async fn get(app: &Router, uri: &str) -> (StatusCode, HeaderMap, String) {
    let req = Request::get(uri)
        .header(header::HOST, "evil.example")
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let (status, headers) = (res.status(), res.headers().clone());
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, headers, String::from_utf8_lossy(&body).into_owned())
}

fn demo(trade: &str, address: &str, listed: bool) -> Value {
    json!({"trade": trade, "title": "نمونهٔ دندان‌پزشکی", "address": address,
           "still": "still-file-1", "listed": listed})
}

const PRIVACY: &str = "<a href=\"/privacy\">حریم خصوصی</a>";

/// The least a ready demo's front page holds.
fn ready_page() -> String {
    format!("<p>{}</p>{PRIVACY}", sample_site::LINE_FA)
}

/// The probe the site was built with: it asks whichever a check names.
#[derive(Default)]
struct Asked(Mutex<Option<Arc<dyn DemoProbe>>>);

#[async_trait]
impl DemoProbe for Asked {
    async fn get(&self, url: &str) -> Result<Answer, ProbeFailed> {
        let probe = self.0.lock().unwrap().clone();
        match probe {
            Some(probe) => probe.get(url).await,
            None => Err(ProbeFailed::Unreachable),
        }
    }
}

/// A demo answered in memory; it records what it was asked for.
#[derive(Clone)]
struct Fake {
    answer: Option<Answer>,
    asked: Arc<Mutex<Vec<String>>>,
}

impl Fake {
    fn new(answer: Option<Answer>) -> Fake {
        Fake {
            answer,
            asked: Arc::default(),
        }
    }
    fn good() -> Fake {
        Fake::new(Some(Answer {
            status: 200,
            robots: "noindex".into(),
            body: ready_page(),
            intake: sample_site::INTAKE_DISCARDED.into(),
            ..Answer::default()
        }))
    }
    fn dead() -> Fake {
        Fake::new(None)
    }
    fn asked(&self) -> Vec<String> {
        self.asked.lock().unwrap().clone()
    }
}

#[async_trait]
impl DemoProbe for Fake {
    async fn get(&self, url: &str) -> Result<Answer, ProbeFailed> {
        self.asked.lock().unwrap().push(url.to_owned());
        self.answer.clone().ok_or(ProbeFailed::Unreachable)
    }
}

/// The pages of a real site of this build, served in memory.
#[derive(Clone)]
struct Served(Router);

#[async_trait]
impl DemoProbe for Served {
    async fn get(&self, url: &str) -> Result<Answer, ProbeFailed> {
        let path = url.strip_prefix(ADDRESS).expect("the demo's own host");
        let (status, headers, body) = get(&self.0, path).await;
        let value = |name: &str| {
            headers
                .get(name)
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned)
        };
        Ok(Answer {
            status: status.as_u16(),
            robots: value("x-robots-tag").unwrap_or_default(),
            location: value("location"),
            intake: value(sample_site::INTAKE_HEADER).unwrap_or_default(),
            body,
            ..Answer::default()
        })
    }
}

/// A front page, and what other paths answer (200 unless said otherwise).
#[derive(Clone)]
struct Pages {
    front: Answer,
    other: BTreeMap<&'static str, Result<(u16, &'static str), ProbeFailed>>,
    asked: Arc<Mutex<Vec<String>>>,
}

impl Pages {
    fn new(front: &str) -> Pages {
        Pages {
            front: Answer {
                status: 200,
                robots: "noindex".into(),
                body: front.into(),
                intake: sample_site::INTAKE_DISCARDED.into(),
                ..Answer::default()
            },
            other: BTreeMap::new(),
            asked: Arc::default(),
        }
    }
    /// A ready page with `extra` after it.
    fn with(extra: &str) -> Pages {
        Pages::new(&format!("{}{extra}", ready_page()))
    }
    fn answers(mut self, path: &'static str, status: u16, location: &'static str) -> Pages {
        self.other.insert(path, Ok((status, location)));
        self
    }
    fn fails(mut self, path: &'static str, e: ProbeFailed) -> Pages {
        self.other.insert(path, Err(e));
        self
    }
    /// The paths asked, all on the demo's own host.
    fn asked(&self) -> Vec<String> {
        self.asked
            .lock()
            .unwrap()
            .iter()
            .map(|url| {
                let path = url.strip_prefix(ADDRESS).expect("the demo's own host");
                assert!(path.starts_with('/'), "{url}");
                path.to_owned()
            })
            .collect()
    }
}

#[async_trait]
impl DemoProbe for Pages {
    async fn get(&self, url: &str) -> Result<Answer, ProbeFailed> {
        self.asked.lock().unwrap().push(url.to_owned());
        let path = url.strip_prefix(ADDRESS).expect("the demo's own host");
        if path == "/" {
            return Ok(self.front.clone());
        }
        let (status, location) = self.other.get(path).copied().unwrap_or(Ok((200, "")))?;
        Ok(Answer {
            status,
            location: (!location.is_empty()).then(|| location.to_owned()),
            ..Answer::default()
        })
    }
}

/// A new listed demo checked once: what the door answers, and the codes.
async fn checked(pages: &Pages) -> (StatusCode, String) {
    let w = world().await;
    let id = w.create(demo("dental", ADDRESS, true)).await.unwrap();
    w.check(pages, Utc::now()).await;
    let failed = w.row(&id).await.1["failed"].as_str().unwrap().to_owned();
    (w.get("/demo/dental").await.0, failed)
}

async fn ready(pages: Pages) -> Pages {
    let got = checked(&pages).await;
    assert_eq!(
        got,
        (StatusCode::FOUND, String::new()),
        "{}",
        pages.front.body
    );
    pages
}

async fn fails_as(pages: Pages, codes: &str) -> Pages {
    let got = checked(&pages).await;
    assert_eq!(
        got,
        (StatusCode::OK, codes.to_owned()),
        "{}",
        pages.front.body
    );
    pages
}

#[tokio::test]
async fn a_ready_demo_has_every_mark() {
    let pages = ready(Pages::new(&ready_page())).await;
    assert_eq!(pages.asked(), ["/", "/privacy"]);
}

#[tokio::test]
async fn without_a_do_not_index_signal_it_is_not_ready() {
    let mut pages = Pages::new(&ready_page());
    pages.front.robots.clear();
    fails_as(pages, "noindex").await;
    // The meta tag alone is a signal.
    let mut pages = Pages::new(&format!(
        "<meta name=\"robots\" content=\"noindex\">{}",
        ready_page()
    ));
    pages.front.robots.clear();
    ready(pages).await;
}

#[tokio::test]
async fn without_the_sample_line_it_is_not_ready() {
    fails_as(Pages::new(PRIVACY), "strip").await;
}

#[tokio::test]
async fn a_telephone_link_makes_it_not_ready() {
    for link in [
        "<a href=\"tel:+982112345678\">تماس</a>",
        "<A HREF=\"TEL:02112345678\">تماس</A>",
        "<a class=\"btn\" href = ' tel:02112345678'>تماس</a>",
        "<a href=tel:02112345678>تماس</a>",
        "<a href=\"&#116;el&#x3a;02112345678\">تماس</a>",
    ] {
        fails_as(Pages::with(link), "phone").await;
    }
}

#[tokio::test]
async fn only_an_answer_that_says_it_keeps_no_visitor_data_is_ready() {
    // The header is enough; no privacy page is needed.
    ready(Pages::new(sample_site::LINE_FA)).await;
    // A working privacy page does not stand in for it.
    for intake in ["", "kept"] {
        let mut pages = Pages::new(&ready_page());
        pages.front.intake = intake.into();
        fails_as(pages, "intake").await;
    }
}

#[tokio::test]
async fn every_link_on_its_own_host_has_to_work() {
    let extra = "<link rel=\"icon\" href=\"/icon.svg\"><a href=\"about#team\">a</a>\
        <a href=\"/blog?page=2&amp;x=1\">b</a><a href=\"#top\">c</a><a href=\"/\">d</a>\
        <a href=\"https://other.example.com/\">e</a><a href=\"mailto:a@example.com\">f</a>\
        <a href=\"https://dental.demo.example.test:8443/x\">g</a><a data-href=\"/none\">h</a>";
    let pages = ready(Pages::with(extra)).await;
    let mut asked = pages.asked();
    asked.sort();
    assert_eq!(
        asked,
        ["/", "/about", "/blog?page=2&x=1", "/icon.svg", "/privacy"]
    );

    let link = "<a href=\"/about\">a</a>";
    for status in [404, 500, 204] {
        fails_as(Pages::with(link).answers("/about", status, ""), "links").await;
    }
    // One redirect on the same host, to an address that answers 200.
    ready(Pages::with(link).answers("/about", 301, "/about-us")).await;
    fails_as(
        Pages::with(link)
            .answers("/about", 302, "/gone")
            .answers("/gone", 404, ""),
        "links",
    )
    .await;
    fails_as(
        Pages::with(link)
            .answers("/about", 302, "/again")
            .answers("/again", 302, "/about-us"),
        "links",
    )
    .await;
    let pages = fails_as(
        Pages::with(link).answers("/about", 302, "https://other.example.com/"),
        "links",
    )
    .await;
    // Only its own host was asked (`asked` refuses any other).
    assert_eq!(pages.asked().len(), 3);
    fails_as(
        Pages::with(link).fails("/about", ProbeFailed::Unreachable),
        "links unreachable",
    )
    .await;

    // More links than are read.
    let many: String = (0..=MAX_LINKS)
        .map(|n| format!("<a href=\"/p{n}\">x</a>"))
        .collect();
    let pages = fails_as(Pages::with(&many), "links").await;
    assert_eq!(pages.asked().len(), MAX_LINKS + 1);
}

#[tokio::test]
async fn a_slow_or_oversized_answer_is_not_ready() {
    let mut pages = Pages::new(&ready_page());
    pages.front.truncated = true;
    fails_as(pages, "too_large").await;

    #[derive(Clone)]
    struct Slow;
    #[async_trait]
    impl DemoProbe for Slow {
        async fn get(&self, _: &str) -> Result<Answer, ProbeFailed> {
            Err(ProbeFailed::Slow)
        }
    }
    let w = world().await;
    let id = w.create(demo("dental", ADDRESS, true)).await.unwrap();
    w.check(&Slow, Utc::now()).await;
    assert_eq!(w.row(&id).await.1["failed"], "slow");
    assert_eq!(w.get("/demo/dental").await.0, StatusCode::OK);
}

#[tokio::test]
async fn a_passed_check_grows_old() {
    let w = world().await;
    w.create(demo("dental", ADDRESS, true)).await.unwrap();
    w.check(&Fake::good(), Utc::now() - Duration::minutes(31))
        .await;
    assert_eq!(w.get("/demo/dental").await.0, StatusCode::OK);
    w.check(&Fake::good(), Utc::now()).await;
    assert_eq!(w.get("/demo/dental").await.0, StatusCode::FOUND);
}

fn refusal(e: CommandError) -> String {
    let res = Problem::from(e).into_response();
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    format!("{res:?}")
}

#[tokio::test]
async fn only_our_own_https_hosts_are_written() {
    let w = world().await;
    for bad in [
        "https://example.com",
        "http://dental.demo.example.test",
        "https://demo.example.test",
        "https://dental.demo.example.test.evil.com",
        "https://dentaldemo.example.test",
        "https://dental.demo.example.test@evil.com",
        "https://u@dental.demo.example.test",
        "https://dental.demo.example.test:8443",
        "https://dental.demo.example.test/x",
    ] {
        for listed in [false, true] {
            let e = w.create(demo("dental", bad, listed)).await.unwrap_err();
            refusal(e);
        }
    }
    let id = w.create(demo("dental", ADDRESS, true)).await.unwrap();
    let e = w
        .set(&id, "address", json!("https://evil.example.com"))
        .await
        .unwrap_err();
    refusal(e);
    assert_eq!(w.row(&id).await.1["address"], ADDRESS);
    // The trade key is a closed form, and one per trade.
    for bad in ["Dental", "dental1", "-dental", "a b", "a_b"] {
        refusal(w.create(demo(bad, ADDRESS, false)).await.unwrap_err());
    }
    refusal(w.create(demo("dental", ADDRESS, false)).await.unwrap_err());
}

#[tokio::test]
async fn visitors_and_agents_write_nothing() {
    let w = world().await;
    for who in [
        actor(ActorKind::Visitor, &[]),
        actor(ActorKind::Agent, &["*:*"]),
    ] {
        let e = w
            .state
            .commands
            .run(
                &Ctx::system(who),
                "fleet_demo.create",
                json!({"data": demo("dental", ADDRESS, true)}),
            )
            .await
            .unwrap_err();
        assert!(
            matches!(
                e,
                CommandError::Forbidden { .. } | CommandError::NeedsApproval
            ),
            "{e:?}"
        );
    }
}

#[tokio::test]
async fn the_door_opens_only_on_a_listed_demo_that_is_up() {
    let w = world().await;
    assert_eq!(w.get("/demo/dental").await.0, StatusCode::NOT_FOUND);
    let id = w.create(demo("dental", ADDRESS, false)).await.unwrap();
    assert_eq!(w.get("/demo/dental").await.0, StatusCode::NOT_FOUND);
    // An unlisted row is not asked.
    let probe = Fake::good();
    w.check(&probe, Utc::now()).await;
    assert!(probe.asked().is_empty());

    // Listed and never checked, even with the result ticked by hand.
    w.set(&id, "listed", json!(true)).await.unwrap();
    refused_as_the_programs(w.set(&id, "check_result", json!("up")).await);
    let (status, headers, body) = w.get("/demo/dental").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers["x-robots-tag"], "noindex");
    assert_eq!(headers[header::CACHE_CONTROL], "no-store");
    assert!(body.contains("/media/still-file-1?w=960"), "{body}");
    assert!(body.contains("این نمونه الان در دسترس نیست"), "{body}");
    assert!(body.contains("ثبت درخواست"), "{body}");

    w.check(&probe, Utc::now()).await;
    assert_eq!(
        probe.asked(),
        [format!("{ADDRESS}/"), format!("{ADDRESS}/privacy")]
    );
    let (status, headers, _) = w.get("/demo/dental?next=https://evil.example").await;
    assert_eq!(status, StatusCode::FOUND);
    assert_eq!(headers[header::LOCATION], format!("{ADDRESS}/"));
    assert_eq!(headers[header::CACHE_CONTROL], "no-store");
    assert_eq!(headers["x-robots-tag"], "noindex");
    assert_eq!(w.get("/demo/other").await.0, StatusCode::NOT_FOUND);

    // Checked again at redirect time: an address changed underneath the
    // commands leads nowhere.
    sqlx::query("UPDATE fleet_fleet_demo SET data = json_set(data, '$.address', ?)")
        .bind("https://evil.example.com")
        .execute(&w.state.pool)
        .await
        .unwrap();
    let (status, headers, _) = w.get("/demo/dental").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(!headers.contains_key(header::LOCATION));

    w.enable(false).await;
    assert_eq!(w.get("/demo/dental").await.0, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_new_address_starts_unchecked() {
    let w = world().await;
    let id = w.create(demo("dental", ADDRESS, true)).await.unwrap();
    w.check(&Fake::good(), Utc::now()).await;
    let other = "https://smile.demo.example.test";
    w.set(&id, "address", json!(other)).await.unwrap();
    assert_eq!(w.get("/demo/dental").await.0, StatusCode::OK);
    let probe = Fake::good();
    w.check(&probe, Utc::now()).await;
    assert_eq!(
        probe.asked(),
        [format!("{other}/"), format!("{other}/privacy")]
    );
    assert_eq!(w.get("/demo/dental").await.0, StatusCode::FOUND);
}

#[tokio::test]
async fn three_failures_put_it_down_and_one_success_up() {
    let w = world().await;
    let id = w.create(demo("dental", ADDRESS, true)).await.unwrap();
    let mut now = Utc::now();
    let mut next = move || {
        now += Duration::minutes(10);
        now
    };
    let status = async |want: StatusCode, result: &str| {
        assert_eq!(w.get("/demo/dental").await.0, want);
        assert_eq!(w.row(&id).await.1["check_result"], result);
    };

    w.check(&Fake::dead(), next()).await;
    status(StatusCode::OK, "never").await;
    let at = next();
    w.check(&Fake::good(), at).await;
    status(StatusCode::FOUND, "up").await;
    // Not due again within ten minutes.
    let early = Fake::dead();
    w.check(&early, at + Duration::minutes(9)).await;
    assert!(early.asked().is_empty());

    for _ in 0..2 {
        w.check(&Fake::dead(), next()).await;
        status(StatusCode::FOUND, "up").await;
    }
    w.check(&Fake::dead(), next()).await;
    status(StatusCode::OK, "down").await;
    w.check(&Fake::good(), next()).await;
    status(StatusCode::FOUND, "up").await;
    // Each result is one logged command.
    let logged: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM event_log WHERE cause = ?")
        .bind(karb_module_fleet::CHECK_CAUSE)
        .fetch_one(&w.state.pool)
        .await
        .unwrap();
    assert_eq!(logged, 6);
}

#[tokio::test]
async fn an_answer_that_does_not_say_it_is_a_sample_is_not_up() {
    let w = world().await;
    w.create(demo("dental", ADDRESS, true)).await.unwrap();
    let mut now = Utc::now();
    let answers = [
        (200, "noindex", PRIVACY.to_owned()),
        (200, "", ready_page()),
        (302, "noindex", ready_page()),
    ];
    for (status, robots, body) in answers {
        now += Duration::minutes(10);
        w.check(&Fake::good(), now).await;
        now += Duration::minutes(10);
        let probe = Fake::new(Some(Answer {
            status,
            robots: robots.into(),
            body,
            ..Answer::default()
        }));
        w.check(&probe, now).await;
        // A redirect is a failure like no answer: it counts towards three.
        let want = if status == 200 {
            StatusCode::OK
        } else {
            StatusCode::FOUND
        };
        assert_eq!(w.get("/demo/dental").await.0, want, "{status} {robots}");
    }
}

#[tokio::test]
async fn a_sample_site_of_this_build_passes_and_another_site_does_not() {
    let w = world().await;
    w.create(demo("dental", ADDRESS, true)).await.unwrap();
    let sample = site(true).await;
    let plain = site(false).await;
    // The footer always links the notice; a page there does not open the door.
    let page = json!({"data": {"slug": "privacy", "title": "حریم خصوصی", "published": true,
                               "doc": {"sections": []}}});
    for s in [&sample, &plain] {
        s.run("page.create", page.clone()).await.unwrap();
    }
    let id: String = sqlx::query_scalar("SELECT id FROM fleet_fleet_demo")
        .fetch_one(&w.state.pool)
        .await
        .unwrap();
    let now = Utc::now();
    w.check(&Served(sample.app.clone()), now).await;
    assert_eq!(w.row(&id).await.1["failed"], "intake");
    assert_eq!(w.get("/demo/dental").await.0, StatusCode::OK);
    sample_site::close_forms(&sample.state).await.unwrap();
    w.check(&Served(sample.app.clone()), now + Duration::minutes(10))
        .await;
    assert_eq!(w.row(&id).await.1["failed"], "");
    assert_eq!(w.get("/demo/dental").await.0, StatusCode::FOUND);
    w.check(&Served(plain.app.clone()), now + Duration::minutes(20))
        .await;
    assert_eq!(w.get("/demo/dental").await.0, StatusCode::OK);
}

#[tokio::test]
async fn a_prospects_site_is_never_listed() {
    let w = world().await;
    w.prospect("clinic-ara").await;
    let address = "https://clinic-ara.demo.example.test";
    let e = w.create(demo("dental", address, true)).await.unwrap_err();
    assert!(matches!(&e, CommandError::Other(_)), "{e:?}");
    refusal(e);
    let id = w.create(demo("dental", address, false)).await.unwrap();
    refusal(w.set(&id, "listed", json!(true)).await.unwrap_err());

    // A customer's site record counts too, by id or domain.
    w.run(
        "fleet_customer_site.create",
        json!({"data": {"site_id": "shop-x", "host_id": "h1",
                        "domain": "Bakery.demo.example.test"}}),
    )
    .await
    .unwrap();
    for name in ["shop-x", "bakery"] {
        let address = format!("https://{name}.demo.example.test");
        refusal(w.create(demo("bakery", &address, true)).await.unwrap_err());
    }
}

#[tokio::test]
async fn a_request_made_after_the_row_closes_the_door() {
    let w = world().await;
    let id = w.create(demo("dental", ADDRESS, true)).await.unwrap();
    w.check(&Fake::good(), Utc::now()).await;
    assert_eq!(w.get("/demo/dental").await.0, StatusCode::FOUND);
    w.prospect("dental").await;
    assert_eq!(w.get("/demo/dental").await.0, StatusCode::NOT_FOUND);
    let probe = Fake::good();
    w.check(&probe, Utc::now() + Duration::minutes(10)).await;
    assert!(probe.asked().is_empty());
    assert_eq!(w.row(&id).await.1["check_result"], "down");
    // The operator can still take it off the list.
    w.set(&id, "listed", json!(false)).await.unwrap();
}

#[tokio::test]
async fn the_probe_follows_no_redirect_reads_a_bounded_body_and_does_not_wait() {
    use axum::routing::get;
    let server = Router::new()
        .route(
            "/moved",
            get(|| async { (StatusCode::FOUND, [(header::LOCATION, "/big")]) }),
        )
        .route(
            "/big",
            get(|| async {
                (
                    [
                        ("x-robots-tag", "noindex"),
                        (sample_site::INTAKE_HEADER, sample_site::INTAKE_DISCARDED),
                    ],
                    "a".repeat(PROBE_BODY_LIMIT + 10_000),
                )
            }),
        )
        .route(
            "/slow",
            get(|| async {
                tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                "late"
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, server).await.unwrap() });
    let probe = HttpProbe::new().unwrap();
    let moved = probe.get(&format!("{base}/moved")).await.unwrap();
    assert_eq!(moved.status, 302);
    let big = probe.get(&format!("{base}/big")).await.unwrap();
    assert_eq!((big.status, big.robots.as_str()), (200, "noindex"));
    assert_eq!(big.body.len(), PROBE_BODY_LIMIT);
    assert!(big.truncated && !moved.truncated);
    assert_eq!(moved.location.as_deref(), Some("/big"));
    assert_eq!(big.intake, sample_site::INTAKE_DISCARDED);
    let impatient = HttpProbe::with_timeout(std::time::Duration::from_millis(200)).unwrap();
    let slow = impatient.get(&format!("{base}/slow")).await;
    assert_eq!(slow.unwrap_err(), ProbeFailed::Slow);
}

#[tokio::test]
async fn a_demo_without_the_header_says_to_switch_on_the_public_sample() {
    let w = world().await;
    let id = w.create(demo("dental", ADDRESS, true)).await.unwrap();
    let mut kept = Pages::new(&ready_page());
    kept.front.intake = String::new();
    w.check(&kept, Utc::now()).await;
    let row = w.row(&id).await.1;
    assert_eq!(row["failed"], "intake");
    let advice = row["advice"].as_str().unwrap();
    assert!(
        advice.contains("در تنظیمات همان سایت «نمونهٔ عمومی» را روشن کنید"),
        "{advice}"
    );
    // A passed check leaves nothing to do.
    w.check(
        &Pages::new(&ready_page()),
        Utc::now() + Duration::minutes(10),
    )
    .await;
    assert_eq!(w.row(&id).await.1["advice"], "");
}

#[tokio::test]
async fn a_ready_demo_without_the_intake_header_at_its_next_check_is_not_linked() {
    let w = world().await;
    let id = w.create(demo("dental", ADDRESS, true)).await.unwrap();
    let mut pages = Pages::new(sample_site::LINE_FA);
    let at = Utc::now();
    w.check(&pages, at).await;
    assert_eq!(w.get("/demo/dental").await.0, StatusCode::FOUND);
    // The switch is turned off: the next answer no longer says it keeps nothing.
    pages.front.intake = String::new();
    w.check(&pages, at + Duration::minutes(10)).await;
    assert_eq!(w.row(&id).await.1["check_result"], "down");
    assert_eq!(w.get("/demo/dental").await.0, StatusCode::OK);
}

/// What a person might save to link a demo that never passed.
#[track_caller]
fn refused_as_the_programs<T: std::fmt::Debug>(out: Result<T, CommandError>) {
    match out {
        Err(CommandError::Invalid(e)) => {
            assert!(e.codes.values().all(|c| c == "field.locked"), "{e:?}");
        }
        other => panic!("not refused: {other:?}"),
    }
}

fn forged(address: &str) -> Value {
    let mut data = demo("dental", address, true);
    data["check_result"] = json!("up");
    data["checked_at"] = json!(Utc::now().to_rfc3339());
    data["advice"] = json!("سالم");
    data["failed"] = json!("phone");
    data["failures"] = json!(2);
    data
}

fn unchecked(row: &Value) -> bool {
    row["check_result"] == "never"
        && row["checked_at"].is_null()
        && row["advice"] == ""
        && row["failed"] == ""
        && row["failures"] == 0
}

#[tokio::test]
async fn a_create_cannot_write_the_checks_fields() {
    let w = world().await;
    let out = w.create(forged(ADDRESS)).await;
    refused_as_the_programs(out);
    let id = w.create(demo("dental", ADDRESS, true)).await.unwrap();
    let row = w.row(&id).await.1;
    assert!(unchecked(&row), "{row}");
    assert_eq!(w.get("/demo/dental").await.0, StatusCode::OK);
}

#[tokio::test]
async fn an_update_keeps_the_checks_own_result() {
    let w = world().await;
    let id = w.create(demo("dental", ADDRESS, true)).await.unwrap();
    // Before any check, nothing to change.
    let out = w.set(&id, "check_result", json!("up")).await;
    refused_as_the_programs(out);
    assert!(unchecked(&w.row(&id).await.1));
    w.check(&Fake::dead(), Utc::now()).await;
    let checked = w.row(&id).await.1;
    for (field, value) in [
        ("check_result", json!("up")),
        ("checked_at", json!("2030-01-01T00:00:00Z")),
        ("advice", json!("سالم")),
        ("failed", json!("")),
        ("failures", json!(0)),
    ] {
        let out = w.set(&id, field, value).await;
        refused_as_the_programs(out);
        assert_eq!(w.row(&id).await.1, checked, "{field}");
    }
    assert_eq!(w.get("/demo/dental").await.0, StatusCode::OK);
}

#[tokio::test]
async fn a_new_address_clears_the_result_for_good() {
    let w = world().await;
    let id = w.create(demo("dental", ADDRESS, true)).await.unwrap();
    w.check(&Fake::good(), Utc::now()).await;
    assert_eq!(w.get("/demo/dental").await.0, StatusCode::FOUND);
    // The form sends the old pass along with the new address.
    let other = ADDRESS.replace("dental", "dental-two");
    w.set(&id, "address", json!(other)).await.unwrap();
    let row = w.row(&id).await.1;
    assert!(unchecked(&row), "{row}");
    assert_eq!(w.get("/demo/dental").await.0, StatusCode::OK);
    w.set(&id, "address", json!(ADDRESS)).await.unwrap();
    assert!(unchecked(&w.row(&id).await.1));
    assert_eq!(w.get("/demo/dental").await.0, StatusCode::OK);
}

/// What the check and a new address leave: the row, byte for byte, and the
/// log's event names.
#[tokio::test]
async fn a_check_and_a_new_address_leave_these_rows() {
    let w = world().await;
    let id = w.create(demo("dental", ADDRESS, true)).await.unwrap();
    let text = async || {
        sqlx::query_scalar::<_, String>("SELECT data FROM fleet_fleet_demo WHERE id = ?")
            .bind(&id)
            .fetch_one(&w.state.pool)
            .await
            .unwrap()
    };
    let at = "2026-12-11T10:00:00Z".parse().unwrap();
    w.check(&Fake::dead(), at).await;
    let dead = "{\"address\":\"https://dental.demo.example.test\",\"advice\":\"سایت پاسخ نداد؛ روشن بودن سایت و درستی نشانی را بررسی کنید.\",\
        \"check_result\":\"never\",\"checked_at\":\"2026-12-11T10:00:00.000Z\",\"failed\":\"unreachable\",\"failures\":1,\
        \"listed\":true,\"still\":\"still-file-1\",\"title\":\"نمونهٔ دندان‌پزشکی\",\"trade\":\"dental\"}";
    assert_eq!(text().await, dead);
    w.set(&id, "address", json!(ADDRESS.replace("dental", "two")))
        .await
        .unwrap();
    let moved = "{\"address\":\"https://two.demo.example.test\",\"advice\":\"\",\"check_result\":\"never\",\
        \"checked_at\":null,\"failed\":\"\",\"failures\":0,\"listed\":true,\"still\":\"still-file-1\",\
        \"title\":\"نمونهٔ دندان‌پزشکی\",\"trade\":\"dental\"}";
    assert_eq!(text().await, moved);
    let events: Vec<String> =
        sqlx::query_scalar("SELECT event FROM event_log WHERE entity_id = ? ORDER BY seq")
            .bind(&id)
            .fetch_all(&w.state.pool)
            .await
            .unwrap();
    assert_eq!(
        events.join(" "),
        "fleet_demo.created fleet_demo.updated fleet_demo.updated"
    );
}

/// A question that cannot be read is no "nobody's": the listing is refused.
#[tokio::test]
async fn a_row_that_is_no_json_refuses_a_listing() {
    let w = world().await;
    let id = w.create(demo("dental", ADDRESS, false)).await.unwrap();
    // The table's indexes read into a row and refuse such a one themselves;
    // they go first, as on a database where one got in without them.
    let indexes: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM sqlite_master
          WHERE type = 'index' AND tbl_name = 'fleet_fleet_customer_site' AND sql IS NOT NULL",
    )
    .fetch_all(&w.state.pool)
    .await
    .unwrap();
    for name in indexes {
        sqlx::query(sqlx::AssertSqlSafe(format!("DROP INDEX {name}")))
            .execute(&w.state.pool)
            .await
            .unwrap();
    }
    sqlx::query(
        "INSERT INTO fleet_fleet_customer_site (id, version, data, search_key, created_at, updated_at)
         VALUES ('broken', 1, 'not json', '', '2026-12-01', '2026-12-01')",
    )
    .execute(&w.state.pool)
    .await
    .unwrap();
    let refused = w.set(&id, "listed", json!(true)).await;
    assert!(refused.is_err(), "{refused:?}");
    assert_eq!(w.row(&id).await.1["listed"], false);
}

/// With the module off the door is like any address the site does not have:
/// the owner's list of old addresses is asked.
#[cfg(feature = "redirects")]
#[tokio::test]
async fn a_door_of_a_switched_off_module_follows_an_old_address() {
    let w = world().await;
    w.run(
        "redirects_rule.create",
        json!({"data": {"from": "/demo/dental", "to": "/about", "kind": "moved"}}),
    )
    .await
    .unwrap();
    w.enable(false).await;
    let (status, headers, body) = w.get("/demo/dental").await;
    assert_eq!(status, StatusCode::MOVED_PERMANENTLY, "{body}");
    assert_eq!(headers[header::LOCATION], "/about");
}

/// The module's job is what runs the check on a control room.
#[tokio::test]
async fn the_modules_job_runs_the_check() {
    let w = world().await;
    sqlx::query(
        "UPDATE job_state SET paused = 0, next_due_at = '2000-01-01T00:00:00.000Z'
          WHERE name = 'fleet.demo_check'",
    )
    .execute(&w.state.pool)
    .await
    .unwrap();
    w.state
        .jobs
        .run_due_in(karb_core::jobs::Lane::Heavy)
        .await
        .unwrap();
    let outcome: Option<String> =
        sqlx::query_scalar("SELECT last_outcome FROM job_state WHERE name = 'fleet.demo_check'")
            .fetch_one(&w.state.pool)
            .await
            .unwrap();
    assert_eq!(outcome.as_deref(), Some("ok"));
}

/// F's law (`core/tests/timed_jobs.rs`): the first listed demo holds what the
/// record no longer takes, so its result can't be saved; the next one is
/// checked all the same. Not counted yet, and the job doesn't fail when none
/// went.
#[tokio::test]
async fn one_demo_that_cannot_be_saved_holds_no_other_back() {
    let w = world().await;
    let odd = w.create(demo("a-odd", &format!("https://a.{ZONE}"), true));
    let sound = w.create(demo("b-sound", &format!("https://b.{ZONE}"), true));
    let (odd, sound) = (odd.await, sound.await);
    let (odd, sound) = (odd.unwrap(), sound.unwrap());
    sqlx::query("UPDATE fleet_fleet_demo SET data = json_set(data, '$.title', 5) WHERE id = ?")
        .bind(&odd)
        .execute(&w.state.pool)
        .await
        .unwrap();
    w.check(&Fake::good(), Utc::now()).await;
    assert!(
        w.row(&odd).await.1["checked_at"]
            .as_str()
            .unwrap_or("")
            .is_empty()
    );
    assert!(
        !w.row(&sound).await.1["checked_at"]
            .as_str()
            .unwrap_or("")
            .is_empty()
    );
}
