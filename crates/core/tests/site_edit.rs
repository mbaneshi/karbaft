use karb_core::auth::create_user;
use karb_core::command::{CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::events::Bus;
use karb_core::module::{Capabilities, ModuleRegistry};
use karb_core::policy::RolePolicy;
use karb_core::settings::Registry;
use karb_core::site::{Block, Page};
use karb_site::SiteModule;
use karb_site::change::{add_block, set_block};
use serde_json::{Value, json};
use std::sync::Arc;

fn home() -> Page {
    karb_module_blocks::install();
    serde_json::from_value(json!({
        "slug": "home", "title": "خانه", "published": true,
        "doc": {"sections": [
            {"blocks": [{"id": "hero", "type": "hero",
                "props": {"title": "سلام", "cta_href": "/contact"}}]},
            {"blocks": [{"id": "services", "type": "text", "props": {"markdown": "خدمات"}}]},
            {"blocks": [{"id": "footer", "type": "text", "props": {"markdown": "پایان"}}]},
        ]}
    }))
    .unwrap()
}

fn form(id: &str) -> Block {
    Block {
        id: id.into(),
        type_: "form".into(),
        variant: None,
        props: json!({"target": "lead"}),
        version: None,
        style: None,
        bind: None,
        on: None,
        children: vec![],
    }
}

fn codes(e: karb_core::command::FieldErrors) -> Vec<(String, String)> {
    e.codes.into_iter().collect()
}

#[test]
fn set_block_changes_hero_title() {
    let out = set_block(&home(), "hero", &json!({"title": "عنوان تازه"})).unwrap();
    let props = &out.doc.sections[0].blocks[0].props;
    assert_eq!(props["title"], "عنوان تازه");
    assert_eq!(props["cta_href"], "/contact");
    let out = set_block(&out, "hero", &json!({"cta_href": null})).unwrap();
    assert!(
        out.doc.sections[0].blocks[0]
            .props
            .get("cta_href")
            .is_none()
    );
}

#[test]
fn set_block_unknown_id() {
    let e = set_block(&home(), "nope", &json!({"title": "x"})).unwrap_err();
    assert_eq!(codes(e), [("/block_id".into(), "block.not_found".into())]);
}

#[test]
fn set_block_rejects_javascript_href() {
    let e = set_block(&home(), "hero", &json!({"cta_href": "javascript:alert(1)"})).unwrap_err();
    assert!(e.contains_key("/props/cta_href"), "{e:?}");
}

#[test]
fn add_form_after_services() {
    let out = add_block(&home(), Some("services"), &form("contact2")).unwrap();
    assert_eq!(out.doc.sections.len(), 4);
    let ids: Vec<_> = out.doc.sections[2]
        .blocks
        .iter()
        .map(|b| b.id.as_str())
        .collect();
    assert_eq!(ids, ["contact2"]);
    assert_eq!(out.doc.sections[3].blocks[0].id, "footer");
    let last = add_block(&home(), None, &form("tail")).unwrap();
    assert_eq!(last.doc.sections[3].blocks[0].id, "tail");
}

#[test]
fn add_block_errors() {
    let e = add_block(&home(), None, &form("hero")).unwrap_err();
    assert_eq!(codes(e), [("/block/id".into(), "block.taken".into())]);
    let e = add_block(&home(), Some("nope"), &form("x1")).unwrap_err();
    assert_eq!(codes(e), [("/after".into(), "block.not_found".into())]);
    let bad = Block {
        id: "x2".into(),
        type_: "video".into(),
        variant: None,
        props: json!({}),
        version: None,
        style: None,
        bind: None,
        on: None,
        children: vec![],
    };
    let e = add_block(&home(), None, &bad).unwrap_err();
    assert_eq!(codes(e), [("/block/type".into(), "block.type".into())]);
    let e = add_block(&home(), None, &form("Bad_Id")).unwrap_err();
    assert_eq!(codes(e), [("/block/id".into(), "block.id".into())]);
}

struct T {
    _dir: tempfile::TempDir,
    pool: sqlx::SqlitePool,
    commands: Commands,
    admin: Ctx,
}

async fn setup() -> (T, String) {
    karb_module_blocks::install();
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let admin = create_user(&pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    let mut settings = Registry::new();
    ModuleRegistry::build(
        vec![Box::new(SiteModule)],
        vec![],
        pool.clone(),
        &mut settings,
        &mut commands,
        &Capabilities::default(),
        Arc::new(karb_core::clock::SystemClock),
        Arc::new(karb_core::ids::UuidV7),
        Bus::new(),
    )
    .await
    .unwrap();
    let t = T {
        _dir: dir,
        pool,
        commands,
        admin: Ctx::system(admin),
    };
    let out = t
        .commands
        .run(
            &t.admin,
            "page.create",
            json!({"data": serde_json::to_value(home()).unwrap()}),
        )
        .await
        .unwrap();
    let id = out["id"].as_str().unwrap().to_owned();
    (t, id)
}

#[tokio::test]
async fn set_block_command_conflict() {
    let (t, id) = setup().await;
    let input =
        |v: i64| json!({"page_id": id, "version": v, "block_id": "hero", "props": {"title": "نو"}});
    let out: Value = t
        .commands
        .run(&t.admin, "page.set_block", input(1))
        .await
        .unwrap();
    assert_eq!(out["version"], 2);
    let err = t
        .commands
        .run(&t.admin, "page.set_block", input(1))
        .await
        .unwrap_err();
    assert!(
        matches!(err, CommandError::EntityConflict { current: 2 }),
        "{err:?}"
    );
    assert_eq!(err.code(), "entity.conflict");
    let out = t
        .commands
        .run(
            &t.admin,
            "page.add_block",
            json!({"page_id": id, "version": 2, "after": null,
            "block": {"id": "c2", "type": "form", "props": {"target": "lead"}}}),
        )
        .await;
    assert!(out.is_ok(), "{out:?}");
}

#[tokio::test]
async fn set_block_event_logged() {
    let (t, id) = setup().await;
    t.commands
        .run(
            &t.admin,
            "page.set_block",
            json!({"page_id": id, "version": 1, "block_id": "hero", "props": {"title": "نو"}}),
        )
        .await
        .unwrap();
    let rows: Vec<(String, String)> = sqlx::query_as(
        "SELECT event, actor FROM event_log WHERE entity_type = 'page' AND event = 'page.updated'",
    )
    .fetch_all(&t.pool)
    .await
    .unwrap();
    assert_eq!(
        rows,
        [("page.updated".to_owned(), t.admin.actor.sub.clone())]
    );
}
