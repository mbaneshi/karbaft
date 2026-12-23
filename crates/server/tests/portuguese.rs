//! A Portuguese site: the sample pack in `showcases/showcase-portuguese`,
//! its public pages and the booking flow. No page of it shows Persian.

use async_trait::async_trait;
use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    capability::{Capabilities, CapabilityError, SmsProvider},
    config::Config,
    module::Module,
    site::SiteModule,
};
use karb_server::{
    app::{AppState, build_app_with},
    pack::{self, PackVars},
};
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
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    build_app_with(
        Config::minimal(dir),
        modules,
        Capabilities::default().with_sms(sms),
    )
    .await
    .unwrap()
}

/// A site with the pack applied, started as a site that already is Portuguese.
async fn site() -> (Router, AppState, Arc<Sms>, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let sms = Arc::new(Sms::default());
    let (_, state) = start(dir.path(), sms.clone()).await;
    let pack = pack::from_path(Path::new(PACK)).unwrap();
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
        "s={s}&p={p}&d={d}&k={}&token={}&name=Ana&mobile=09121234567",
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
