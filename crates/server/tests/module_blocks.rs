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
        BlockData, BlockDef, BlockRead, Entity, Layout, ModuleBlock, ModuleBuilder, PageError,
        PageFuture, Read, Slot, SourceDecl, SourceQuery, Value, Variant, json, sqlx,
    },
};
use karb_server::app::{AppState, build_app_with};
use karb_site::SiteModule;
use std::net::SocketAddr;
use std::sync::Arc;
use tower::ServiceExt;

struct Mod {
    id: &'static str,
    fail: bool,
}

fn answer<'a>(read: &'a mut Read, _q: &'a SourceQuery) -> PageFuture<'a> {
    Box::pin(async move {
        let n: i64 = sqlx::query_scalar("SELECT 41 + 1")
            .fetch_one(read.conn())
            .await
            .map_err(|e| PageError::Failed(e.into()))?;
        Ok(json!([{"n": n}]))
    })
}

fn broken<'a>(_read: &'a mut Read, _q: &'a SourceQuery) -> PageFuture<'a> {
    Box::pin(async { Err(PageError::Failed(anyhow::anyhow!("boom"))) })
}

/// The record each test module's source reads: one public text field.
#[derive(serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
struct Fact {
    text: String,
}

impl Entity for Fact {
    const TYPE: &'static str = "mbs_fact";
    const LABEL: &'static str = "نکته";
    const LABEL_PLURAL: &'static str = "نکته‌ها";
    const TITLE_FIELD: &'static str = "text";
}

#[derive(serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
struct BadFact {
    text: String,
}

impl Entity for BadFact {
    const TYPE: &'static str = "mbe_fact";
    const LABEL: &'static str = "نکته";
    const LABEL_PLURAL: &'static str = "نکته‌ها";
    const TITLE_FIELD: &'static str = "text";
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
        let (type_, variants, tpl, source) = if self.fail {
            m.entity::<BadFact>();
            ("mbe_note", VARIANTS_BAD, "mbe/note.html", "mbe.answer")
        } else {
            m.entity::<Fact>();
            ("mbs_note", VARIANTS_OK, "mbs/note.html", "mbs.answer")
        };
        m.source(SourceDecl {
            name: source,
            record: if self.fail { "mbe_fact" } else { "mbs_fact" },
            label: "پاسخ",
            key: "items",
            fields: &["n"],
            filters: &[],
            max_limit: 1,
            read: if self.fail { broken } else { answer },
        });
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
                layout: Layout::LEAF,
                data: BlockData {
                    reads: Some(BlockRead {
                        source,
                        limit_prop: None,
                        default_limit: 1,
                        where_props: &[],
                    }),
                    acts: None,
                asks: None,
},
            },
            group_label: "گروه",
            fixture: json!({"text": "x"}),
        });
        m.templates(&[(
            tpl,
            "<p class=\"note\">{{ block.props.text }}|{{ block.data.items[0].n }}</p>",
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
