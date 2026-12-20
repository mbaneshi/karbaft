//! Page sections from a module, rendered on the public site: the loader's
//! data, escaping, the module switched off, and a loader that fails.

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
    sdk::{
        BlockData, BlockDef, ModuleBlock, ModuleBuilder, PageError, PageFuture, Read, Slot, Value,
        Variant, json, sqlx,
    },
    site::SiteModule,
};
use karb_server::app::{AppState, build_app_with};
use std::net::SocketAddr;
use std::sync::Arc;
use tower::ServiceExt;

struct Mod {
    id: &'static str,
    fail: bool,
}

fn answer<'a>(read: &'a mut Read, _props: &'a Value) -> PageFuture<'a> {
    Box::pin(async move {
        let n: i64 = sqlx::query_scalar("SELECT 41 + 1")
            .fetch_one(read.conn())
            .await
            .map_err(|e| PageError::Failed(e.into()))?;
        Ok(json!({"n": n}))
    })
}

fn broken<'a>(_read: &'a mut Read, _props: &'a Value) -> PageFuture<'a> {
    Box::pin(async { Err(PageError::Failed(anyhow::anyhow!("boom"))) })
}

const VARIANTS_OK: &[Variant] = &[Variant {
    id: "plain",
    label: "ساده",
    hint: "h",
    description: "d",
    template: "mbs/note.html",
    deprecated: false,
}];
const VARIANTS_BAD: &[Variant] = &[Variant {
    id: "plain",
    label: "ساده",
    hint: "h",
    description: "d",
    template: "mbe/note.html",
    deprecated: false,
}];

impl Module for Mod {
    fn manifest(&self) -> &'static str {
        Box::leak(
            format!(
                "id = \"{}\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n",
                self.id
            )
            .into_boxed_str(),
        )
    }
    fn register(&self, m: &mut ModuleBuilder) {
        let (type_, variants, tpl) = if self.fail {
            ("mbe_note", VARIANTS_BAD, "mbe/note.html")
        } else {
            ("mbs_note", VARIANTS_OK, "mbs/note.html")
        };
        m.block(ModuleBlock {
            def: BlockDef {
                type_,
                label: "یادداشت",
                hint: "h",
                icon: "article",
                group: self.id,
                description: "d",
                schema: json!({"type": "object", "properties": {"text": {"type": "string"}}, "required": ["text"], "additionalProperties": false}),
                variants,
                slot: Slot::Page,
                version: 1,
                data: BlockData::NONE,
            },
            group_label: "گروه",
            fixture: json!({"text": "x"}),
            load: Some(if self.fail { broken } else { answer }),
        });
        m.templates(&[(
            tpl,
            "<p class=\"note\">{{ block.props.text }}|{{ block.data.n }}</p>",
        )]);
    }
}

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
    let config = Config::minimal(dir.path());
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.push(Box::new(Mod {
        id: "mbs",
        fail: false,
    }));
    modules.push(Box::new(Mod {
        id: "mbe",
        fail: true,
    }));
    let caps = Capabilities::default().with_messenger(Arc::new(FakeMessenger::default()));
    let (app, state) = build_app_with(config, modules, caps).await.unwrap();
    let admin = Ctx::system(
        create_user(&state.pool, "admin", &test_password(), "admin")
            .await
            .unwrap(),
    );
    T {
        app,
        state,
        admin,
        _dir: dir,
    }
}

impl T {
    async fn page(&self, slug: &str, blocks: Value) {
        let data = json!({"slug": slug, "title": "t", "published": true, "doc": {"sections": [{"blocks": blocks}]}});
        self.state
            .commands
            .run(&self.admin, "page.create", json!({"data": data}))
            .await
            .unwrap();
    }

    async fn get(&self, path: &str) -> (StatusCode, String) {
        let mut req = Request::builder().uri(path).body(Body::empty()).unwrap();
        req.extensions_mut()
            .insert(ConnectInfo("127.0.0.1:1".parse::<SocketAddr>().unwrap()));
        let res = self.app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        (
            status,
            String::from_utf8(res.into_body().collect().await.unwrap().to_bytes().to_vec())
                .unwrap(),
        )
    }
}

fn note(id: &str, type_: &str, text: &str) -> Value {
    json!({"id": id, "type": type_, "props": {"text": text}})
}

#[tokio::test]
async fn a_module_block_renders_with_its_loader_data() {
    let t = setup().await;
    t.page("a", json!([note("n1", "mbs_note", "سلام")])).await;
    let (status, html) = t.get("/a").await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("<p class=\"note\">سلام|42</p>"), "{html}");
}

#[tokio::test]
async fn props_are_escaped() {
    let t = setup().await;
    t.page(
        "b",
        json!([note("n1", "mbs_note", "<script>alert(1)</script>")]),
    )
    .await;
    let (_, html) = t.get("/b").await;
    assert!(html.contains("&lt;script&gt;alert(1)"), "{html}");
    assert!(!html.contains("<script>alert(1)</script>"));
}

#[tokio::test]
async fn a_block_whose_module_is_off_or_whose_loader_fails_is_skipped_not_a_500() {
    let t = setup().await;
    t.page(
        "c",
        json!([
            note("n1", "mbs_note", "ببین"),
            note("n2", "mbe_note", "خراب")
        ]),
    )
    .await;
    let (status, html) = t.get("/c").await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("ببین|42") && !html.contains("خراب"), "{html}");
    t.state
        .commands
        .run(
            &t.admin,
            "modules.set_enabled",
            json!({"module": "mbs", "enabled": false}),
        )
        .await
        .unwrap();
    let (status, html) = t.get("/c").await;
    assert_eq!(status, StatusCode::OK);
    assert!(!html.contains("ببین"), "{html}");
}
