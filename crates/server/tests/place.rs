//! Kind `place` (`span`, `span_rows`, `stay`): one set of rules for where a block stands in its
//! parent. A span is limited to the columns the grid has on that screen; a row span counts for
//! nothing on a one-column screen; a two-row cell spans two rows and no row height is set; outside a grid the
//! keys draw nothing; a page without the keys writes none of it.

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
    site::node::PLACE_STYLE,
};
use karb_server::app::{AppState, build_app_with};
use karb_site::SiteModule;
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
    setup_with(doc, vec![]).await
}

/// A site holding the saved `pieces` (a piece is saved before a page may place it).
async fn setup_with(doc: Value, pieces: Vec<Value>) -> T {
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
    if !pieces.is_empty() {
        let on = json!({"group": "layout", "value": {"enabled": true}, "version": 0});
        state
            .commands
            .run(&admin, "settings.update", on)
            .await
            .unwrap();
    }
    for piece in pieces {
        state
            .commands
            .run(
                &admin,
                "composition.save",
                json!({"piece": piece, "base_version": 0}),
            )
            .await
            .unwrap();
    }
    let page = json!({"slug": "a", "title": "t", "published": true, "doc": without_place(&doc)});
    state
        .commands
        .run(&admin, "page.create", json!({"data": page}))
        .await
        .unwrap();
    // This release only reads the place keys: the page as a build that wrote
    // them left it.
    sqlx::query("UPDATE site_page SET data = json_set(data, '$.doc', json(?))")
        .bind(doc.to_string())
        .execute(&state.pool)
        .await
        .unwrap();
    T {
        app,
        state,
        admin,
        _dir: dir,
    }
}

/// `doc` with the place keys taken out of every block's style.
fn without_place(doc: &Value) -> Value {
    let mut out = doc.clone();
    match &mut out {
        Value::Object(o) => {
            if let Some(style) = o.get_mut("style").and_then(Value::as_object_mut) {
                for key in PLACE_STYLE {
                    style.remove(key);
                }
            }
            for v in o.values_mut() {
                *v = without_place(v);
            }
        }
        Value::Array(a) => a.iter_mut().for_each(|v| *v = without_place(v)),
        _ => {}
    }
    out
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

fn p(id: &str, place: Value) -> Value {
    let mut b = json!({"id": id, "type": "paragraph", "props": {"text": "نوشته"}});
    if !place.is_null() {
        b["style"] = place;
    }
    b
}

fn grid(columns: Value, children: Vec<Value>) -> Value {
    json!({"sections": [{"blocks": [{
        "id": "g", "type": "grid", "props": {}, "style": {"columns": columns}, "children": children
    }]}]})
}

fn rule(id: &str, body: &str) -> String {
    format!(r#"section>.block[id="{id}"],.l>.block[id="{id}"]{{{body}}}"#)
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
            p(
                "lead",
                json!({"span": {"base": "1", "tablet": "2"}, "span_rows": {"base": "1", "tablet": "2"}}),
            ),
            p("b", Value::Null),
            p("c", json!({"span": "full"})),
        ],
    );
    let html = setup(d).await.html().await;
    let css = page_style(&html);
    // On a phone the grid has one column: no rule at all for the lead card.
    assert!(!css.contains(&rule("lead", "grid-column:span 1")), "{css}");
    // From the tablet it takes two columns and two rows.
    let (cols, open) = at(&css, &rule("lead", "grid-column:span 2"));
    assert!(open, "{css}");
    let (rows, open) = at(&css, &rule("lead", "grid-row:span 2"));
    assert!(open && rows > cols, "{css}");
    // The rows take the height of their own content: no row height is written.
    assert!(!css.contains("grid-auto-rows"), "{css}");
    // `full` is the whole row from the tablet (one column on a phone needs no rule).
    assert_eq!(
        css.matches(&rule("c", "grid-column:1/-1")).count(),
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
        vec![p("w", json!({"span": "4"})), p("x", Value::Null)],
    );
    let css = page_style(&setup(d).await.html().await);
    // One column on a phone (no rule), two on a tablet (limited from four), four on a desktop.
    assert!(!css.contains("span 1"), "{css}");
    let (tablet, t_open) = at(&css, &rule("w", "grid-column:span 2"));
    let (desktop, d_open) = at(&css, &rule("w", "grid-column:span 4"));
    assert!(t_open && d_open && desktop > tablet, "{css}");
}

