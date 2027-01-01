//! A pack seeds the privacy notice as a draft, for the owner to read and
//! publish. Until then no page of a fresh site may link to it: not the
//! footer, not a form's consent line. A site the job builds and one built by
//! hand both come from `pack apply`, so this is what either shows a visitor.
#![cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]

use axum::{Router, body::Body, http::Request};
use http_body_util::BodyExt;
use karb_core::{
    auth::Actor,
    config::Config,
    ctx::Ctx,
    module::{Capabilities, Module},
};
use karb_server::{
    app::{AppState, build_app_with},
    pack::{self, PackVars},
};
use karb_site::SiteModule;
use serde_json::json;
use std::path::{Path, PathBuf};
use tower::ServiceExt;

#[path = "common/thin_packs.rs"]
mod thin_packs;

const LINK: &str = "href=\"/privacy\"";

async fn get(app: &Router, uri: &str) -> String {
    let res = app
        .clone()
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// The packs a site can start from; a demonstration pack is applied only with
/// its made-up content, never to a client's site.
fn packs() -> Vec<PathBuf> {
    karb_server::brand::install_own().unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs");
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(root)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.join("pack.json").is_file())
        .filter(|p| !pack::from_path(p).unwrap().demo_only)
        .collect();
    dirs.sort();
    assert!(!dirs.is_empty());
    dirs
}

fn owner() -> Ctx {
    let mut actor = Actor::system();
    actor.perms = vec!["*:*".into()];
    Ctx::system(actor)
}

async fn fresh_site(dir: &Path) -> (Router, AppState, Vec<String>, tempfile::TempDir) {
    site_on(tempfile::tempdir().unwrap(), dir).await
}

/// The storefront package's footer as a site would build it, its data naming
/// the notice in both of the lists a theme's data may carry.
fn storefront_footer(data: &Path) {
    let footer = include_str!("../../../themes/storefront/blocks/footer.html");
    let stub = include_str!("../../../themes/storefront/site/data.html");
    let link = r#"[{"href": "/privacy", "en": "Privacy"}, {"href": "/terms", "en": "Terms"}]"#;
    let mine = stub
        .replace(r#""footer_nav": []"#, &format!(r#""footer_nav": {link}"#))
        .replace(r#""legal_links": []"#, &format!(r#""legal_links": {link}"#));
    assert_ne!(mine, stub);
    let blocks = data.join("themes/active/blocks");
    std::fs::create_dir_all(&blocks).unwrap();
    let built = footer.replace("{#@site-data#}", &mine);
    std::fs::write(blocks.join("footer.html"), built).unwrap();
}

async fn site_on(
    data: tempfile::TempDir,
    dir: &Path,
) -> (Router, AppState, Vec<String>, tempfile::TempDir) {
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let config = Config::minimal(data.path());
    let (app, state) = build_app_with(config, modules, Capabilities::default())
        .await
        .unwrap();
    let p = pack::from_path(dir).unwrap();
    let vars = PackVars {
        business_name: Some("نمونهٔ کاربافت".into()),
        city: Some("شیراز".into()),
        ..Default::default()
    };
    pack::apply(&state, &p, &vars, false).await.unwrap();
    // No shipped page has the short sign-up form, the one with a consent
    // line; an owner or a later pack may add it, so each site gets one here.
    let start = json!({"data": {"slug": "start-here", "title": "شروع", "published": true,
    "doc": {"sections": [{"blocks": [
        {"id": "start", "type": "form", "variant": "compact", "props": {"target": "lead"}}
    ]}]}}});
    state
        .commands
        .run(&owner(), "page.create", start)
        .await
        .unwrap();
    let uris = p
        .pages
        .iter()
        .filter(|pg| pg.slug != "privacy")
        .map(|pg| match pg.slug.as_str() {
            "home" => "/".to_owned(),
            slug => format!("/{slug}"),
        })
        .chain(["/no-such-page".to_owned(), "/start-here".to_owned()])
        .collect();
    (app, state, uris, data)
}

#[tokio::test]
async fn no_fresh_site_links_to_an_unpublished_privacy_notice() {
    let mut consent_lines = 0;
    for dir in packs() {
        // Links are the subject here, not pictures.
        let thin = thin_packs::thin(&dir);
        let (app, _state, uris, _data) = fresh_site(thin.path()).await;
        for uri in uris {
            let body = get(&app, &uri).await;
            consent_lines += body.matches("class=\"consent\"").count();
            assert!(!body.contains(LINK), "{} {uri}", dir.display());
        }
    }
    assert!(consent_lines > 0, "no page showed a consent line");
}

/// A theme prints links of its own (the owner's, and its data's): none of
/// them may lead to the notice either, and the others stay.
#[tokio::test]
async fn a_theme_package_cannot_link_an_unpublished_notice() {
    let dir = packs().into_iter().find(|d| d.ends_with("dental")).unwrap();
    let data = tempfile::tempdir().unwrap();
    storefront_footer(data.path());
    let (app, state, _uris, _data) = site_on(data, &dir).await;
    let body = get(&app, "/").await;
    let footer = &body[body.rfind("<footer").unwrap()..];
    assert!(footer.contains("tf-footer"), "not the package's footer");
    assert!(!footer.contains("/privacy\""), "{footer}");
    // In the columns and the bottom line.
    assert_eq!(footer.matches("href=\"/terms\"").count(), 2, "{footer}");

    publish_privacy(&state).await;
    let body = get(&app, "/").await;
    let footer = &body[body.rfind("<footer").unwrap()..];
    // The explore column, the owner's own link and the bottom line.
    assert_eq!(footer.matches(LINK).count(), 3, "{footer}");
}

async fn publish_privacy(state: &AppState) {
    let (id, version, data): (String, i64, String) = sqlx::query_as(
        "SELECT id, version, data FROM site_page WHERE json_extract(data, '$.slug') = 'privacy'",
    )
    .fetch_one(&state.pool)
    .await
    .unwrap();
    let mut data: serde_json::Value = serde_json::from_str(&data).unwrap();
    data["published"] = json!(true);
    state
        .commands
        .run(
            &owner(),
            "page.update",
            json!({"id": id, "version": version, "data": data}),
        )
        .await
        .unwrap();
}

/// Once the owner publishes it, the footer and the consent line both link it.
#[tokio::test]
async fn a_published_notice_is_linked_from_footer_and_consent_line() {
    let dir = packs().into_iter().find(|d| d.ends_with("dental")).unwrap();
    let (app, state, uris, _data) = fresh_site(&dir).await;
    publish_privacy(&state).await;
    let mut with_consent = 0;
    for uri in uris {
        let body = get(&app, &uri).await;
        let footer = body.rfind("<footer").map_or("", |i| &body[i..]);
        assert!(footer.contains(LINK), "{uri}: the footer");
        for label in body.split("class=\"consent\"").skip(1) {
            let line = label.split("</label>").next().unwrap();
            assert!(line.contains(LINK), "{uri}: the consent line");
            with_consent += 1;
        }
    }
    assert!(with_consent > 0, "no page showed a consent line");
}
