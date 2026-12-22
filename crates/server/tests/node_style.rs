//! Scale opened (UI primitives stage 3b, #670): a site's own faces and step
//! values, and style that names steps, on the public page.

use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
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
use serde_json::{Value, json};
use std::net::SocketAddr;
use std::sync::Arc;
use tower::ServiceExt;

/// A throwaway password made at run time: nothing secret is written in the source.
fn test_password() -> String {
    format!(
        "p{}-{:x}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    )
}

struct T {
    app: Router,
    state: AppState,
    admin: Ctx,
    password: String,
    theme_version: std::sync::atomic::AtomicI64,
    _dir: tempfile::TempDir,
}

async fn setup(doc: Value) -> T {
    let dir = tempfile::tempdir().unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let caps = Capabilities::default().with_messenger(Arc::new(FakeMessenger::default()));
    let (app, state) = build_app_with(Config::minimal(dir.path()), modules, caps)
        .await
        .unwrap();
    let password = test_password();
    let admin = Ctx::system(
        create_user(&state.pool, "admin", &password, "admin")
            .await
            .unwrap(),
    );
    let page = json!({"slug": "a", "title": "t", "published": true, "doc": doc});
    state
        .commands
        .run(&admin, "page.create", json!({"data": page}))
        .await
        .unwrap();
    T {
        app,
        state,
        admin,
        password,
        theme_version: 0.into(),
        _dir: dir,
    }
}

fn theme(extra: Value) -> Value {
    let mut theme = json!({"preset": "orosi", "primary": "#16235A", "accent": "#C8553D", "type_pair": "vazirmatn",
        "roundness": "soft", "density": "comfortable", "motion": "subtle", "derivation_version": 1});
    for (k, v) in extra.as_object().unwrap() {
        theme[k] = v.clone();
    }
    theme
}

impl T {
    async fn set_theme(&self, extra: Value) {
        let version = self
            .theme_version
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let input = json!({"group": "theme", "value": theme(extra), "version": version});
        self.state
            .commands
            .run(&self.admin, "settings.update", input)
            .await
            .unwrap();
    }

    async fn get(&self, uri: &str) -> String {
        let mut req = Request::builder().uri(uri).body(Body::empty()).unwrap();
        req.extensions_mut()
            .insert(ConnectInfo("127.0.0.1:1".parse::<SocketAddr>().unwrap()));
        let res = self.app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK, "{uri}");
        String::from_utf8(res.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap()
    }

    async fn html(&self) -> String {
        self.get("/a").await
    }
}

// ---- Task 8: the site's own faces ----

#[tokio::test]
async fn a_face_choice_loads_only_its_faces() {
    let t = setup(json!({"sections": []})).await;
    t.set_theme(json!({"heading_face": "lalezar", "body_face": "estedad"}))
        .await;
    let html = t.html().await;
    for want in [
        r#"<link rel="preload" href="/static/lalezar.woff2""#,
        r#"<link rel="preload" href="/static/estedad.woff2""#,
        r#"font-family: "Vazirmatn";"#,
        r#"font-family: "Lalezar";"#,
        r#"font-family: "Estedad";"#,
        "--font-heading:'Lalezar'",
    ] {
        assert!(html.contains(want), "{want}");
    }
    assert!(!html.contains("preload\" href=\"/static/vazirmatn.woff2"));
    assert!(!html.contains("Markazi"));
}

// ---- Task 10: the style a page uses is drawn, and only that ----

fn text(id: &str) -> Value {
    json!({"id": id, "type": "text", "props": {"markdown": "متن"}})
}

/// Two sections of two text blocks each; `style` is merged into each section
/// (`None` leaves a section as it is).
fn doc(first: Value, second: Value, block_style: Option<Value>) -> Value {
    let mut a = json!({"blocks": [text("b1"), text("b2")]});
    let mut b = json!({"blocks": [text("b3"), text("b4")]});
    for (s, extra) in [(&mut a, first), (&mut b, second)] {
        for (k, v) in extra.as_object().unwrap() {
            s[k] = v.clone();
        }
    }
    if let Some(style) = block_style {
        a["blocks"][0]["style"] = style;
    }
    json!({"sections": [a, b]})
}

fn page_style(html: &str) -> Option<&str> {
    let start = html.find("<style data-page-style>")? + "<style data-page-style>".len();
    Some(&html[start..start + html[start..].find("</style>")?])
}

#[tokio::test]
async fn a_page_without_style_has_no_style_rule() {
    let t = setup(doc(json!({"band": "muted"}), json!({}), None)).await;
    let html = t.html().await;
    assert!(!html.contains("data-gap"), "a section without style");
    assert!(page_style(&html).is_none());
    // The number of <style> elements this page had under 3a's code.
    assert_eq!(html.matches("<style").count(), 2);
}

#[tokio::test]
async fn a_section_gap_uses_the_sites_space_step() {
    let t = setup(doc(json!({"gap": "m"}), json!({}), None)).await;
    let html = t.html().await;
    assert!(html.contains(r#"<section data-gap="m">"#), "{html}");
    assert_eq!(
        page_style(&html),
        Some(r#"section[data-gap="m"]>.block{margin-block-end:1rem}"#)
    );
    // Steps stay in order (l is 1.25rem), so m grows to 1.125rem here.
    t.set_theme(json!({"scales": {"space": {"m": 1.125}}}))
        .await;
    let html = t.html().await;
    assert_eq!(
        page_style(&html),
        Some(r#"section[data-gap="m"]>.block{margin-block-end:1.125rem}"#)
    );
}

#[tokio::test]
async fn hiding_follows_the_sites_screens() {
    let t = setup(doc(
        json!({}),
        json!({"hide_from": "desktop", "width": "narrow"}),
        Some(json!({"hide_below": "tablet", "space_after": "l"})),
    ))
    .await;
    let html = t.html().await;
    assert!(html.contains(r#"<section data-width="narrow" data-hide-from="desktop">"#));
    let css = page_style(&html).unwrap();
    for want in [
        r#"@media not all and (min-width:40rem){section>.block[id="b1"]{display:none}}"#,
        r#"section>.block[id="b1"]{margin-block-end:1.25rem}"#,
        r#"@media (min-width:48rem){section[data-hide-from="desktop"]{display:none}}"#,
        r#"section[data-width="narrow"]{max-inline-size:40rem;margin-inline:auto}"#,
    ] {
        assert!(css.contains(want), "{want} in {css}");
    }
    t.set_theme(json!({"scales": {"screen": {"tablet": 42}}}))
        .await;
    let html = t.html().await;
    assert!(page_style(&html).unwrap().contains(
        r#"@media not all and (min-width:42rem){section>.block[id="b1"]{display:none}}"#
    ));
}

#[tokio::test]
async fn only_the_steps_a_page_uses_are_emitted() {
    let t = setup(doc(json!({"gap": "m"}), json!({"gap": "m"}), None)).await;
    let html = t.html().await;
    let css = page_style(&html).unwrap();
    assert_eq!(css.matches("data-gap").count(), 1, "{css}");
    assert!(!css.contains(r#"data-gap="l""#));
    assert_eq!(html.matches(r#"<section data-gap="m">"#).count(), 2);
}

#[test]
fn node_css_uses_logical_properties_only() {
    use karb_core::site::theme::ThemeSettings;
    use karb_server::style::{StyleUse, node_css};
    let scales = ThemeSettings::default().scales();
    let mut uses = vec![];
    for step in karb_core::theme::scale::SPACE_STEPS {
        uses.push(StyleUse::Section { key: "gap", step });
        uses.push(StyleUse::Block {
            id: "b1",
            key: "space_after",
            step,
        });
    }
    uses.push(StyleUse::Section {
        key: "width",
        step: "narrow",
    });
    for step in ["small", "tablet", "desktop"] {
        for key in ["hide_below", "hide_from"] {
            uses.push(StyleUse::Section { key, step });
            uses.push(StyleUse::Block {
                id: "b1",
                key,
                step,
            });
        }
    }
    let css = node_css(&scales, &uses);
    assert!(!css.is_empty());
    // Physical sides and sizes ("desktop" is a screen's name, not `top`).
    for bad in [
        "left", "right", "-top", "top:", "bottom", "margin:", "{width:", ";width:", "height",
    ] {
        assert!(!css.contains(bad), "{bad} in {css}");
    }
    assert!(!css.contains('<'), "{css}");
    assert_eq!(node_css(&scales, &[]), "");
}

#[test]
fn every_block_template_has_its_id_and_the_block_class() {
    let path = format!(
        "{}/tests/fixtures/golden/every_block.html",
        env!("CARGO_MANIFEST_DIR")
    );
    let html = std::fs::read_to_string(path).unwrap();
    karb_modules::install_catalogue();
    let catalogue = karb_core::site::blocks::builtin_blocks();
    let mut seen = 0;
    for def in catalogue
        .iter()
        .filter(|b| b.slot == karb_core::site::blocks::Slot::Page)
    {
        for v in def.variants.iter() {
            let id = format!("{}-{}", def.type_, v.id);
            let Some(at) = html.find(&format!(r#"id="{id}""#)) else {
                continue;
            };
            let tag_start = html[..at].rfind('<').unwrap();
            let tag = &html[tag_start..at + html[at..].find('>').unwrap()];
            assert!(
                tag.contains(r#"class="block"#) || tag.contains(r#"class="block "#),
                "{id}: {tag}"
            );
            seen += 1;
        }
    }
    assert!(seen > 20, "{seen} block variants found");
}

#[tokio::test]
async fn two_sites_with_different_scales_render_differently_and_pass_contrast() {
    let page = doc(
        json!({"gap": "m"}),
        json!({"gap": "m"}),
        Some(json!({"space_after": "l"})),
    );
    let a = setup(page.clone()).await;
    let b = setup(page).await;
    a.set_theme(json!({})).await;
    // Larger steps stay in order above m and l, within their ranges.
    let own = json!({"scales": {"space": {"m": 2, "l": 2.25, "xl": 2.5, "2xl": 2.75, "3xl": 5}, "radius": {"card": 1.5},
        "screen": {"tablet": 36}, "type": {"display": 4.5}}});
    b.set_theme(own.clone()).await;
    let (ha, hb) = (a.html().await, b.html().await);
    assert_ne!(ha, hb);
    assert!(hb.contains("margin-block-end:2rem") && hb.contains("margin-block-end:2.25rem"));
    assert!(hb.contains("--radius-card:1.5rem") && hb.contains("4.5rem"));
    for t in [theme(json!({})), theme(own.clone())] {
        let t: karb_core::site::theme::ThemeSettings = serde_json::from_value(t).unwrap();
        assert!(t.derive().unwrap().all_pass());
    }
    let cookie = b.login().await;
    let mut req = Request::post("/v1/theme/derive")
        .header(axum::http::header::CONTENT_TYPE, "application/json")
        .header(axum::http::header::COOKIE, cookie)
        .body(Body::from(theme(own).to_string()))
        .unwrap();
    req.extensions_mut()
        .insert(ConnectInfo("127.0.0.1:1".parse::<SocketAddr>().unwrap()));
    let res = b.app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = res.into_body().collect().await.unwrap().to_bytes();
    let v: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(v["verdict"]["pass"], true);
}

impl T {
    async fn login(&self) -> String {
        let body = json!({"username": "admin", "password": self.password}).to_string();
        let req = Request::post("/v1/auth/login")
            .header(axum::http::header::CONTENT_TYPE, "application/json")
            .body(Body::from(body))
            .unwrap();
        let res = self.app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::NO_CONTENT);
        let c = res.headers()[axum::http::header::SET_COOKIE]
            .to_str()
            .unwrap();
        c.split(';').next().unwrap().to_owned()
    }
}
