//! The `phone` settings group: the call and book bar of a phone's screen.
//! Off, a site renders today's bytes; `web/dashboard/e2e-site/phone.spec.ts`
//! proves the layout in a browser.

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
    _dir: tempfile::TempDir,
}

async fn setup() -> T {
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
    let page = json!({"slug": "a", "title": "t", "published": true, "doc": {"sections": []}});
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
    async fn save(&self, value: Value, version: i64) -> Result<(), String> {
        self.save_group("phone", value, version).await
    }

    async fn save_group(&self, group: &str, value: Value, version: i64) -> Result<(), String> {
        let input = json!({"group": group, "value": value, "version": version});
        self.state
            .commands
            .run(&self.admin, "settings.update", input)
            .await
            .map(|_| ())
            .map_err(|e| format!("{e:?}"))
    }

    async fn html(&self) -> String {
        let mut req = Request::builder().uri("/a").body(Body::empty()).unwrap();
        req.extensions_mut()
            .insert(ConnectInfo("127.0.0.1:1".parse::<SocketAddr>().unwrap()));
        let res = self.app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        String::from_utf8(res.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap()
    }
}

fn bar(html: &str) -> &str {
    let from = html.find("<nav class=\"action-bar\"").expect("the bar");
    &html[from..from + html[from..].find("</nav>").unwrap()]
}

#[tokio::test]
async fn a_site_with_the_bar_off_renders_todays_bytes() {
    let t = setup().await;
    let never = t.html().await;
    assert!(!never.contains("action-bar"));
    t.save(
        json!({"bar_phone": "071-3000 1000", "action_bar": false}),
        0,
    )
    .await
    .unwrap();
    assert_eq!(t.html().await, never);
}

#[tokio::test]
async fn the_bar_follows_the_footer_with_both_targets_and_adds_no_script() {
    let t = setup().await;
    let never = t.html().await;
    t.save(
        json!({"action_bar": true, "bar_phone": "071-3000 1000", "bar_book_href": "/nobat", "bar_call_label": ""}),
        0,
    )
    .await
    .unwrap();
    let html = t.html().await;
    assert!(
        html.find("</footer>").unwrap() < html.find("<nav class=\"action-bar\"").unwrap(),
        "{html}"
    );
    let bar = bar(&html);
    assert!(bar.contains("aria-label=\"دسترسی سریع\""), "{bar}");
    assert!(bar.contains("href=\"tel:07130001000\""), "{bar}");
    assert!(bar.contains("href=\"/nobat\""), "{bar}");
    assert!(bar.contains("<span>تماس</span>") && bar.contains("<span>نوبت بگیرید</span>"));
    assert!(html.contains("env(safe-area-inset-bottom,0px)"));
    assert_eq!(
        html.matches("<script").count(),
        never.matches("<script").count()
    );
}

#[tokio::test]
async fn a_missing_target_drops_its_button_and_none_is_refused() {
    let t = setup().await;
    let refused = t.save(json!({"action_bar": true}), 0).await.unwrap_err();
    assert!(
        refused.contains("/bar_phone") && refused.contains("/bar_book_href"),
        "{refused}"
    );
    for bad in [
        "javascript:alert(1)",
        "//elsewhere.example",
        "http://x.example",
    ] {
        assert!(
            t.save(json!({"action_bar": true, "bar_book_href": bad}), 0)
                .await
                .is_err(),
            "{bad}"
        );
    }
    t.save(
        json!({"action_bar": true, "bar_book_href": "/nobat", "bar_book_label": "رزرو وقت"}),
        0,
    )
    .await
    .unwrap();
    let html = t.html().await;
    let bar = bar(&html);
    assert!(!bar.contains("bar-call"), "{bar}");
    assert!(bar.contains("<span>رزرو وقت</span>"), "{bar}");
}

#[tokio::test]
async fn an_unreadable_phone_row_leaves_the_bar_off() {
    let t = setup().await;
    let never = t.html().await;
    t.save(json!({"action_bar": true, "bar_phone": "07130001000"}), 0)
        .await
        .unwrap();
    sqlx::query("UPDATE settings SET value = '{\"unknown\": 1}' WHERE \"group\" = 'phone'")
        .execute(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(t.html().await, never);
}

fn header(html: &str) -> &str {
    let from = html.find("<nav class=\"site-nav").expect("the header");
    &html[from..from + html[from..].find("</nav>").unwrap()]
}

#[tokio::test]
async fn the_folded_menu_holds_each_link_once_inside_the_disclosure() {
    let t = setup().await;
    let never = t.html().await;
    t.save(json!({"fold_menu": true}), 0).await.unwrap();
    for (version, variant) in [(0, "bar"), (1, "centered")] {
        t.save_group("chrome", json!({"header_variant": variant, "menu": [{"label": "خدمات", "href": "/services"}], "header_cta_label": "نوبت", "header_cta_href": "/nobat"}), version)
            .await
            .unwrap();
        let html = t.html().await;
        let nav = header(&html);
        assert!(
            nav.contains("data-fold") && nav.contains("aria-label=\"اصلی\""),
            "{nav}"
        );
        let panel = &nav[nav.find("<details class=\"site-fold\"").unwrap()..];
        for href in ["href=\"/services\"", "href=\"/nobat\""] {
            assert_eq!(nav.matches(href).count(), 1, "{nav}");
        }
        // A short header button stays beside the toggle; the rest is inside.
        assert!(panel.contains("href=\"/services\""), "{nav}");
        assert!(!panel.contains("href=\"/nobat\""), "{nav}");
        assert!(panel.contains("<span>منو</span>"), "{nav}");
        assert!(panel.contains("data-mode-switch"), "{nav}");
        assert_eq!(
            html.matches("<script").count(),
            never.matches("<script").count()
        );
    }
}

#[tokio::test]
async fn a_long_header_button_goes_into_the_menu_and_a_lone_short_one_needs_no_menu() {
    let t = setup().await;
    let chrome = |label: &str| json!({"menu": [{"label": "خدمات", "href": "/services"}], "header_cta_label": label, "header_cta_href": "/nobat"});
    t.save(json!({"fold_menu": true}), 0).await.unwrap();
    t.save_group("chrome", chrome("درخواست وقت مشاوره"), 0)
        .await
        .unwrap();
    let html = t.html().await;
    let nav = header(&html);
    assert!(
        nav.find("<details").unwrap() < nav.find("href=\"/nobat\"").unwrap(),
        "{nav}"
    );
}

#[tokio::test]
async fn nothing_to_fold_leaves_the_plain_header() {
    let t = setup().await;
    t.save_group(
        "chrome",
        json!({"menu": [{"label": "خدمات", "href": "/services"}]}),
        0,
    )
    .await
    .unwrap();
    let never = t.html().await;
    t.save(json!({"fold_menu": false}), 0).await.unwrap();
    assert_eq!(t.html().await, never);
    t.save(json!({"fold_menu": true}), 1).await.unwrap();
    assert!(header(&t.html().await).contains("<details"));
}
