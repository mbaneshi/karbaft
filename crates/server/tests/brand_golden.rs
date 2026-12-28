//! What a visitor and an owner see of our brand, held byte for byte. The
//! files in `golden/brand/` were written by the program before the brand
//! became a setting; `UPDATE_GOLDEN=1` rewrites them, and a change there is a
//! change on karbaft.ir.

use axum::{
    Router,
    body::Body,
    http::{Request, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::create_user, capability::Capabilities, config::Config, module::Module, site::SiteModule,
};
use karb_server::{app::AppState, app::build_app_with, render::Renderer};
use minijinja::context;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use tower::ServiceExt;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn golden(name: &str, got: &str) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden/brand")
        .join(name);
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::write(&path, got).unwrap();
    }
    let want = std::fs::read_to_string(&path).unwrap_or_default();
    assert_eq!(got, want, "{name}");
}

async fn site() -> (Router, AppState, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let (app, state) = build_app_with(
        Config::minimal(dir.path()),
        modules,
        Capabilities::default(),
    )
    .await
    .unwrap();
    (app, state, dir)
}

async fn send(app: &Router, request: Request<Body>) -> (axum::http::response::Parts, String) {
    let (parts, body) = app.clone().oneshot(request).await.unwrap().into_parts();
    let bytes = body.collect().await.unwrap().to_bytes();
    (parts, String::from_utf8_lossy(&bytes).into_owned())
}

#[cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]
/// Uploaded pictures get a new id on every run.
fn without_ids(page: &str) -> String {
    let mut parts = page.split("/media/");
    let mut out = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        out.push_str("/media/ID");
        out.push_str(part.get(36..).unwrap_or_default());
    }
    out
}

/// The brand's parts of a page: the icons in the head and the footer.
fn chrome(page: &str) -> String {
    let mut out: Vec<&str> = page
        .lines()
        .filter(|l| l.contains("rel=\"icon\"") || l.contains("rel=\"apple-touch-icon\""))
        .collect();
    let start = page.find("<footer").expect("a footer");
    let end = page.find("</footer>").expect("its end");
    out.push(&page[start..end]);
    out.join("\n")
}

#[tokio::test]
async fn the_public_pages() {
    let (app, state, _dir) = site().await;
    let (_, home) = send(&app, Request::get("/").body(Body::empty()).unwrap()).await;
    golden("home-chrome.html", &chrome(&home));

    control_room(&state).await;
    let (_, news) = send(
        &app,
        Request::get("/whats-new").body(Body::empty()).unwrap(),
    )
    .await;
    let intro = news
        .lines()
        .find(|l| l.contains("class=\"muted\""))
        .expect("the intro");
    golden("whats-new-intro.html", intro);

    karb_server::sample_site::close_forms(&state).await.unwrap();
    let post = Request::post("/forms/x")
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from("a=b"))
        .unwrap();
    let (_, notice) = send(&app, post).await;
    let link = notice
        .lines()
        .find(|l| l.contains("/contact"))
        .expect("the contact link");
    golden("sample-contact.html", link);
}

#[test]
fn the_storefront_footer_credit() {
    let renderer = Renderer::new(Some(root().join("themes/storefront")));
    let ctx = context! {
        site => context! { name => "نمونه", home => "/", lang => "en" },
        menu => Vec::<String>::new(),
        links => Vec::<String>::new(),
        d => context! { strings => context! { en => context! {} }, contact => context! {} },
        block => context! { props => context! {} },
    };
    let html = renderer.render("blocks/footer.html", ctx).unwrap();
    let credit = html
        .lines()
        .find(|l| l.contains("footer-credit"))
        .expect("the credit");
    golden("storefront-credit.html", credit);
}

#[test]
fn the_dashboard_icons_and_manifest() {
    let mut out = String::new();
    for file in [
        "favicon.svg",
        "icons/apple-touch-icon.png",
        "icons/icon-192.png",
        "icons/icon-512.png",
        "manifest.webmanifest",
    ] {
        let bytes = std::fs::read(root().join("web/dashboard/static").join(file)).unwrap();
        let hash: String = Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        out.push_str(&format!("{hash}  {file}\n"));
    }
    golden("dashboard-files.txt", &out);
}

#[tokio::test]
async fn the_starter_messages() {
    let (app, state, _dir) = site().await;
    create_user(&state.pool, "admin", "golden-password-1", "admin")
        .await
        .unwrap();
    let login = Request::post("/v1/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({"username": "admin", "password": "golden-password-1"}).to_string(),
        ))
        .unwrap();
    let (parts, _) = send(&app, login).await;
    let cookie = parts.headers[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned();
    let call = |path: &str, body: Option<Value>| {
        let builder = match body {
            Some(_) => Request::post(path).header(header::CONTENT_TYPE, "application/json"),
            None => Request::get(path),
        };
        builder
            .header(header::COOKIE, &cookie)
            .body(body.map_or_else(Body::empty, |b| Body::from(b.to_string())))
            .unwrap()
    };
    let (parts, out) = send(
        &app,
        call("/v1/commands/crm.first_contact.starters", Some(json!({}))),
    )
    .await;
    assert_eq!(parts.status, 200, "{out}");
    let (_, list) = send(&app, call("/v1/entities/crm_growth_asset?limit=100", None)).await;
    let list: Value = serde_json::from_str(&list).unwrap();
    let mut bodies: Vec<String> = list["items"]
        .as_array()
        .expect("the starter texts")
        .iter()
        .map(|i| {
            format!(
                "## {}\n{}\n",
                i["data"]["tag"].as_str().unwrap(),
                i["data"]["body"].as_str().unwrap()
            )
        })
        .collect();
    bodies.sort();
    assert!(!bodies.is_empty());
    golden("starter-messages.txt", &bodies.join("\n"));
}

#[cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]
#[tokio::test]
async fn the_showcase_site() {
    use karb_server::pack_demo;
    let (app, state, _dir) = site().await;
    let pack = karb_server::pack::load(root().join("packs/showcase").to_str().unwrap()).unwrap();
    let demo = pack_demo::Demo::of(&pack).unwrap().unwrap();
    pack_demo::apply(&state, &pack, &Default::default(), Some(&demo), false)
        .await
        .unwrap();
    let (_, home) = send(&app, Request::get("/").body(Body::empty()).unwrap()).await;
    let named: Vec<&str> = home.lines().filter(|l| l.contains("کاربافت")).collect();
    assert!(!named.is_empty());
    golden("showcase-home.html", &without_ids(&named.join("\n")));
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
