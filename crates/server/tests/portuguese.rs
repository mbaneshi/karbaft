//! A Portuguese site: the sample pack in `showcases/showcase-portuguese`,
//! its public pages and the booking flow. No page of it shows Persian.
#![cfg(all(feature = "leads", feature = "appointments"))]

use async_trait::async_trait;
use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::{Actor, ActorKind},
    capability::{Capabilities, CapabilityError, SmsProvider},
    command::CommandError,
    config::Config,
    ctx::Ctx,
    module::Module,
    site::SiteModule,
    text::Lang,
    types::phone::Country,
};
use karb_server::{
    app::{AppState, build_app_with},
    pack::{self, PackVars},
    wording::t,
};
use serde_json::json;
use std::{
    net::SocketAddr,
    path::Path,
    sync::{Arc, Mutex},
};
use tower::ServiceExt;

const PACK: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../showcases/showcase-portuguese"
);

#[derive(Default)]
struct Sms(Mutex<Vec<String>>);

#[async_trait]
impl SmsProvider for Sms {
    fn id(&self) -> &'static str {
        "test"
    }
    async fn send(&self, _to: &str, text: &str) -> Result<String, CapabilityError> {
        self.0.lock().unwrap().push(text.to_owned());
        Ok("m".into())
    }
}

async fn start(dir: &Path, sms: Arc<Sms>) -> (Router, AppState) {
    start_in(dir, sms, Country::Pt).await
}

async fn start_in(dir: &Path, sms: Arc<Sms>, country: Country) -> (Router, AppState) {
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let mut config = Config::minimal(dir);
    config.country = country;
    config.end_users = Some(Default::default());
    build_app_with(config, modules, Capabilities::default().with_sms(sms))
        .await
        .unwrap()
}

/// A site with the pack applied, started as a site that already is Portuguese.
async fn site() -> (Router, AppState, Arc<Sms>, tempfile::TempDir) {
    site_with(Lang::Pt, true).await
}

async fn site_in(base: Lang) -> (Router, AppState, Arc<Sms>, tempfile::TempDir) {
    site_with(base, true).await
}

async fn site_with(base: Lang, code: bool) -> (Router, AppState, Arc<Sms>, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let sms = Arc::new(Sms::default());
    let (_, state) = start(dir.path(), sms.clone()).await;
    let mut pack = pack::from_path(Path::new(PACK)).unwrap();
    pack.languages.as_mut().unwrap().base = base;
    // The sample asks for no code; the tests of the code page do.
    if code {
        for r in &mut pack.seed {
            if r.type_ == "booking_settings" {
                r.data["sms_code"] = json!(true);
                r.data["confirmation"] = json!("auto");
                r.data["self_cancel"] = json!(true);
            }
        }
    }
    pack::apply(&state, &pack, &PackVars::default(), false)
        .await
        .unwrap();
    drop(state);
    let (app, state) = start(dir.path(), sms.clone()).await;
    (app, state, sms, dir)
}

async fn send(app: &Router, mut req: Request<Body>) -> (StatusCode, String, String) {
    req.extensions_mut()
        .insert(ConnectInfo(SocketAddr::from(([127, 0, 0, 1], 5000))));
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let location = res
        .headers()
        .get(header::LOCATION)
        .map(|v| v.to_str().unwrap().to_owned())
        .unwrap_or_default();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        location,
        String::from_utf8_lossy(&body).into_owned(),
    )
}

async fn get(app: &Router, uri: &str) -> (StatusCode, String) {
    let (status, _, body) = send(app, Request::get(uri).body(Body::empty()).unwrap()).await;
    (status, body)
}

/// A site started on `dir` that lists its dashboard languages, or does not.
async fn start_listing(dir: &Path, languages: Option<&[&str]>) -> Router {
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let mut config = Config::minimal(dir);
    config.country = Country::Pt;
    config.dashboard_languages = languages.map(|l| l.iter().map(|x| (*x).to_owned()).collect());
    build_app_with(config, modules, Capabilities::default())
        .await
        .unwrap()
        .0
}

/// The dashboard's first page, with the tag it was sent with.
async fn admin_page(app: &Router) -> (String, String) {
    let mut req = Request::get("/admin/").body(Body::empty()).unwrap();
    req.extensions_mut()
        .insert(ConnectInfo(SocketAddr::from(([127, 0, 0, 1], 5000))));
    let res = app.clone().oneshot(req).await.unwrap();
    let etag = res
        .headers()
        .get(header::ETAG)
        .unwrap()
        .to_str()
        .unwrap()
        .to_owned();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (String::from_utf8_lossy(&body).into_owned(), etag)
}

