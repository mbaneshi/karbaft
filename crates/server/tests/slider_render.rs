//! The `rail` block's `slider` variant (#670): one slide in view, snapping, dots
//! under it, nothing moving by itself, no script.

#![allow(dead_code)] // the scaffold is shared with the theme tests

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
};
use karb_server::app::{AppState, build_app_with};
use karb_site::SiteModule;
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

/// The page's own style: what `node_css` wrote.
fn page_style(html: &str) -> String {
    let from = html.find("data-page-style").expect("a page style");
    let to = html[from..].find("</style>").expect("its end") + from;
    html[from..to].to_owned()
}

fn rail(variant: Option<&str>, props: Value, tiles: usize) -> Value {
    let mut b = json!({"id": "r", "type": "rail", "props": props,
        "children": (1..=tiles).map(|i| json!({"id": format!("t{i}"), "type": "box", "props": {},
            "children": [{"id": format!("t{i}-h"), "type": "heading", "props": {"text": format!("اسلاید {i}"), "level": 2}}]})).collect::<Vec<_>>()});
    if let Some(v) = variant {
        b["variant"] = json!(v);
    }
    b
}

fn page(b: Value) -> Value {
    json!({"sections": [{"blocks": [b]}]})
}

fn rail_tag(html: &str) -> &str {
    let at = html
        .find(r#"<div id="r" class="block l l-rail""#)
        .expect("the rail");
    &html[at..at + html[at..].find('>').unwrap() + 1]
}

#[tokio::test]
async fn a_plain_rail_is_the_bytes_it_was_and_a_slider_says_what_it_is() {
    let plain = setup(page(rail(None, json!({"label": "ردیف"}), 3)))
        .await
        .html()
        .await;
    assert_eq!(
        rail_tag(&plain),
        r#"<div id="r" class="block l l-rail" role="region" tabindex="0" aria-label="ردیف">"#
    );
    let slider = setup(page(rail(Some("slider"), json!({"label": "اسلاید"}), 3)))
        .await
        .html()
        .await;
    let tag = rail_tag(&slider);
    assert!(
        tag.contains(r#" data-variant="slider""#) && tag.contains(" data-dots"),
        "{tag}"
    );
    assert!(!tag.contains("data-peek"), "no peek attribute: {tag}");
    // The settings.
    let off = setup(page(rail(
        Some("slider"),
        json!({"label": "ا", "dots": false}),
        3,
    )))
    .await
    .html()
    .await;
    let tag = rail_tag(&off);
    assert!(
        !tag.contains("data-dots") && !tag.contains("data-peek"),
        "{tag}"
    );
    // Dots on a plain rail, when asked for.
    let dots = setup(page(rail(None, json!({"label": "ا", "dots": true}), 3)))
        .await
        .html()
        .await;
    assert!(rail_tag(&dots).contains(" data-dots") && !rail_tag(&dots).contains("data-variant"));
}

#[tokio::test]
async fn the_slider_rules_peek_without_arrows_dots_where_drawn_and_nothing_moves_by_itself() {
    let t = setup(page(rail(Some("slider"), json!({"label": "ا"}), 3))).await;
    let html = t.html().await;
    let css = page_style(&html);
    // One slide in view, about 8% of the next showing; whole only where arrows are drawn.
    assert!(
        css.contains(r#".l-rail[data-variant="slider"]{grid-auto-columns:round(down,calc((100% - var(--space-gap-stack)) / 1.08),1px);scrollbar-width:none}"#),
        "{css}"
    );
    assert!(
        css.contains(r#"@supports selector(::scroll-button(*)){.l-rail[data-variant="slider"]{grid-auto-columns:100%;anchor-name:--slider}"#),
        "{css}"
    );
    // On a phone there are no arrows (a swipe and the dots do the work), so the sliver shows.
    assert!(
        css.contains("{.l-rail[data-variant=\"slider\"]::scroll-button(*){content:none}.l-rail[data-variant=\"slider\"]{margin-inline:calc(-1 * var(--space-inset-card));padding-inline:var(--space-inset-card);scroll-padding-inline:var(--space-inset-card)}main>section[data-width=\"full\"]>.block.l-rail[data-variant=\"slider\"]{inline-size:auto;margin-inline:0}}"),
        "{css}"
    );
    assert!(css.contains("@media (min-width:"), "{css}");
    // The arrows over the slide's two sides, centred, 44 px, logical.
    assert!(
        css.contains(
            "::scroll-button(inline-start){inset-inline-start:calc(anchor(start) + .75rem)}"
        ),
        "{css}"
    );
    assert!(
        css.contains("min-inline-size:44px;min-block-size:44px"),
        "{css}"
    );
    // The theme's card corners and a bounded height.
    assert!(css.contains("min-block-size:clamp(18rem,60svh,36rem);max-block-size:70svh;border-radius:var(--radius-card)"), "{css}");
    // Dots are the browser's scroll markers, inside a support query, named by their number.
    assert!(
        css.contains("@supports selector(::scroll-marker){"),
        "{css}"
    );
    assert!(
        css.contains(r#"::scroll-marker{content:"" / counter(slide);"#),
        "{css}"
    );
    assert!(css.contains("::scroll-marker:target-current"), "{css}");
    // Smooth scrolling only where movement is allowed; nothing moves by itself.
    assert!(css.contains("@media (prefers-reduced-motion:no-preference){.l-rail[data-variant=\"slider\"]{scroll-behavior:smooth}}"), "{css}");
    assert!(
        !css.contains("animation"),
        "no animation in a slider page: {css}"
    );
    let body = html.split("<body").nth(1).unwrap();
    assert!(
        !body[body.find("l-rail").unwrap()..body.find("</main>").unwrap()].contains("<script"),
        "no script of its own"
    );
    for physical in [
        "margin-left",
        "margin-right",
        "padding-left",
        "padding-right",
        " left:",
        " right:",
    ] {
        let rules: String = css
            .split('}')
            .filter(|r| r.contains("slider") || r.contains("scroll-marker"))
            .collect::<Vec<_>>()
            .join("}");
        assert!(!rules.contains(physical), "{physical} in {rules}");
    }
}

#[tokio::test]
async fn a_page_without_a_rail_carries_no_slider_rule() {
    let doc = json!({"sections": [{"blocks": [{"id": "h", "type": "heading", "props": {"text": "x", "level": 2}}]}]});
    let html = setup(doc).await.html().await;
    assert!(!html.contains("scroll-marker") && !html.contains("l-rail"));
}

#[tokio::test]
async fn a_slider_in_a_full_width_section_is_as_wide_as_the_stage() {
    let doc = json!({"sections": [{"width": "full", "blocks": [rail(Some("slider"), json!({"label": "ا"}), 3)]}]});
    let css = page_style(&setup(doc).await.html().await);
    assert!(
        css.contains(r#"main>section[data-width="full"]>.block.l-rail[data-variant="slider"]{inline-size:min(100cqi - 2 * var(--space-inset-card),72rem)"#),
        "{css}"
    );
    // A plain rail does not carry it.
    let plain = json!({"sections": [{"blocks": [rail(None, json!({"label": "ا"}), 3)]}]});
    let css = page_style(&setup(plain).await.html().await);
    assert!(!css.contains("min(100cqi,72rem)"), "{css}");
}
