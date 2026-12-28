//! Letters filled with a site's blend (#670, `text_fill`): a heading's
//! clipped background, only where the blend reads, solid everywhere else.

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

const TONES: [(&str, &str); 6] = [
    ("tone-1", "#E8A33D"),
    ("tone-2", "#C8553D"),
    ("tone-3", "#22797D"),
    ("tone-4", "#16235A"),
    ("tone-5", "#7A3E8D"),
    ("tone-6", "#3C7A3C"),
];

fn tones() -> Value {
    let mut m = serde_json::Map::new();
    for (k, v) in TONES {
        m.insert(k.to_owned(), json!(v));
    }
    json!({ "palette": { "tones": m } })
}

/// The page's own style: what `node_css` and the palette rules wrote.
fn page_style(html: &str) -> String {
    let from = html.find("data-page-style").expect("a page style");
    let to = html[from..].find("</style>").expect("its end") + from;
    html[from..to].to_owned()
}

// ---- Letters filled with a blend ----

fn tones_and_blends(blends: Value) -> Value {
    let mut t = tones();
    t["palette"]["blends"] = blends;
    t
}

fn heading_doc(style: Value, band: Option<&str>) -> Value {
    let mut section = json!({"blocks": [
        {"id": "big", "type": "heading", "props": {"text": "تیتر بزرگ", "level": 1}, "style": style}]});
    if let Some(band) = band {
        section["band"] = json!(band);
    }
    json!({"sections": [section]})
}