#[tokio::test]
async fn editing_the_grids_columns_later_never_breaks_the_page() {
    let d = grid(json!("2"), vec![p("w", json!({"span": "3"}))]);
    let css = page_style(&setup(d).await.html().await);
    assert!(css.contains(&rule("w", "grid-column:span 2")), "{css}");
    assert!(!css.contains("span 3"), "{css}");
}

#[tokio::test]
async fn a_wider_screen_goes_back_to_one_column_with_span_one() {
    let d = grid(
        json!({"base": "2", "tablet": "4", "desktop": "4"}),
        vec![p(
            "w",
            json!({"span": {"base": "full", "tablet": "2", "desktop": "1"}}),
        )],
    );
    let css = page_style(&setup(d).await.html().await);
    assert!(css.contains(&rule("w", "grid-column:1/-1")), "{css}");
    assert!(css.contains(&rule("w", "grid-column:span 2")), "{css}");
    let (reset, open) = at(&css, &rule("w", "grid-column:auto"));
    assert!(open, "{css} {reset}");
}

#[tokio::test]
async fn a_row_span_counts_for_nothing_on_a_one_column_grid() {
    let d = grid(json!("1"), vec![p("t", json!({"span_rows": "2"}))]);
    let css = page_style(&setup(d).await.html().await);
    assert!(!css.contains("grid-row"), "{css}");
    assert!(!css.contains("grid-auto-rows"), "{css}");
}

#[tokio::test]
async fn stay_is_a_sticky_block_from_the_screen_that_names_it() {
    let d = json!({"sections": [{"blocks": [
        p("buy", json!({"stay": {"base": "off", "tablet": "on"}})),
        {"id": "s", "type": "stack", "props": {}, "children": [
            p("in", json!({"stay": {"base": "off", "tablet": "on"}}))]}
    ]}]});
    let css = page_style(&setup(d).await.html().await);
    for id in ["buy", "in"] {
        // In a section or a stack (a column) the item keeps the parent's alignment.
        let sticky = rule(
            id,
            "position:sticky;inset-block-start:var(--stay-offset,var(--space-gap-stack));align-self:auto",
        );
        let (_, open) = at(&css, &sticky);
        assert!(open, "{id}: {css}");
    }
    // Off on a phone: no rule outside a screen rule.
    assert!(!css.contains("position:static"), "{css}");
}

#[tokio::test]
async fn the_keys_draw_nothing_outside_a_grid_and_are_saved() {
    let d = json!({"sections": [{"blocks": [{
        "id": "s", "type": "stack", "props": {},
        "children": [p("x", json!({"span": "2", "span_rows": "2"}))]}]}]});
    let css = page_style(&setup(d).await.html().await);
    assert!(
        !css.contains("grid-column") && !css.contains("grid-row"),
        "{css}"
    );
}

#[tokio::test]
async fn the_ordinary_values_write_exactly_what_no_keys_write() {
    let plain = grid(
        json!({"base": "1", "tablet": "2"}),
        vec![p("a", Value::Null), p("b", Value::Null)],
    );
    let kept = grid(
        json!({"base": "1", "tablet": "2"}),
        vec![
            p("a", json!({"span": "1", "span_rows": "1", "stay": "off"})),
            p("b", Value::Null),
        ],
    );
    let (plain, kept) = (
        setup(plain).await.html().await,
        setup(kept).await.html().await,
    );
    assert_eq!(page_style(&plain), page_style(&kept));
    for word in ["grid-column", "grid-row", "grid-auto-rows", "sticky"] {
        assert!(!page_style(&plain).contains(word), "{word}");
    }
    assert!(
        !plain.contains("<script")
            || plain.matches("<script").count() == kept.matches("<script").count()
    );
}

#[tokio::test]
async fn a_wrong_value_is_refused_when_a_page_is_saved() {
    let t = setup(grid(json!("2"), vec![p("a", Value::Null)])).await;
    for bad in [
        json!({"span": "5"}),
        json!({"span": 2}),
        json!({"span_rows": "3"}),
        json!({"stay": "sticky"}),
        json!({"span": {"desktop": "2"}}),
    ] {
        let page = json!({"slug": "b", "title": "t", "published": true, "doc": grid(json!("2"), vec![p("x", bad.clone())])});
        let r = t
            .state
            .commands
            .run(&t.admin, "page.create", json!({"data": page}))
            .await;
        // Refused for the value itself, not for the key being only read.
        let why = format!("{r:?}");
        assert!(
            r.is_err() && !why.contains("style.not_yet"),
            "{bad} should be refused: {why}"
        );
    }
}

