//! Steps on a node (#670 package 1): a size on a text node, the site's
//! palette on a section and a box, on the public page. The first test
//! freezes what bands, headings, paragraphs and buttons render as before
//! any of it existed.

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

fn golden(file: &str, body: &str) {
    let path = format!(
        "{}/tests/fixtures/golden/{file}",
        env!("CARGO_MANIFEST_DIR")
    );
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::write(&path, body).unwrap();
    }
    let want = std::fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("missing {path}; run with UPDATE_GOLDEN=1"));
    assert_eq!(body, want, "{file} changed; this stage must not change it");
}

const BANDS: [&str; 4] = ["light", "muted", "brand", "inverse"];

/// A section on each band holding headings of every level, every paragraph
/// variant and both button kinds, then a box on each surface.
fn base_doc() -> Value {
    let mut sections = vec![];
    for band in BANDS {
        let mut blocks = vec![];
        for level in 1..=4 {
            blocks.push(json!({"id": format!("{band}-h{level}"), "type": "heading",
                "props": {"text": "تیتر", "level": level}}));
        }
        for v in ["default", "muted", "lead", "strong", "price", "marker"] {
            blocks.push(
                json!({"id": format!("{band}-p-{v}"), "type": "paragraph", "variant": v,
                "props": {"text": "نوشته"}}),
            );
        }
        for kind in ["primary", "quiet"] {
            blocks.push(json!({"id": format!("{band}-b-{kind}"), "type": "button",
                "props": {"label": "دکمه", "href": "/", "kind": kind}}));
        }
        sections.push(json!({"band": band, "blocks": blocks}));
    }
    let boxes: Vec<Value> = BANDS
        .iter()
        .map(|s| {
            json!({"id": format!("box-{s}"), "type": "box", "props": {}, "style": {"surface": s},
                "children": [{"id": format!("box-{s}-p"), "type": "paragraph",
                    "props": {"text": "در کادر"}}]})
        })
        .collect();
    sections.push(json!({"blocks": boxes}));
    json!({"sections": sections})
}

#[tokio::test]
async fn bands_headings_and_buttons_render_unchanged() {
    let t = setup(base_doc()).await;
    let mut out = String::new();
    for look in ["classic", "editorial", "neo"] {
        t.set_theme(json!({"look": look})).await;
        out += &format!("== {look} ==\n{}\n", t.html().await);
    }
    golden("steps_base.html", &out);
}
