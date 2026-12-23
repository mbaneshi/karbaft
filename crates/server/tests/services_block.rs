//! The services section (`appointments_services`) on a public page: the
//! site's own rows with their prices, nothing at all when there are none,
//! and the reason in the editor's preview.
#![cfg(feature = "appointments")]

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::create_user,
    capability::{Capabilities, FakeMessenger},
    config::Config,
    ctx::Ctx,
    module::Module,
    site::SiteModule,
};
use karb_server::app::{AppState, build_app_with};
use karb_server::public::{FormState, render_page};
use serde_json::{Value, json};
use std::sync::Arc;
use tower::ServiceExt;

// ---- the site ----

struct Site {
    app: Router,
    state: AppState,
    owner: Ctx,
    _dir: tempfile::TempDir,
}

/// A password made at run time from the process id and the clock.
fn password() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("{}{nanos}", std::process::id())
}

async fn site() -> Site {
    let caps = Capabilities::default();
    let dir = tempfile::tempdir().unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let caps = caps.with_messenger(Arc::new(FakeMessenger::default()));
    let (app, state) = build_app_with(Config::minimal(dir.path()), modules, caps)
        .await
        .unwrap();
    let owner = Ctx::system(
        create_user(&state.pool, "admin", &password(), "admin")
            .await
            .unwrap(),
    );
    Site {
        app,
        state,
        owner,
        _dir: dir,
    }
}

async fn run(s: &Site, command: &str, input: Value) -> Value {
    s.state
        .commands
        .run(&s.owner, command, input)
        .await
        .unwrap_or_else(|e| panic!("{command}: {e:?}"))
}

async fn create(s: &Site, type_: &str, data: Value) -> String {
    run(s, &format!("{type_}.create"), json!({ "data": data })).await["id"]
        .as_str()
        .unwrap()
        .to_owned()
}

/// A published page, one block per section.
async fn page(s: &Site, slug: &str, blocks: Value) -> String {
    let sections: Vec<Value> = blocks
        .as_array()
        .unwrap()
        .iter()
        .map(|b| json!({"blocks": [b]}))
        .collect();
    let data = json!({"slug": slug, "title": "خدمات", "published": true,
                      "doc": {"sections": sections}});
    create(s, "page", data).await
}

async fn get(s: &Site, uri: &str) -> (StatusCode, String) {
    let res = s
        .app
        .clone()
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

fn services_block(variant: &str) -> Value {
    json!({"id": "svc", "type": "appointments_services", "variant": variant,
           "props": {"title": "قیمت‌های ما"}})
}

/// The page's own part.
fn main_of(html: &str) -> &str {
    &html[html.find("<main").unwrap()..html.find("</main>").unwrap()]
}

async fn service(s: &Site, location: &str, name: &str, extra: Value) -> String {
    let mut data = json!({"name": name, "duration_min": 45, "location": location});
    for (k, v) in extra.as_object().unwrap() {
        data[k] = v.clone();
    }
    create(s, "service", data).await
}

#[tokio::test]
async fn a_visitor_sees_the_sites_own_services_or_nothing() {
    let s = site().await;
    page(&s, "prices", json!([services_block("list")])).await;
    let (status, body) = get(&s, "/prices").await;
    assert_eq!(status, StatusCode::OK);
    let empty = main_of(&body);
    assert!(
        !empty.contains("قیمت‌های ما") && !empty.contains("svc") && !empty.contains("notice"),
        "no rows, nothing drawn: {empty}"
    );

    let l = create(&s, "location", json!({"name": "مطب"})).await;
    service(&s, &l, "جرم‌گیری", json!({"price_rial": 8_000_000})).await;
    service(
        &s,
        &l,
        "حضوری",
        json!({"online": false, "price_text": "توافقی"}),
    )
    .await;
    service(&s, &l, "<i>x</i>", json!({"price_text": "<b>رایگان</b>"})).await;
    service(&s, &l, "پنهان", json!({"active": false})).await;
    let (_, body) = get(&s, "/prices").await;
    let main = main_of(&body);
    for want in [
        "قیمت‌های ما",
        "جرم‌گیری",
        "حضوری",
        "توافقی",
        "۴۵ دقیقه",
        "price-list",
    ] {
        assert!(main.contains(want), "{want}: {main}");
    }
    assert!(main.contains("&lt;i&gt;x&lt;"), "{main}");
    assert!(main.contains("&lt;b&gt;رایگان&lt;"), "{main}");
    assert!(
        !main.contains("<i>x</i>") && !main.contains("<b>"),
        "{main}"
    );
    assert!(
        !main.contains("پنهان") && !main.contains("<script"),
        "{main}"
    );

    // Listing only: the online-only amount and any booking way stay out.
    assert!(
        !main.contains("تومان") && !main.contains("<a ") && !main.contains("<button"),
        "{main}"
    );

    page(&s, "cards", json!([services_block("cards")])).await;
    let (_, body) = get(&s, "/cards").await;
    assert_eq!(
        body.matches("class=\"card service-card\"").count(),
        3,
        "{body}"
    );

    run(
        &s,
        "modules.set_enabled",
        json!({"module": "appointments", "enabled": false}),
    )
    .await;
    let (status, body) = get(&s, "/prices").await;
    assert_eq!(status, StatusCode::OK);
    let off = main_of(&body);
    assert!(
        !off.contains("قیمت‌های ما") && !off.contains("جرم‌گیری"),
        "{off}"
    );
}

#[tokio::test]
async fn the_preview_says_why_it_is_empty() {
    let s = site().await;
    let doc = json!({"sections": [{"blocks": [services_block("list")]}]});
    let page = karb_core::site::Page::lenient(
        &json!({"slug": "p", "title": "t", "published": false, "doc": doc}),
    )
    .unwrap();
    let res = render_page(&s.state, &page, &FormState::default(), true, None).await;
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body = String::from_utf8(bytes.to_vec()).unwrap();
    assert!(
        body.contains("قیمت‌های ما") && body.contains("بازدیدکننده این بخش را نمی‌بیند"),
        "{body}"
    );
}