#[tokio::test]
async fn a_deep_blend_fills_in_light_mode_only() {
    karb_core::site::node::write_look_in_tests();
    let t = setup(heading_doc(
        json!({"size": "display", "text_fill": "blend-1"}),
        None,
    ))
    .await;
    // tone-4 (a deep navy) and tone-5 (a purple) read on the light page and
    // not on the dark one: the fill is written for light mode alone.
    t.set_theme(tones_and_blends(
        json!({"blend-1": {"from": "tone-4", "to": "tone-5"}}),
    ))
    .await;
    let css = page_style(&t.html().await);
    assert!(
        css.contains(r#"html[data-color-mode='light'] [id="big"] .tf{background-image"#),
        "{css}"
    );
    assert!(
        css.contains("@media (prefers-color-scheme:light){html:not([data-color-mode='dark'])"),
        "{css}"
    );
    assert!(
        !css.contains(r#"html[data-color-mode='dark'] [id="big"] .tf"#),
        "{css}"
    );
    assert!(css.contains("background-clip:text"), "{css}");
    assert!(
        css.contains("@media not print{@media not (forced-colors:active)"),
        "{css}"
    );
    assert!(
        css.contains("@supports ((-webkit-background-clip:text)"),
        "{css}"
    );
}

#[tokio::test]
async fn a_middle_blend_fills_in_both_modes_with_one_rule() {
    karb_core::site::node::write_look_in_tests();
    let t = setup(heading_doc(
        json!({"size": "display", "text_fill": "blend-1"}),
        None,
    ))
    .await;
    // Two middle tones (a teal and a green): both modes read, one plain rule.
    t.set_theme(tones_and_blends(
        json!({"blend-1": {"from": "tone-3", "to": "tone-6"}}),
    ))
    .await;
    let css = page_style(&t.html().await);
    assert!(
        css.contains(r#"[id="big"] .tf{background-image:linear-gradient(var(--tf-dir),"#),
        "{css}"
    );
    assert!(
        !css.contains(r#"data-color-mode='light'] [id="big"] .tf"#),
        "{css}"
    );
}

#[tokio::test]
async fn a_heading_inside_a_container_is_filled_and_one_on_a_tone_is_not() {
    karb_core::site::node::write_look_in_tests();
    let boxed = |surface: Option<&str>| {
        let mut style = json!({});
        if let Some(s) = surface {
            style["surface"] = json!(s);
        }
        json!({"sections": [{"blocks": [{"id": "wrap", "type": "box", "props": {}, "style": style,
            "children": [{"id": "big", "type": "heading", "props": {"text": "تیتر", "level": 1},
                "style": {"size": "display", "text_fill": "blend-1"}}]}]}]})
    };
    let theme = tones_and_blends(json!({"blend-1": {"from": "tone-4", "to": "tone-5"}}));
    let t = setup(boxed(None)).await;
    t.set_theme(theme.clone()).await;
    assert!(page_style(&t.html().await).contains(r#"[id="big"] .tf{background-image"#));
    // A box painted with a tone: the surface under the heading is not the
    // page's, so the heading stays solid rather than guess.
    let t = setup(boxed(Some("tone-1"))).await;
    t.set_theme(theme).await;
    assert!(!page_style(&t.html().await).contains("background-clip:text"));
}

#[tokio::test]
async fn a_pale_blend_fills_in_dark_mode_only_and_an_unset_one_nowhere() {
    karb_core::site::node::write_look_in_tests();
    let t = setup(heading_doc(
        json!({"size": "display", "text_fill": "blend-1"}),
        None,
    ))
    .await;
    // An amber and a brick red are too pale for the light page and read on the
    // dark one. (A blend that reads in neither mode cannot be saved: the theme
    // refuses one no ink reads on.)
    t.set_theme(tones_and_blends(
        json!({"blend-1": {"from": "tone-1", "to": "tone-2"}}),
    ))
    .await;
    let css = page_style(&t.html().await);
    assert!(
        css.contains(r#"html[data-color-mode='dark'] [id="big"] .tf{background-image"#),
        "{css}"
    );
    assert!(
        !css.contains(r#"html[data-color-mode='light'] [id="big"] .tf"#),
        "{css}"
    );
    // A blend the site never set draws nothing either.
    let t = setup(heading_doc(
        json!({"size": "display", "text_fill": "blend-2"}),
        None,
    ))
    .await;
    t.set_theme(tones()).await;
    assert!(!page_style(&t.html().await).contains("background-clip:text"));
}

#[tokio::test]
async fn a_heading_on_a_palette_band_stays_solid_and_one_below_xl_is_refused() {
    karb_core::site::node::write_look_in_tests();
    let t = setup(heading_doc(
        json!({"size": "display", "text_fill": "blend-1"}),
        Some("tone-4"),
    ))
    .await;
    t.set_theme(tones_and_blends(
        json!({"blend-1": {"from": "tone-4", "to": "tone-5"}}),
    ))
    .await;
    assert!(!page_style(&t.html().await).contains("background-clip:text"));
    let small = json!({"slug": "s", "title": "t", "published": true,
        "doc": heading_doc(json!({"size": "lg", "text_fill": "blend-1"}), None)});
    assert!(
        t.state
            .commands
            .run(&t.admin, "page.create", json!({"data": small}))
            .await
            .is_err()
    );
}

#[tokio::test]
async fn a_heading_without_the_key_writes_no_fill_rule() {
    let t = setup(heading_doc(json!({"size": "display"}), None)).await;
    t.set_theme(tones_and_blends(
        json!({"blend-1": {"from": "tone-4", "to": "tone-5"}}),
    ))
    .await;
    assert!(!page_style(&t.html().await).contains("background-clip"));
}

#[tokio::test]
async fn the_blend_is_painted_on_an_inner_span_only_when_the_key_is_set() {
    karb_core::site::node::write_look_in_tests();
    let doc = json!({"sections": [
        {"blocks": [{"id": "fill", "type": "heading", "props": {"text": "کاربافت", "level": 2},
            "style": {"size": "display", "text_fill": "blend-1"}}]},
        {"blocks": [{"id": "plain", "type": "heading", "props": {"text": "ساده", "level": 2},
            "style": {"size": "display"}}]}
    ]});
    let t = setup(doc).await;
    t.set_theme(tones_and_blends(
        json!({"blend-1": {"from": "tone-3", "to": "tone-6"}}),
    ))
    .await;
    let page = t.html().await;
    assert!(
        page.contains(
            r#"<h2 id="fill" class="block l-heading"><span class="tf">کاربافت</span></h2>"#
        ),
        "the filled heading carries the span"
    );
    // A heading without the key is the bytes it was: no span, no class.
    assert!(
        page.contains(r#"<h2 id="plain" class="block l-heading">ساده</h2>"#),
        "the plain heading is unchanged"
    );
    let css = page_style(&page);
    // The direction follows the writing direction; one rule each, once.
    assert!(css.contains(".tf{--tf-dir:to right;"), "{css}");
    assert!(css.contains(".tf:dir(rtl){--tf-dir:to left}"), "{css}");
    assert!(
        css.contains(".tf::selection{background-color:var(--color-accent-default);color:var(--color-accent-on-accent);-webkit-text-fill-color:var(--color-accent-on-accent)}"),
        "{css}"
    );
    assert_eq!(css.matches(".tf:dir(rtl){--tf-dir").count(), 1);
    assert!(css.contains("box-decoration-break:clone"), "{css}");
}