/// A saved piece whose body is one box with a heading.
fn piece(ty: &str) -> Value {
    json!({
        "type": ty, "version": 1, "label": "ردیف", "hint": "", "description": "", "region": "page",
        "schema": {"type": "object", "additionalProperties": false, "x-order": ["title"],
                   "required": ["title"],
                   "properties": {"title": {"type": "string", "maxLength": 160, "x-label": "عنوان"}}},
        "variants": [{"id": "card", "label": "کارت", "body": {
            "id": "box", "type": "box", "props": {}, "children": [
                {"id": "title", "type": "heading", "props": {"text": "{{props.title}}", "level": 3}}]}}],
        "slots": [], "fixtures": [{"title": "x"}]
    })
}

#[tokio::test]
async fn a_place_key_on_a_linked_piece_reaches_its_body() {
    let ty = "lib_place_row";
    let inst = json!({"id": "pr1", "type": ty, "version": 1, "props": {"title": "x"},
        "style": {"span": {"base": "1", "tablet": "2"}, "span_rows": "2", "stay": {"base": "off", "tablet": "on"}}});
    let d = grid(
        json!({"base": "1", "tablet": "3"}),
        vec![inst, p("b", Value::Null)],
    );
    let css = page_style(&setup_with(d, vec![piece(ty)]).await.html().await);
    assert!(
        css.contains(&rule("pr1-box", "grid-column:span 2")),
        "{css}"
    );
    assert!(css.contains(&rule("pr1-box", "grid-row:span 2")), "{css}");
    assert!(
        css.contains(&rule(
            "pr1-box",
            "position:sticky;inset-block-start:var(--stay-offset,var(--space-gap-stack));align-self:start"
        )),
        "{css}"
    );
}

#[tokio::test]
async fn stay_narrows_nothing_in_a_column() {
    let stay = json!({"stay": {"base": "off", "tablet": "on"}});
    let d = json!({"sections": [{"blocks": [
        {"id": "s", "type": "stack", "props": {}, "children": [p("in-stack", stay.clone())]},
        {"id": "r", "type": "stack", "props": {}, "style": {"direction": "row"}, "children": [p("in-row", stay.clone())]},
        {"id": "b", "type": "box", "props": {}, "children": [p("in-box", stay.clone())]},
        {"id": "g", "type": "grid", "props": {}, "children": [p("in-grid", stay)]}
    ]}]});
    let css = page_style(&setup(d).await.html().await);
    let sticky = "position:sticky;inset-block-start:var(--stay-offset,var(--space-gap-stack));align-self:auto";
    let with = "position:sticky;inset-block-start:var(--stay-offset,var(--space-gap-stack));align-self:start";
    // A column's items stretch across it: align-self:start would make them as narrow as their text.
    for id in ["in-stack", "in-box"] {
        assert!(css.contains(&rule(id, sticky)), "{id}: {css}");
        assert!(!css.contains(&rule(id, with)), "{id}: {css}");
    }
    // In a grid cell and in a row the item stretches in the direction it has to stay in.
    for id in ["in-grid", "in-row"] {
        assert!(css.contains(&rule(id, with)), "{id}: {css}");
    }
}

#[tokio::test]
async fn turning_stay_off_keeps_the_scrim_layer_inside_the_box() {
    let d = json!({"sections": [{"blocks": [{
        "id": "sc", "type": "box", "props": {}, "style": {"surface": "inverse", "scrim": "soft",
            "stay": {"base": "on", "desktop": "off"}}, "children": [p("t", Value::Null)]}]}]});
    let css = page_style(&setup(d).await.html().await);
    // The scrim draws its layer against a relative box: the reset must not make it static.
    assert!(
        css.contains(&rule(
            "sc",
            "position:relative;inset-block-start:auto;align-self:auto"
        )),
        "{css}"
    );
    assert!(!css.contains("position:static"), "{css}");
}
