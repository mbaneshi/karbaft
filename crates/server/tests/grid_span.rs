//! A grid child's `span`: how many columns, or columns by rows, it takes per screen. A span wider
//! than the grid has on that screen is limited to the grid's columns; on a one-column screen the
//! rows count as one; a page that does not use the key writes no rule for it.

#![allow(dead_code)]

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
    let admin = Ctx::system(
        create_user(&state.pool, "admin", &test_password(), "admin")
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
        _dir: dir,
    }
}

impl T {
    async fn html(&self) -> String {
        let mut req = Request::get("/a").body(Body::empty()).unwrap();
        req.extensions_mut()
            .insert(ConnectInfo("127.0.0.1:9".parse::<SocketAddr>().unwrap()));
        let res = self.app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        String::from_utf8(res.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap()
    }
}

fn page_style(html: &str) -> String {
    let at = html.find("<style data-page-style>").expect("page style");
    let rest = &html[at..];
    rest[..rest.find("</style>").unwrap()].to_owned()
}

fn p(id: &str, span: Option<Value>) -> Value {
    let mut b = json!({"id": id, "type": "paragraph", "props": {"text": "نوشته"}});
    if let Some(s) = span {
        b["style"] = json!({"span": s});
    }
    b
}

fn grid(columns: Value, children: Vec<Value>) -> Value {
    json!({"sections": [{"blocks": [{
        "id": "g", "type": "grid", "props": {}, "style": {"columns": columns}, "children": children
    }]}]})
}

fn rule(id: &str, body: &str) -> String {
    format!(r#".l>.block[id="{id}"]{{{body}}}"#)
}

/// The position of `needle` in `css`, and whether a screen rule is open there.
fn at(css: &str, needle: &str) -> (usize, bool) {
    let i = css
        .find(needle)
        .unwrap_or_else(|| panic!("{needle} not in {css}"));
    let media = css[..i].rfind("@media (min-width:");
    let open =
        media.is_some_and(|m| css[m..i].matches('{').count() > css[m..i].matches('}').count());
    (i, open)
}

#[tokio::test]
async fn a_lead_card_takes_two_by_two_from_the_tablet_and_one_cell_on_a_phone() {
    let d = grid(
        json!({"base": "1", "tablet": "3"}),
        vec![
            p("lead", Some(json!({"base": "1", "tablet": "2x2"}))),
            p("b", None),
            p("c", Some(json!("full"))),
        ],
    );
    let html = setup(d).await.html().await;
    let css = page_style(&html);
    // On a phone the grid has one column: one cell, and the rows count as one.
    let (base, open) = at(&css, &rule("lead", "grid-column:span 1;grid-row:span 1"));
    assert!(!open, "{css}");
    // From the tablet it takes two columns and two rows.
    let (tablet, open) = at(&css, &rule("lead", "grid-column:span 2;grid-row:span 2"));
    assert!(open && tablet > base, "{css}");
    // `full` is the whole row on every screen, written once.
    assert_eq!(
        css.matches(&rule("c", "grid-column:1/-1;grid-row:span 1"))
            .count(),
        1,
        "{css}"
    );
    // The card without the key has no rule, and the order in the page is the order written.
    assert!(!css.contains(r#"[id="b"]"#), "{css}");
    let (a, b, c) = (
        html.find(r#"<p id="lead""#),
        html.find(r#"<p id="b""#),
        html.find(r#"<p id="c""#),
    );
    assert!(a < b && b < c, "{html}");
}

#[tokio::test]
async fn a_span_wider_than_the_grid_is_limited_to_its_columns_there() {
    let d = grid(
        json!({"base": "1", "tablet": "2", "desktop": "4"}),
        vec![p("w", Some(json!("4"))), p("x", None)],
    );
    let css = page_style(&setup(d).await.html().await);
    // One column on a phone, two on a tablet (limited from four), four on a desktop.
    assert!(
        css.contains(&rule("w", "grid-column:span 1;grid-row:span 1")),
        "{css}"
    );
    let (tablet, t_open) = at(&css, &rule("w", "grid-column:span 2;grid-row:span 1"));
    let (desktop, d_open) = at(&css, &rule("w", "grid-column:span 4;grid-row:span 1"));
    assert!(t_open && d_open && desktop > tablet, "{css}");
}

#[tokio::test]
async fn editing_the_grids_columns_later_never_breaks_the_page() {
    // The same card, the same span; the grid now has two columns at most.
    let d = grid(json!("2"), vec![p("w", Some(json!("3")))]);
    let css = page_style(&setup(d).await.html().await);
    assert!(
        css.contains(&rule("w", "grid-column:span 2;grid-row:span 1")),
        "{css}"
    );
    assert!(!css.contains("span 3"), "{css}");
}

#[tokio::test]
async fn a_page_without_span_writes_no_span_rule() {
    let d = grid(
        json!({"base": "1", "tablet": "2"}),
        vec![p("a", None), p("b", None)],
    );
    let css = page_style(&setup(d).await.html().await);
    assert!(!css.contains("grid-column"), "{css}");
    assert!(!css.contains("grid-row"), "{css}");
}

#[tokio::test]
async fn span_outside_a_grid_is_refused_when_a_page_is_saved() {
    let t = setup(grid(json!("2"), vec![p("a", None)])).await;
    let bad = json!({"slug": "b", "title": "t", "published": true, "doc": {"sections": [{"blocks": [{
        "id": "s", "type": "stack", "props": {}, "children": [p("x", Some(json!("2")))]}]}]}});
    let r = t
        .state
        .commands
        .run(&t.admin, "page.create", json!({"data": bad}))
        .await;
    assert!(r.is_err(), "a stack's child takes no span");
}
