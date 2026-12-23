//! The `palettes` block (#670): swatches that repaint the page for this
//! visit with no script, from the site's own tones.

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
    ("tone-3", "#2E8B8B"),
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

fn doc(choices: Value) -> Value {
    json!({"sections": [{"blocks": [
        {"id": "pal", "type": "palettes", "props": {"title": "رنگ‌بندی", "choices": choices}}]}]})
}

fn three() -> Value {
    json!([
        {"name": "گرم", "primary": "tone-1", "accent": "tone-2"},
        {"name": "دریایی", "primary": "tone-3", "accent": "tone-4"},
        {"name": "شب", "primary": "own", "accent": "tone-5"}
    ])
}

/// The page's own style: what `node_css` and the palette rules wrote.
fn page_style(html: &str) -> String {
    let from = html.find("data-page-style").expect("a page style");
    let to = html[from..].find("</style>").expect("its end") + from;
    html[from..to].to_owned()
}

#[tokio::test]
async fn a_page_with_the_block_draws_swatches_and_repaint_rules() {
    let t = setup(doc(three())).await;
    t.set_theme(tones()).await;
    let html = t.html().await;
    let start = html.find(r#"<fieldset id="pal""#).expect("the block");
    let end = html[start..].find("</fieldset>").unwrap() + start;
    let block = &html[start..end];
    // The site's own palette first, then one radio per choice.
    assert_eq!(block.matches(r#"type="radio""#).count(), 4, "{block}");
    assert!(block.contains(" checked>"), "{block}");
    assert!(!block.contains("<script"), "{block}");
    assert!(!block.contains("<form"), "{block}");
    let css = page_style(&html);
    for i in 1..=3 {
        assert!(
            css.contains(&format!(r#"html:has([id="pal-pal-{i}"]:checked)"#)),
            "choice {i} in {css}"
        );
    }
    assert!(
        css.contains(
            "@media (prefers-color-scheme: dark){html:not([data-color-mode='light']):has("
        )
    );
    assert!(css.contains("html[data-color-mode='dark']:has("));
    assert!(css.contains("@supports selector(:has(a))"));
}

#[tokio::test]
async fn a_page_without_the_block_carries_nothing_of_it() {
    let t = setup(json!({"sections": [{"blocks": [
        {"id": "h", "type": "heading", "props": {"text": "تیتر", "level": 2}}]}]}))
    .await;
    t.set_theme(tones()).await;
    let html = t.html().await;
    for word in ["l-palettes", "pal-sw", "pal-pal"] {
        assert!(!html.contains(word), "{word}");
    }
}

#[tokio::test]
async fn the_rules_use_logical_properties_and_stay_light() {
    let t = setup(doc(three())).await;
    t.set_theme(tones()).await;
    let css = page_style(&t.html().await);
    for physical in [
        "left", "right", "-top", "top:", "bottom", "margin:", "{width:", ";width:", "height",
    ] {
        assert!(!css.contains(physical), "{physical} in the palette rules");
    }
    // Measured at the first build: tighten this to the size seen.
    assert!(css.len() < 24_000, "{} bytes of page style", css.len());
}

#[tokio::test]
async fn a_choice_that_names_no_tone_is_refused_at_save() {
    let t = setup(doc(three())).await;
    let bad = doc(json!([
        {"name": "a", "primary": "tone-9", "accent": "tone-1"},
        {"name": "b", "primary": "own", "accent": "own"}
    ]));
    let page = json!({"slug": "b", "title": "t", "published": true, "doc": bad});
    let refused = t
        .state
        .commands
        .run(&t.admin, "page.create", json!({"data": page}))
        .await;
    assert!(refused.is_err(), "tone-9 must not be a choice");
    // One choice is not a choice; seven is too many.
    for choices in [
        json!([{"name": "a", "primary": "own", "accent": "own"}]),
        json!(
            (1..=7)
                .map(|n| json!({"name": format!("p{n}"), "primary": "own", "accent": "own"}))
                .collect::<Vec<_>>()
        ),
    ] {
        let page = json!({"slug": "c", "title": "t", "published": true, "doc": doc(choices)});
        assert!(
            t.state
                .commands
                .run(&t.admin, "page.create", json!({"data": page}))
                .await
                .is_err()
        );
    }
}

#[tokio::test]
async fn every_accepted_palette_passes_the_derivation_gate_in_both_modes() {
    use karb_core::site::theme::ThemeSettings;
    use karb_core::theme::{derive, palette, scale::Tone};
    let theme: ThemeSettings = serde_json::from_value(theme(tones())).unwrap();
    let input = theme.input().expect("the theme has an input");
    for (primary, accent) in [
        ("tone-1", "tone-2"),
        ("tone-3", "tone-4"),
        ("own", "tone-5"),
    ] {
        let pick = |name: &str, own: karb_core::theme::Rgb| {
            if name == "own" {
                own
            } else {
                let tone = Tone::ALL.into_iter().find(|t| t.name() == name).unwrap();
                palette::tone(&input, tone)
            }
        };
        let mut alt = input.clone();
        alt.primary = pick(primary, input.primary);
        alt.accent = pick(accent, input.accent);
        let derived = derive(&alt).unwrap();
        assert!(
            derived.all_pass(),
            "{primary} {accent}: {:?}",
            derived.checks
        );
    }
}

#[tokio::test]
async fn a_site_that_sets_nothing_keeps_its_page_style_without_the_block() {
    let t = setup(json!({"sections": [{"blocks": [
        {"id": "h", "type": "heading", "props": {"text": "تیتر", "level": 2}}]}]}))
    .await;
    // Such a page has no style of its own, and setting the palette's tones
    // gives it none: it names none of them.
    assert!(!t.html().await.contains("data-page-style"));
    t.set_theme(tones()).await;
    assert!(!t.html().await.contains("data-page-style"));
}

#[tokio::test]
async fn only_the_first_block_is_drawn_and_none_in_print_or_forced_colours() {
    let one = |id: &str| {
        json!({"id": id, "type": "palettes", "props": {"choices": [
        {"name": "گرم", "primary": "tone-1", "accent": "tone-2"},
        {"name": "دریایی", "primary": "tone-3", "accent": "tone-4"}]}})
    };
    let t = setup(json!({"sections": [{"blocks": [one("pa"), one("pb")]}]})).await;
    t.set_theme(tones()).await;
    let body = t.html().await;
    let css = page_style(&body);
    assert!(
        css.contains(r#"[id="pb"].l-palettes{display:none}"#),
        "{css}"
    );
    assert!(
        !css.contains(r#"[id="pa"].l-palettes{display:none}"#),
        "{css}"
    );
    assert!(
        css.contains("@media print,(forced-colors:active){.l-palettes{display:none}}"),
        "{css}"
    );
    assert!(body.contains(r#"autocomplete="off""#));
}
