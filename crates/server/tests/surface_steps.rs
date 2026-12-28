//! The surface of a piece (#670): a box's `shadow`, and the `hover` steps
//! `grow`, `underline` and `bar`.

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
    let on = json!({"group": "layout", "value": {"enabled": true}, "version": 0});
    state
        .commands
        .run(&admin, "settings.update", on)
        .await
        .unwrap();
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

fn page(boxes: Value) -> Value {
    json!({"sections": [{"band": "inverse", "blocks": boxes}]})
}

fn boxed(id: &str, style: Value) -> Value {
    json!({"id": id, "type": "box", "props": {}, "style": style, "children": [
        {"id": format!("{id}-t"), "type": "button", "props": {"label": "دکمه", "href": "/"}}]})
}

fn page_style(html: &str) -> &str {
    html.split_once("<style data-page-style>")
        .and_then(|(_, rest)| rest.split_once("</style>"))
        .map_or("", |(css, _)| css)
}

async fn css_of(boxes: Value) -> String {
    let t = setup(page(boxes)).await;
    t.set_theme(json!({})).await;
    page_style(&t.html().await).to_owned()
}

#[tokio::test]
async fn a_box_takes_each_shadow_step() {
    karb_core::site::node::write_look_in_tests();
    let css = css_of(json!([
        boxed("a", json!({"shadow": "none"})),
        boxed("b", json!({"shadow": "soft"})),
        boxed("c", json!({"shadow": "deep"})),
    ]))
    .await;
    for want in [
        r#".l-box[data-shadow="none"]{box-shadow:none}"#,
        r#".l-box[data-shadow="soft"]{box-shadow:0 .25rem .75rem -.25rem var(--color-overlay-scrim),var(--shadow-edge,0 0 #0000)}"#,
        r#"@media (prefers-color-scheme:dark){html:not([data-color-mode='light']) .l-box[data-shadow="soft"]{--shadow-edge:0 0 0 1px color-mix(in srgb,var(--color-text-default) 14%,transparent)}}"#,
        r#"html[data-color-mode='dark'] .l-box[data-shadow="deep"]{--shadow-edge:0 0 0 1px color-mix(in srgb,var(--color-text-default) 14%,transparent)}"#,
        r#".l-box[data-shadow="deep"]{box-shadow:var(--shadow-overlay),var(--shadow-edge,0 0 #0000)}"#,
        r#"@media (forced-colors:active){.l-box[data-shadow="soft"]{outline:1px solid CanvasText}}"#,
    ] {
        assert!(css.contains(want), "{want}\n{css}");
    }
    assert!(!css.contains("--shadow-ink"), "only a hard shadow has ink");
    let t = setup(page(json!([boxed("a", json!({"shadow": "deep"}))]))).await;
    t.set_theme(json!({})).await;
    let html = t.html().await;
    assert!(html.contains(r#"data-shadow="deep""#));
    assert!(
        html.contains("--shadow-overlay:"),
        "the token the rule names"
    );
}

#[tokio::test]
async fn a_hard_shadow_turns_with_the_line_and_takes_the_grounds_ink() {
    karb_core::site::node::write_look_in_tests();
    let css = css_of(json!([boxed(
        "a",
        json!({"shadow": "hard", "surface": "brand"})
    )]))
    .await;
    let sel = r#".l-box[data-shadow="hard"]"#;
    for want in [
        format!(
            "{sel}{{box-shadow:calc(var(--shadow-end) * .375rem) .375rem 0 var(--shadow-ink)}}"
        ),
        format!("{sel}:dir(rtl){{--shadow-end:-1}}"),
        format!("{sel}[data-band]{{--shadow-ink:var(--ink-0)}}"),
        "section{--ink-0:var(--color-text-default)}".to_owned(),
    ] {
        assert!(css.contains(&want), "{want}\n{css}");
    }
}

#[tokio::test]
async fn glow_keeps_the_shadow_and_alone_is_unchanged() {
    karb_core::site::node::write_look_in_tests();
    let both = css_of(json!([boxed(
        "a",
        json!({"shadow": "soft", "hover": "glow"})
    )]))
    .await;
    let want = "[data-shadow]:hover{box-shadow:0 0 0 2px var(--color-accent-edge),0 .25rem .75rem -.25rem var(--color-overlay-scrim),var(--shadow-edge,0 0 #0000)}";
    assert!(both.contains(want), "{both}");
    let alone = css_of(json!([boxed("a", json!({"hover": "glow"}))])).await;
    assert!(alone.contains(
        r#"@media (hover:hover){section>.block[id="a"]:hover{box-shadow:0 0 0 2px var(--color-accent-edge)}}"#
    ));
    assert!(!alone.contains("data-shadow"), "{alone}");
}

#[tokio::test]
async fn hover_steps_follow_the_motion_setting() {
    karb_core::site::node::write_look_in_tests();
    let t = setup(page(json!([
        boxed("a", json!({"hover": "grow"})),
        boxed("b", json!({"hover": "underline"})),
        boxed("c", json!({"hover": "bar"})),
    ])))
    .await;
    t.set_theme(json!({})).await;
    let moving = t.html().await;
    let moving = page_style(&moving);
    assert!(
        moving.contains(r#"section>.block[id="a"]:hover{scale:1.03}"#),
        "{moving}"
    );
    assert!(moving.contains("prefers-reduced-motion:no-preference"));
    t.set_theme(json!({"motion": "none"})).await;
    let still = t.html().await;
    let still = page_style(&still);
    assert!(!still.contains("scale:1.03"), "{still}");
    for css in [moving, still] {
        assert!(css.contains(
            r#":is(section>.block[id="b"]:is(a),section>.block[id="b"] a):is(:hover,:focus-visible){text-decoration:underline}"#
        ), "{css}");
        assert!(css.contains("background-size:100% 2px"), "{css}");
        assert!(
            css.contains(":dir(rtl){background-position:100% 100%}"),
            "{css}"
        );
    }
}

#[tokio::test]
async fn a_shadow_is_a_named_step_and_a_boxs_only() {
    let t = setup(page(json!([boxed("a", json!({}))]))).await;
    let rows: (String, i64) = sqlx::query_as("SELECT id, version FROM site_page")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    for (id, style) in [
        ("a", json!({"shadow": "0 0 4px red"})),
        ("a-t", json!({"shadow": "soft"})),
    ] {
        let input = json!({"page_id": rows.0, "version": rows.1,
            "ops": [{"op": "style", "id": id, "style": style}]});
        let out = t.state.commands.run(&t.admin, "page.change", input).await;
        assert!(out.is_err(), "{id} {out:?}");
    }
}
