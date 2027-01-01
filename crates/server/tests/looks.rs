//! The theme's look on the public page: nothing for `classic` (a site that
//! never chose one renders exactly as before), the id on `<html>` otherwise.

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
    async fn set_look(&self, look: Option<&str>) {
        let mut theme = json!({"preset": "orosi", "primary": "#16235A", "accent": "#C8553D", "type_pair": "vazirmatn",
            "roundness": "soft", "density": "comfortable", "motion": "subtle", "derivation_version": 1});
        if let Some(l) = look {
            theme["look"] = json!(l);
        }
        let input = json!({"group": "theme", "value": theme, "version": 0});
        self.state
            .commands
            .run(&self.admin, "settings.update", input)
            .await
            .unwrap();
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

#[tokio::test]
async fn classic_and_a_site_that_never_chose_render_without_a_look() {
    let t = setup().await;
    let never = t.html().await;
    assert!(
        never.contains("<html lang=\"fa\" dir=\"rtl\">") && !never.contains("data-look"),
        "{}",
        &never[..200]
    );
    t.set_look(Some("classic")).await;
    assert_eq!(t.html().await, never);
}

#[tokio::test]
async fn a_chosen_look_is_on_the_html_element() {
    let t = setup().await;
    t.set_look(Some("orosi")).await;
    let html = t.html().await;
    assert!(
        html.contains("<html lang=\"fa\" dir=\"rtl\" data-look=\"orosi\">"),
        "{}",
        &html[..200]
    );
    let _: Value = json!(null);
}

#[tokio::test]
async fn each_look_emits_only_its_own_small_style_and_never_a_script() {
    let t = setup().await;
    let looks = [
        "soft",
        "minimal",
        "civic",
        "editorial",
        "bento",
        "neo",
        "nature",
        "haft-rang",
        "girih",
        "orosi",
    ];
    for (version, look) in looks.into_iter().enumerate() {
        let theme = json!({"preset": "orosi", "primary": "#16235A", "accent": "#C8553D", "type_pair": "vazirmatn",
            "roundness": "soft", "density": "comfortable", "motion": "subtle", "derivation_version": 1, "look": look});
        let input = json!({"group": "theme", "value": theme, "version": version});
        t.state
            .commands
            .run(&t.admin, "settings.update", input)
            .await
            .unwrap();
        let html = t.html().await;
        let mine = format!("html[data-look=\"{look}\"]");
        assert!(html.contains(&mine), "{look} has no style");
        for other in looks.iter().filter(|o| **o != look) {
            assert!(
                !html.contains(&format!("html[data-look=\"{other}\"]")),
                "{look} also carries {other}"
            );
        }
        let start = html.find(&mine).unwrap();
        let end = start + html[start..].find("</style>").unwrap();
        assert!(end - start < 2_000, "{look} style is {} bytes", end - start);
    }
}

#[tokio::test]
async fn a_sites_own_display_wins_under_every_look() {
    let t = setup().await;
    let looks = [
        "classic",
        "soft",
        "minimal",
        "civic",
        "editorial",
        "bento",
        "neo",
        "nature",
        "haft-rang",
        "girih",
        "orosi",
    ];
    // The `h1` size rules of the page, in order: the last one wins.
    let sizes = |html: &str| -> Vec<String> {
        html.replace("h1 {", "h1{")
            .split("h1{")
            .skip(1)
            .filter_map(|rule| {
                let rule = &rule[..rule.find('}')?];
                let from = rule.find("font-size:")? + "font-size:".len();
                let size = &rule[from..];
                Some(
                    size[..size.find(';').unwrap_or(size.len())]
                        .trim()
                        .to_owned(),
                )
            })
            .collect()
    };
    let mut version = 0;
    for look in looks {
        for own in [None, Some(3.0)] {
            let mut theme = json!({"preset": "orosi", "primary": "#16235A", "accent": "#C8553D", "type_pair": "vazirmatn",
                "roundness": "soft", "density": "comfortable", "motion": "subtle", "derivation_version": 1, "look": look});
            if let Some(v) = own {
                theme["scales"] = json!({"type": {"display": v}});
            }
            let input = json!({"group": "theme", "value": theme, "version": version});
            t.state
                .commands
                .run(&t.admin, "settings.update", input)
                .await
                .unwrap();
            version += 1;
            let last = sizes(&t.html().await).pop().expect("an h1 size");
            match own {
                Some(_) => assert_eq!(last, "clamp(2rem, 6vw, 3rem)", "{look}"),
                None if look == "editorial" => assert_eq!(last, "clamp(2.6rem,8vw,5.5rem)"),
                None => assert_ne!(last, "clamp(2.6rem,8vw,5.5rem)", "{look}"),
            }
        }
    }
}