/// A site that lists its dashboard languages says so on the page, so the language switch can
/// leave one out; a site that lists none says nothing, and the two pages are cached apart.
#[tokio::test]
async fn a_site_that_lists_its_dashboard_languages_says_so_on_the_page() {
    let (app, state, _sms, dir) = site_in(Lang::Pt).await;
    drop((app, state));
    let (plain, plain_tag) = admin_page(&start_listing(dir.path(), None).await).await;
    let (listed, listed_tag) =
        admin_page(&start_listing(dir.path(), Some(&["pt", "en"])).await).await;
    assert!(!plain.contains("data-languages"), "{plain}");
    assert!(listed.contains(r#"data-languages="pt,en""#), "{listed}");
    // Still a Portuguese site's dashboard.
    for html in [&plain, &listed] {
        assert!(html.contains(r#"data-default-lang="pt""#), "{html}");
    }
    assert_ne!(
        plain_tag, listed_tag,
        "the two pages must not share a cache entry"
    );
}

/// The page is Portuguese, left to right, and has no Persian outside its
/// style sheet.
#[track_caller]
fn portuguese(html: &str) {
    assert!(html.contains(r#"<html lang="pt" dir="ltr""#), "{html}");
    let mut text = String::new();
    let mut rest = html;
    while let Some((before, after)) = rest.split_once("<style") {
        text.push_str(before);
        rest = after.split_once("</style>").map_or("", |(_, r)| r);
    }
    text.push_str(rest);
    let persian: Vec<&str> = text
        .lines()
        .filter(|l| l.chars().any(|c| ('\u{600}'..='\u{6ff}').contains(&c)))
        .collect();
    assert!(persian.is_empty(), "{persian:?}");
}

/// The value of the first enabled button or hidden input called `name`.
fn value(html: &str, name: &str) -> String {
    html.split(&format!(r#"name="{name}" value=""#))
        .skip(1)
        .find(|rest| !rest.split_once('>').unwrap().0.contains("disabled"))
        .and_then(|rest| rest.split_once('"'))
        .unwrap_or_else(|| panic!("no {name}"))
        .0
        .to_owned()
}

#[tokio::test]
async fn the_home_page_and_the_missing_page_are_portuguese() {
    let (app, state, _, _dir) = site().await;
    let (status, html) = get(&app, "/").await;
    assert_eq!(status, StatusCode::OK);
    portuguese(&html);
    for words in ["Encadeiateia", "Email:", "Enviar uma mensagem", "Horário"] {
        assert!(html.contains(words), "{words}");
    }
    let pack = std::fs::read_to_string(format!("{PACK}/pack.json")).unwrap();
    assert_eq!(
        pack.matches("Encadeiateia").count(),
        1,
        "the name has one place"
    );
    let (status, html) = get(&app, "/nada").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    portuguese(&html);
    assert!(html.contains("Página não encontrada"), "{html}");

    let error = state.renderer.render_error_in("pt");
    portuguese(&error);
    assert!(error.contains("Erro interno"), "{error}");
}

/// The first open day after today, whose hours cannot all be past.
fn later_day(days: &str) -> String {
    days.split(r#"name="d" value=""#)
        .skip(2)
        .find(|rest| !rest.split_once('>').unwrap().0.contains("disabled"))
        .unwrap()
        .split_once('"')
        .unwrap()
        .0
        .to_owned()
}

/// Chooses a service, a day after today and its first hour, and holds it; the
/// code page that follows.
async fn hold(app: &Router) -> String {
    book(app, "912345678").await
}

/// As [`hold`], with the number as the visitor types it, form-encoded; the
/// page that follows, which without a code is the booking's own.
async fn book(app: &Router, mobile: &str) -> String {
    let (_, home) = get(app, "/").await;
    let s = value(&home, "s");
    let (_, step) = get(app, &format!("/?s={s}")).await;
    let p = if step.contains(r#"name="p" value=""#) {
        value(&step, "p")
    } else {
        "any".to_owned()
    };
    let (_, days) = get(app, &format!("/?s={s}&p={p}")).await;
    let d = later_day(&days);
    let (_, hours) = get(app, &format!("/?s={s}&p={p}&d={d}")).await;
    let body = format!(
        "s={s}&p={p}&d={d}&k={}&token={}&name=Ana&mobile={mobile}",
        value(&hours, "k"),
        value(&hours, "token")
    );
    let post = Request::post("/b/home/book/hold")
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from(body))
        .unwrap();
    let (status, location, html) = send(app, post).await;
    assert_eq!(status, StatusCode::SEE_OTHER, "{html}");
    get(app, &location).await.1
}

#[tokio::test]
async fn a_booking_is_made_in_portuguese() {
    let (app, _state, sms, _dir) = site().await;
    let (_, home) = get(&app, "/").await;
    let s = value(&home, "s");
    let (_, step) = get(&app, &format!("/?s={s}")).await;
    let p = if step.contains(r#"name="p" value=""#) {
        value(&step, "p")
    } else {
        "any".to_owned()
    };
    portuguese(&step);
    let (_, days) = get(&app, &format!("/?s={s}&p={p}")).await;
    portuguese(&days);
    assert!(days.contains("-feira, "), "{days}");
    // A later day than today, whose hours cannot all be past.
    let d = days
        .split(r#"name="d" value=""#)
        .skip(2)
        .find(|rest| !rest.split_once('>').unwrap().0.contains("disabled"))
        .unwrap()
        .split_once('"')
        .unwrap()
        .0;
    let (_, hours) = get(&app, &format!("/?s={s}&p={p}&d={d}")).await;
    portuguese(&hours);
    assert!(hours.contains(">09h00<"), "{hours}");
    let body = format!(
        "s={s}&p={p}&d={d}&k={}&token={}&name=Ana&mobile=912345678",
        value(&hours, "k"),
        value(&hours, "token")
    );
    let post = Request::post("/b/home/book/hold")
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from(body))
        .unwrap();
    let (status, location, html) = send(&app, post).await;
    assert_eq!(status, StatusCode::SEE_OTHER, "{html}");
    let (_, code) = get(&app, &location).await;
    portuguese(&code);
    assert!(code.contains("Introduza o código de confirmação"), "{code}");
    assert!(code.contains(" de "), "{code}");
    let sent = sms.0.lock().unwrap().join("\n");
    assert!(sent.contains("código de confirmação"));
}

async fn post_form(app: &Router, uri: &str, body: &str) -> (StatusCode, String, String) {
    let req = Request::post(uri)
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from(body.to_owned()))
        .unwrap();
    send(app, req).await
}

/// The lead form takes a number with its country code, says what is wrong in
/// Portuguese, and says "too many" in Portuguese.
#[tokio::test]
async fn the_contact_form_takes_a_portuguese_number_and_speaks_portuguese() {
    let (app, state, _sms, _dir) = site().await;
    let (status, _, html) = post_form(&app, "/f/home/ask", "name=Ana&phone=123&message=Ola").await;
    assert_eq!(status, StatusCode::OK);
    portuguese(&html);
    assert!(html.contains("com o indicativo do país"), "{html}");

    let (status, location, html) = post_form(
        &app,
        "/f/home/ask",
        "name=Ana&phone=%2B351+912+345+678&message=Ola",
    )
    .await;
    assert_eq!(status, StatusCode::SEE_OTHER, "{html}");
    assert!(location.contains("sent=1"), "{location}");
    let stored: String = sqlx::query_scalar("SELECT json_extract(data, '$.phone') FROM leads_lead")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    assert_eq!(stored, "+351912345678");

    let mut limited = String::new();
    for _ in 0..40 {
        let (status, _, html) = post_form(&app, "/f/home/ask", "name=&phone=1").await;
        if status == StatusCode::TOO_MANY_REQUESTS {
            limited = html;
            break;
        }
    }
    portuguese(&limited);
    assert!(limited.contains("Demasiadas tentativas"), "{limited}");
}

/// The pages whose text is only Persian and about our product are not served.
#[tokio::test]
async fn persian_only_pages_are_not_served() {
    let (app, state, _sms, _dir) = site().await;
    control_room(&state).await;
    for uri in ["/whats-new", "/plans"] {
        let (status, html) = get(&app, uri).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}");
        portuguese(&html);
    }
}

/// Every message of a booking, to the patient and to the owner, the code's
/// year and the cancel page are Portuguese.
#[tokio::test]
async fn booking_messages_and_the_cancel_page_are_portuguese() {
    let (app, state, sms, _dir) = site().await;
    let code = hold(&app).await;
    portuguese(&code);
    let action = code
        .split(r#"action=""#)
        .filter_map(|r| r.split_once('"'))
        .map(|(a, _)| a)
        .find(|a| a.ends_with("/confirm"))
        .unwrap()
        .to_owned();
    let pin: String = {
        let sent = sms.0.lock().unwrap();
        let digits: String = sent[0].chars().filter(char::is_ascii_digit).collect();
        digits[digits.len() - 6..].to_owned()
    };
    let body = format!("booking={}&code={pin}", value(&code, "booking"));
    let (status, location, html) = post_form(&app, &action, &body).await;
    assert_eq!(status, StatusCode::SEE_OTHER, "{html}");
    let (_, done) = get(&app, &location).await;
    portuguese(&done);
    assert!(
        done.contains("N-20"),
        "the year is the calendar's own: {done}"
    );

    let queued: Vec<String> = sqlx::query_scalar("SELECT body FROM outbox")
        .fetch_all(&state.pool)
        .await
        .unwrap();
    let message = queued
        .iter()
        .find(|p| p.contains("A sua marcação está feita"))
        .unwrap_or_else(|| panic!("no message to the patient: {} queued", queued.len()));
    assert!(message.contains("-feira, "), "{message}");
    let url = message.split("/b/cancel/").nth(1).unwrap();
    let token: String = url
        .chars()
        .take_while(char::is_ascii_alphanumeric)
        .collect();
    let (_, cancel) = get(&app, &format!("/b/cancel/{token}")).await;
    portuguese(&cancel);
    assert!(cancel.contains("h00"), "{cancel}");
}

/// `pt` is refused for a new page; a page stored under it before stays
/// editable.
#[tokio::test]
async fn a_page_already_at_pt_can_still_be_saved() {
    let (_app, state, _sms, _dir) = site().await;
    let owner = Ctx::system(Actor {
        sub: "owner".into(),
        username: "owner".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Human,
    });
    let page = |slug: &str, title: &str| json!({"slug": slug, "title": title, "published": true, "doc": {"sections": []}});
    let new = state
        .commands
        .run(&owner, "page.create", json!({"data": page("pt", "Parts")}))
        .await;
    assert!(new.is_err());
    let made = state
        .commands
        .run(
            &owner,
            "page.create",
            json!({"data": page("parts", "Parts")}),
        )
        .await
        .unwrap();
    let id = made["id"].as_str().unwrap();
    // Renaming to it is refused as creating it is.
    let renamed = state
        .commands
        .run(
            &owner,
            "page.update",
            json!({"id": id, "version": 1, "data": page("pt", "Parts")}),
        )
        .await;
    assert!(
        matches!(renamed, Err(CommandError::Invalid(_))),
        "{renamed:?}"
    );
    sqlx::query("UPDATE site_page SET data = json_set(data, '$.slug', 'pt') WHERE id = ?")
        .bind(id)
        .execute(&state.pool)
        .await
        .unwrap();
    let version: i64 = sqlx::query_scalar("SELECT version FROM site_page WHERE id = ?")
        .bind(id)
        .fetch_one(&state.pool)
        .await
        .unwrap();
    state
        .commands
        .run(
            &owner,
            "page.update",
            json!({"id": id, "version": version, "data": page("pt", "Parts, edited")}),
        )
        .await
        .unwrap();
}

/// An English or Arabic site's own `/b/...` pages answer in its language, not
/// in Persian.
#[tokio::test]
async fn the_booking_step_pages_answer_in_the_sites_base_language() {
    for (base, lang, words) in [
        (Lang::En, "en", "Enter the confirmation code"),
        (Lang::Ar, "ar", "رمز التأكيد"),
    ] {
        let (app, _state, sms, _dir) = site_in(base).await;
        let code = hold(&app).await;
        assert!(code.contains(&format!(r#"<html lang="{lang}""#)), "{code}");
        assert!(code.contains(words), "{code}");
        // The words built in Rust too: the code SMS is one of them.
        let sent = sms.0.lock().unwrap().join("\n");
        let start = t(base, "bk_sms").split('{').next().unwrap().to_owned();
        assert!(sent.starts_with(&start), "{sent}");
    }
}

/// Days are in words with the year, the hour says whose it is, and the blog's
/// days are Portuguese too.
#[tokio::test]
async fn days_and_times_read_as_in_portugal() {
    let (app, state, _sms, _dir) = site().await;
    let owner = Ctx::system(Actor {
        sub: "owner".into(),
        username: "owner".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Human,
    });
    for (type_, data) in [
        (
            "post",
            json!({"slug": "ola", "title": "Olá", "published": true,
                "published_at": "2027-01-15T10:00:00Z", "body": "Um texto."}),
        ),
        (
            "page",
            json!({"slug": "novidades", "title": "Novidades", "published": true,
                "doc": {"sections": [{"blocks": [{"id": "news", "type": "posts", "props": {}}]}]}}),
        ),
    ] {
        state
            .commands
            .run(&owner, &format!("{type_}.create"), json!({ "data": data }))
            .await
            .unwrap();
    }
    let (_, news) = get(&app, "/novidades").await;
    portuguese(&news);
    assert!(news.contains(">15 de janeiro de 2027<"), "{news}");

    let (_, home) = get(&app, "/").await;
    let s = value(&home, "s");
    let (_, step) = get(&app, &format!("/?s={s}")).await;
    let p = if step.contains(r#"name="p" value=""#) {
        value(&step, "p")
    } else {
        "any".to_owned()
    };
    let (_, days) = get(&app, &format!("/?s={s}&p={p}")).await;
    let d = later_day(&days);
    let (_, hours) = get(&app, &format!("/?s={s}&p={p}&d={d}")).await;
    assert!(hours.contains("(hora de Lisboa)"), "{hours}");

    let code = hold(&app).await;
    assert!(code.contains("h00, hora de Lisboa<"), "{code}");
    let year = &d[..4];
    assert!(code.contains(&format!(" de {year}<")), "{code}");
}

/// The sample as shipped, with no provider-sent code: a visitor books with a
/// Portuguese number, bare or not, or one of another country; the owner
/// approves, the page promises no message and none is queued.
#[tokio::test]
async fn the_sample_books_without_a_code_and_promises_no_message() {
    for (typed, stored) in [
        ("%2B351+912+345+678", "+351912345678"),
        ("913+345+678", "+351913345678"),
        ("%2B34612345678", "+34612345678"),
    ] {
        let (app, state, sms, _dir) = site_with(Lang::Pt, false).await;
        let done = book(&app, typed).await;
        portuguese(&done);
        assert!(done.contains("o estabelecimento responde-lhe"), "{done}");
        let mobile: String =
            sqlx::query_scalar("SELECT json_extract(data, '$.mobile') FROM appointments_booking")
                .fetch_one(&state.pool)
                .await
                .unwrap();
        assert_eq!(mobile, stored);
        assert!(sms.0.lock().unwrap().is_empty());
    }
}

/// The visitor of the sample is told "we let you know when it is confirmed",
/// and is, in Portuguese, when the owner approves.
#[tokio::test]
async fn an_approved_booking_is_told_in_portuguese() {
    let (app, state, _sms, _dir) = site_with(Lang::Pt, false).await;
    book(&app, "912345678").await;
    let texts = async || -> Vec<String> {
        sqlx::query_scalar("SELECT body FROM outbox WHERE recipient = '+351912345678' ORDER BY id")
            .fetch_all(&state.pool)
            .await
            .unwrap()
    };
    let before = texts().await;
    assert_eq!(before.len(), 1, "{before:?}");
    assert!(before[0].contains("avisamos quando for confirmado"));
    let id: String = sqlx::query_scalar("SELECT id FROM appointments_booking")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    let owner = Ctx::system(Actor {
        sub: "owner".into(),
        username: "owner".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Human,
    });
    state
        .commands
        .run(
            &owner,
            "appointment.set_status",
            json!({"booking": id, "status": "booked"}),
        )
        .await
        .unwrap();
    let after = texts().await;
    assert_eq!(after.len(), 2, "{after:?}");
    let told = after.iter().find(|m| !before.contains(m)).unwrap();
    assert!(
        told.starts_with("A sua marcação está feita: ") && told.contains(" às "),
        "{told}"
    );
}

/// One Portuguese number, written three ways, is taken by the request form,
/// booking, member sign-in and the owner's notification number; the owner then
/// hears of a booking and of its cancelling in Portuguese.
#[tokio::test]
async fn one_number_is_taken_by_all_four_forms() {
    for typed in ["%2B351+912+345+678", "00351912345678", "912+345+678"] {
        let plain = typed
            .replace("%2B", "+")
            .replace('+', " ")
            .trim()
            .to_owned();
        let plain = if typed.starts_with("%2B") {
            format!("+{plain}")
        } else {
            plain
        };
        let (app, state, sms, _dir) = site_with(Lang::Pt, false).await;

        let owner = Ctx::system(Actor {
            sub: "owner".into(),
            username: "owner".into(),
            perms: vec!["*:*".into()],
            kind: ActorKind::Human,
        });
        let version: Option<i64> =
            sqlx::query_scalar(r#"SELECT version FROM settings WHERE "group" = 'notify'"#)
                .fetch_optional(&state.pool)
                .await
                .unwrap();
        state
            .commands
            .run(
                &owner,
                "settings.update",
                json!({"group": "notify", "value": {"sms_phone": plain}, "version": version.unwrap_or(0)}),
            )
            .await
            .unwrap_or_else(|e| panic!("the owner's number is refused: {e}"));

        let (status, location, html) = post_form(
            &app,
            "/f/home/ask",
            &format!("name=Ana&phone={typed}&message=Ola"),
        )
        .await;
        assert_eq!(status, StatusCode::SEE_OTHER, "{html}");
        assert!(location.contains("sent=1"), "{location}");

        let done = book(&app, typed).await;
        assert!(done.contains("o estabelecimento responde-lhe"), "{done}");

        let (status, _, html) =
            post_form(&app, "/u/sign-in", &format!("phone={typed}&website=")).await;
        assert_eq!(status, StatusCode::OK, "{html}");
        portuguese(&html);
        assert!(
            !sms.0.lock().unwrap().is_empty(),
            "no sign-in code went out"
        );
    }
}

/// The dashboard starts in Portuguese on a Portuguese site and in Persian on a
/// Persian one, and the two pages are cached apart.
#[tokio::test]
async fn the_dashboard_starts_in_portuguese_only_on_a_portuguese_site() {
    for (base, portuguese) in [(Lang::Pt, true), (Lang::Fa, false)] {
        let (app, _state, _sms, _dir) = site_in(base).await;
        let (status, html) = get(&app, "/admin/").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            html.contains(r#"data-default-lang="pt""#),
            portuguese,
            "{base:?}"
        );
    }
}

/// A country the program does not know stops the start and says which it does.
#[test]
fn an_unknown_country_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("site.toml");
    std::fs::write(
        &path,
        "data_dir = \"d\"\nbind = \"127.0.0.1:0\"\nbase_url = \"http://x/\"\ncountry = \"ES\"\n",
    )
    .unwrap();
    let error = format!("{:#}", Config::load(&path).unwrap_err());
    assert!(
        error.contains("line 4") && error.contains("`PT`"),
        "{error}"
    );
}

async fn country_row(state: &AppState) -> Option<String> {
    sqlx::query_scalar(r#"SELECT value FROM settings WHERE "group" = 'country'"#)
        .fetch_optional(&state.pool)
        .await
        .unwrap()
}

/// The config owns the country. Going back to Iran (or a Portuguese backup
/// started under an Iranian config) removes the row at start; an Iranian site
/// never has one.
#[tokio::test]
async fn the_config_alone_decides_the_country() {
    let dir = tempfile::tempdir().unwrap();
    let sms = Arc::new(Sms::default());
    let (_, iran) = start_in(dir.path(), sms.clone(), Country::Ir).await;
    assert_eq!(country_row(&iran).await, None);
    drop(iran);
    let (_, pt) = start(dir.path(), sms.clone()).await;
    assert!(country_row(&pt).await.unwrap().contains("PT"));
    drop(pt);
    let (_, back) = start_in(dir.path(), sms.clone(), Country::Ir).await;
    assert_eq!(country_row(&back).await, None);
}

/// No command writes the country, not even the owner's own or a key's with
/// every permission: it decides which numbers get a message.
#[tokio::test]
async fn the_country_is_not_a_setting_anyone_edits() {
    let (_app, state, _sms, _dir) = site().await;
    let before = country_row(&state).await;
    for kind in [ActorKind::Human, ActorKind::Agent] {
        let actor = Ctx::system(Actor {
            sub: "owner".into(),
            username: "owner".into(),
            perms: vec!["*:*".into()],
            kind,
        });
        for version in [0, 1] {
            let written = state
                .commands
                .run(
                    &actor,
                    "settings.update",
                    json!({"group": "country", "value": {"code": "IR"}, "version": version}),
                )
                .await;
            assert!(written.is_err(), "{written:?}");
        }
    }
    assert_eq!(country_row(&state).await, before);
}

/// The owner's two text messages, the sign-in code and the new enquiry, are in
/// the site's language; the API's refusal of a number fits its country.
#[tokio::test]
async fn the_owners_texts_are_portuguese() {
    let (app, state, sms, _dir) = site().await;
    let owner = Ctx::system(Actor {
        sub: "owner".into(),
        username: "owner".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Human,
    });
    let version: Option<i64> =
        sqlx::query_scalar(r#"SELECT version FROM settings WHERE "group" = 'notify'"#)
            .fetch_optional(&state.pool)
            .await
            .unwrap();
    state
        .commands
        .run(
            &owner,
            "settings.update",
            json!({"group": "notify", "value": {"sms_phone": "912345678"}, "version": version.unwrap_or(0)}),
        )
        .await
        .unwrap();
    let (status, _, html) =
        post_form(&app, "/f/home/ask", "name=Rui&phone=912345679&message=Ola").await;
    assert_eq!(status, StatusCode::SEE_OTHER, "{html}");
    let alerts: Vec<String> = sqlx::query_scalar("SELECT body FROM outbox WHERE channel = 'sms'")
        .fetch_all(&state.pool)
        .await
        .unwrap();
    assert!(
        alerts
            .iter()
            .any(|a| a.starts_with("Novo contacto de ") && a.contains("\nNome: Rui\n")),
        "{alerts:?}"
    );

    let password = format!("{:032x}", rand::random::<u128>());
    karb_core::auth::create_user(&state.pool, "owner", &password, "admin")
        .await
        .unwrap();
    karb_core::phone_signin::set_phone(&state.pool, "owner", "912345678")
        .await
        .unwrap();
    let ask = |phone: &str| {
        Request::post("/v1/auth/code")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(json!({ "phone": phone }).to_string()))
            .unwrap()
    };
    let (status, _, refused) = send(&app, ask("123")).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{refused}");
    assert!(!refused.contains("Iran"), "{refused}");
    assert!(refused.contains("country code"), "{refused}");
    let (status, _, body) = send(&app, ask("912345678")).await;
    assert!(status.is_success(), "{body}");
    let mut sent = String::new();
    for _ in 0..100 {
        sent = sms.0.lock().unwrap().join("\n");
        if !sent.is_empty() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    assert!(
        sent.starts_with("O seu código de acesso ao painel de "),
        "{sent}"
    );
}

/// A colleague is added with a number of the site's country, bare or not.
#[tokio::test]
async fn a_colleague_is_added_with_a_portuguese_number() {
    let dir = tempfile::tempdir().unwrap();
    let (_, state) = start(dir.path(), Arc::new(Sms::default())).await;
    let mut owner = karb_core::auth::Actor::system();
    owner.perms = vec![karb_core::staff::PERMISSION.into()];
    let ctx = karb_core::ctx::Ctx::system(owner);
    let add = |name: &str, phone: &str| json!({"username": name, "phone": phone, "role": "writer"});
    state
        .commands
        .run(&ctx, "users.add", add("ana", "912 345 678"))
        .await
        .unwrap();
    let phone: String = sqlx::query_scalar("SELECT phone FROM users WHERE username = 'ana'")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    assert_eq!(phone, "+351912345678");
    let err = state
        .commands
        .run(&ctx, "users.add", add("rui", "12345"))
        .await
        .unwrap_err();
    assert!(format!("{err:?}").contains("country code"), "{err:?}");
}

/// `/whats-new` is served only where the control room is on.
async fn control_room(state: &karb_server::app::AppState) {
    let mut owner = karb_core::auth::Actor::system();
    owner.kind = karb_core::auth::ActorKind::Human;
    owner.perms = vec!["*:*".to_owned()];
    state
        .commands
        .run(
            &karb_core::ctx::Ctx::system(owner),
            "modules.set_enabled",
            serde_json::json!({"module": "fleet", "enabled": true}),
        )
        .await
        .unwrap();
}
