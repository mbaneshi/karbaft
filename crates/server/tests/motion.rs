//! Motion as data (UI primitives stage 6a, #670, ADR 0046): reduced motion
//! is a checked rule over a page's whole CSS, and motion adds no script.
//! The fixture page uses every step; `web/dashboard/e2e-site/motion.spec.ts`
//! builds the same page in a browser.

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

#[path = "common/motion.rs"]
mod motion_check;
use motion_check::{all_styles, motion_breaches};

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
    version: std::sync::atomic::AtomicI64,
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
    let page = json!({"slug": "motion", "title": "حرکت", "published": true, "doc": doc});
    state
        .commands
        .run(&admin, "page.create", json!({"data": page}))
        .await
        .unwrap();
    T {
        app,
        state,
        admin,
        version: 0.into(),
        _dir: dir,
    }
}

impl T {
    async fn set_theme(&self, extra: Value) {
        let mut theme = json!({"preset": "orosi", "primary": "#16235A", "accent": "#C8553D",
            "type_pair": "vazirmatn", "roundness": "soft", "density": "comfortable",
            "motion": "subtle", "derivation_version": 1});
        for (k, v) in extra.as_object().unwrap() {
            theme[k] = v.clone();
        }
        let version = self
            .version
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let input = json!({"group": "theme", "value": theme, "version": version});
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
}

fn leaf(id: &str, type_: &str, props: Value, style: Value) -> Value {
    let mut n = json!({"id": id, "type": type_, "props": props});
    if !style.is_null() {
        n["style"] = style;
    }
    n
}

fn text(id: &str, style: Value) -> Value {
    let words = "یک بند نمونه که صفحه را بلند می‌کند تا روی گوشی بشود آن را پیمود. ".repeat(6);
    leaf(id, "text", json!({"markdown": words}), style)
}

/// Five sections: a hero that rises; a card list that lifts; a box that
/// glows holding a heading that fades and an image that zooms; a stack of
/// three texts that rise; a still text between them, so the page scrolls
/// at 360 px. With `motion` false the same page without a motion key.
fn fixture_page(motion: bool) -> Value {
    let m = |v: Value| if motion { v } else { Value::Null };
    let hero = leaf(
        "m-hero",
        "hero",
        json!({"title": "حرکت به اندازهٔ سایت", "subtitle": "ورود و نشانگر، به اندازهٔ گام‌های سایت"}),
        m(json!({"enter": "rise"})),
    );
    let cards = leaf(
        "m-cards",
        "cards",
        json!({"title": "سه کارت", "items": [
            {"title": "یک", "body": "کارت نخست."},
            {"title": "دو", "body": "کارت دوم."},
            {"title": "سه", "body": "کارت سوم."}]}),
        m(json!({"hover": "lift", "scroll": "drift"})),
    );
    let mut boxed = json!({"id": "m-box", "type": "box", "props": {}, "children": [
        leaf("m-heading", "heading", json!({"text": "تیتری که پیدا می‌شود", "level": 2}),
            m(json!({"enter": "fade"}))),
        leaf("m-image", "image", json!({"image_src": "/static/samples/room.svg",
            "image_alt": "نمای اتاق"}), m(json!({"enter": "zoom"}))),
    ]});
    if motion {
        boxed["style"] = json!({"hover": "glow"});
    }
    let stack = json!({"id": "m-stack", "type": "stack", "props": {}, "children": [
        text("m-text-1", m(json!({"enter": "rise"}))),
        text("m-text-2", m(json!({"enter": "rise"}))),
        text("m-text-3", m(json!({"enter": "rise"}))),
    ]});
    json!({"sections": [
        {"blocks": [hero]},
        {"blocks": [cards]},
        {"blocks": [text("m-still", Value::Null)]},
        {"blocks": [boxed]},
        {"blocks": [stack]},
    ]})
}

#[test]
fn the_checker_catches_an_ungated_animation() {
    for bad in [
        ".a{animation:x 1s}",
        ".a{transition:opacity .3s}",
        ".a{animation:x linear both}",
        "@media (min-width:1px){.a{transition:all 200ms}}",
        ".a{transition:transform var(--motion-fast) ease-out, opacity .2s}",
        "@supports (animation-timeline:view()){.a{animation:x linear both}}",
        ".a{animation-duration:1s}",
        ".a{color:red",
        ".a{color:red}}",
    ] {
        assert!(!motion_breaches(bad).is_empty(), "{bad}");
    }
    for fine in [
        ".a{transition:transform var(--motion-fast) ease-out}",
        ".a{animation:x calc(var(--motion-base) * 40) linear infinite}",
        ".a{animation:none}",
        ".a{transition:none}",
        ".a{transition-duration:0ms}",
        "@media (prefers-reduced-motion:no-preference){.a{animation:x 1s}}",
        "@media (prefers-reduced-motion: no-preference){.a{animation:x 1s}}",
        "@media (hover:hover) and (prefers-reduced-motion:no-preference){.a{transition:transform 1s}}",
        "@keyframes x{from{opacity:0}}",
        "/* .a{animation:x 1s} */ .b{color:red}",
        ".a{opacity:.5;scale:.94}",
    ] {
        assert_eq!(motion_breaches(fine), Vec::<String>::new(), "{fine}");
    }
    let lines = motion_breaches("@media (min-width:1px){.a{color:red;transition:all 200ms}}");
    assert_eq!(
        lines,
        ["@media (min-width:1px) .a { transition:all 200ms }"]
    );
    assert_eq!(
        all_styles("<p><style>a{}</style><style data-x>b{}</style></p>"),
        "a{}\nb{}\n"
    );
}

#[tokio::test]
async fn the_default_theme_passes_the_reduced_motion_check() {
    let t = setup(json!({"sections": [{"blocks": [text("t1", Value::Null)]}]})).await;
    for uri in ["/", "/motion"] {
        let html = t.get(uri).await;
        let css = all_styles(&html);
        assert!(css.contains("site-edge"), "base.html's CSS is read");
        assert_eq!(motion_breaches(&css), Vec::<String>::new(), "{uri}");
    }
}

#[tokio::test]
async fn every_motion_step_passes_the_reduced_motion_check() {
    karb_core::site::node::write_scroll_in_tests();
    let t = setup(fixture_page(true)).await;
    let looks: Vec<&str> = karb_core::theme::scale::looks()
        .iter()
        .map(|l| l.id.as_str())
        .collect();
    assert!(looks.len() >= 10, "{looks:?}");
    for motion in ["none", "subtle", "expressive"] {
        for look in &looks {
            t.set_theme(json!({"motion": motion, "look": look})).await;
            let html = t.get("/motion").await;
            let css = all_styles(&html);
            let breaches = motion_breaches(&css);
            assert!(breaches.is_empty(), "{motion} {look}: {breaches:?}");
            let has = |s: &str| css.contains(s);
            if motion == "none" {
                assert!(
                    !has("karb-enter") && !has("karb-scroll") && !has("[id=\"m-box\"]:hover"),
                    "{look}"
                );
            } else {
                for want in [
                    "@keyframes karb-enter-fade",
                    "@keyframes karb-enter-rise",
                    "@keyframes karb-enter-zoom",
                    "@keyframes karb-scroll-drift",
                    "section>.block[id=\"m-cards\"]{animation:karb-scroll-drift linear both;animation-timeline:view();animation-range:cover 0% cover 100%}",
                    "section>.block[id=\"m-cards\"]:hover{transform:",
                    "section>.block[id=\"m-box\"]:hover{box-shadow:",
                    ".l>.block[id=\"m-text-3\"]{animation:karb-enter-rise",
                ] {
                    assert!(has(want), "{motion} {look}: {want}");
                }
            }
        }
    }
}

/// Script on a page: the number of `<script` and the bytes of decorative
/// script (the measure of `public.rs: public_chrome_icon_switch_and_script_budget`).
fn scripts(html: &str) -> (usize, usize) {
    let decorative = html
        .split("<script")
        .skip(1)
        .filter(|s| !s.starts_with(" data-bazdid"))
        .map(|s| s.find("</script>").unwrap())
        .sum();
    (html.matches("<script").count(), decorative)
}

#[tokio::test]
async fn motion_adds_no_script() {
    karb_core::site::node::write_scroll_in_tests();
    let moving = setup(fixture_page(true)).await;
    let still = setup(fixture_page(false)).await;
    for motion in ["subtle", "expressive"] {
        moving.set_theme(json!({"motion": motion})).await;
        still.set_theme(json!({"motion": motion})).await;
        let a = moving.get("/motion").await;
        let b = still.get("/motion").await;
        assert!(a.contains("karb-enter-rise"), "the motion page moves");
        assert_eq!(scripts(&a), scripts(&b), "{motion}");
        assert!(scripts(&a).1 < 2048, "{:?}", scripts(&a));
    }
}

#[tokio::test]
async fn floating_stops_with_the_page_s_button_and_a_still_page_has_none() {
    karb_core::site::node::write_motion_in_tests();
    karb_core::site::node::write_look_in_tests();
    let doc = |motion: bool| {
        let mut badge =
            json!({"id": "bd", "type": "button", "props": {"label": "رزرو", "href": "/"}});
        if motion {
            badge["style"] = json!({"motion": "floating"});
        }
        let head = json!({"id": "hd", "type": "heading", "props": {"text": "رزرو", "level": 1}});
        json!({"sections": [{"blocks": [head]}, {"blocks": [badge]}]})
    };
    let page = |d: Value| async move {
        let t = setup(d).await;
        t.get("/motion").await
    };
    let html = page(doc(true)).await;
    for part in [
        "@keyframes karb-float",
        "@media (prefers-reduced-motion:no-preference){:root:not([data-still]) section>.block[id=\"bd\"]{animation:karb-float",
        "data-motion-stop aria-pressed=\"false\" hidden>توقف حرکت</button>",
        "<script data-motion-first>",
        "@media (prefers-reduced-motion:reduce){.motion-bar{display:none}}",
    ] {
        assert!(html.contains(part), "{part}: {html}");
    }
    // The button stands where the movement begins: after what comes before the
    // moving block, right ahead of it, once.
    let at = |part: &str| html.find(part).unwrap();
    assert!(at("id=\"hd\"") < at("motion-stop\"") && at("motion-stop\"") < at("id=\"bd\""));
    assert_eq!(html.matches("class=\"motion-stop\"").count(), 1);
    let scripts: usize = html
        .split("<script")
        .skip(1)
        .filter(|s| !s.starts_with(" data-bazdid"))
        .map(|s| s.split("</script>").next().unwrap().len())
        .sum();
    assert!(scripts < 2048, "{scripts}");
    let still = page(doc(false)).await;
    assert!(!still.contains("data-motion-stop") && !still.contains("karb-float"));
}
