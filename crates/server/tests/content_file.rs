//! The writer's filing command: it publishes on the site only, and accepts a
//! claim's source only when a fixed step of the asking run returned it.
#![cfg(feature = "content")]

use karb_core::auth::{Actor, ActorKind};
use karb_core::capability::Capabilities;
use karb_core::command::CommandError;
use karb_core::ctx::Ctx;
use karb_core::module::Module;
use karb_core::site::SiteModule;
use karb_server::app::{AppState, build_state};
use serde_json::{Value, json};

async fn state(dir: &std::path::Path) -> AppState {
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    build_state(
        karb_core::config::Config::minimal(dir),
        modules,
        Capabilities::default(),
    )
    .await
    .unwrap()
}

fn ctx(s: &AppState, kind: ActorKind, cause: Option<&str>) -> Ctx {
    Ctx {
        lang: None,
        actor: Actor {
            sub: "owner-1".into(),
            username: "owner".into(),
            perms: vec!["*:*".into()],
            kind,
        },
        clock: s.clock.clone(),
        ids: s.ids.clone(),
        cause: cause.map(str::to_owned),
    }
}

/// A published product in a published category, and a service that is not
/// active. Written straight into the tables.
async fn records(s: &AppState) {
    for (table, id, data) in [
        (
            "shop_shop_category",
            "c1",
            json!({"name": "دسته", "published": true}),
        ),
        (
            "shop_shop_product",
            "p1",
            json!({"name": "چای", "category": "c1", "published": true, "price_rial": 1500000}),
        ),
        (
            "shop_shop_product",
            "p2",
            json!({"name": "قهوه", "category": "c1", "published": true}),
        ),
        (
            "appointments_service",
            "s1",
            json!({"name": "مشاوره", "active": false}),
        ),
    ] {
        let sql = format!(
            "INSERT INTO {table} (id, data, version, search_key, created_at, updated_at) \
             VALUES (?, ?, 1, '', '2026-01-01T00:00:00.000Z', '2026-01-01T00:00:00.000Z')"
        );
        sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(id)
            .bind(data.to_string())
            .execute(&s.pool)
            .await
            .unwrap();
    }
}

async fn step(s: &AppState, no: i64, kind: &str, output: Value) {
    sqlx::query(
        "INSERT INTO engine_step (run_id, step_no, kind, input_hash, provenance, output, status, \
         started_at) VALUES ('r1', ?, ?, '', 'internal', ?, 'done', '2026-01-01T00:00:00.000Z')",
    )
    .bind(no)
    .bind(kind)
    .bind(output.to_string())
    .execute(&s.pool)
    .await
    .unwrap();
}

async fn count(s: &AppState, sql: &'static str) -> i64 {
    sqlx::query_scalar(sql).fetch_one(&s.pool).await.unwrap()
}

/// A text the writer's own check accepts.
fn body() -> String {
    "این متنی آزمایشی دربارهٔ کالا است. ".repeat(12)
}

fn draft(source: &str) -> Value {
    json!({"title": "عنوان آزمایشی", "body": body(), "sources": [source]})
}

fn code(e: CommandError) -> String {
    match e {
        CommandError::Invalid(f) => f.codes.into_values().next().unwrap_or_default(),
        other => other.code().to_owned(),
    }
}

#[cfg(all(feature = "shop", feature = "appointments"))]
#[tokio::test]
async fn a_source_must_be_public_and_read_by_a_fixed_step_of_the_run() {
    let dir = tempfile::tempdir().unwrap();
    let s = state(dir.path()).await;
    records(&s).await;
    let owner = ctx(&s, ActorKind::Human, Some("engine:r1:3:for:owner-1"));
    let name = "content.post.publish_new";
    // A fixed step read p1; after the model spoke, its own call read p2.
    step(
        &s,
        1,
        "tool",
        json!({"result": {"items": [{"id": "p1"}, {"id": "s1"}]}}),
    )
    .await;
    step(&s, 2, "model", json!({})).await;
    step(&s, 3, "tool", json!({"result": {"id": "p2"}})).await;
    for source in ["shop_product:p2", "shop_product:none", "service:s1"] {
        let got = s
            .commands
            .run(&owner, name, draft(source))
            .await
            .unwrap_err();
        assert_eq!(code(got), "content.source_unknown", "{source}");
    }
    // Outside a run no source is taken.
    let person = ctx(&s, ActorKind::Human, None);
    let got = s
        .commands
        .run(&person, name, draft("shop_product:p1"))
        .await;
    assert_eq!(code(got.unwrap_err()), "content.source_unknown");
    assert_eq!(count(&s, "SELECT COUNT(*) FROM site_post").await, 0);

    let card = s
        .commands
        .dry_run(&person, name, draft("shop_product:p1"))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(card["after"]["sources"], json!(["shop_product:p1"]));
    assert_eq!(count(&s, "SELECT COUNT(*) FROM site_post").await, 0);

    s.commands
        .run(&owner, name, draft("shop_product:p1"))
        .await
        .unwrap();
    assert_eq!(count(&s, "SELECT COUNT(*) FROM site_post").await, 1);
    assert_eq!(count(&s, "SELECT COUNT(*) FROM outbox").await, 0);
    let again = s.commands.run(&owner, name, draft("shop_product:p1")).await;
    assert_eq!(code(again.unwrap_err()), "content.duplicate");
}

#[tokio::test]
async fn an_agent_only_proposes_it() {
    let dir = tempfile::tempdir().unwrap();
    let s = state(dir.path()).await;
    let agent = ctx(&s, ActorKind::Agent, None);
    let got = s
        .commands
        .run(&agent, "content.post.publish_new", draft("shop_product:p1"))
        .await;
    assert!(matches!(got, Err(CommandError::NeedsApproval)), "{got:?}");
    assert_eq!(count(&s, "SELECT COUNT(*) FROM site_post").await, 0);
}

#[tokio::test]
async fn a_start_is_refused_while_the_workflow_is_off() {
    let dir = tempfile::tempdir().unwrap();
    let s = state(dir.path()).await;
    let owner = ctx(&s, ActorKind::Human, None);
    let ai = json!({"group": "ai", "version": 0, "value": {"mode": "off"}});
    s.commands.run(&owner, "settings.update", ai).await.unwrap();
    let start = json!({"product_id": "p1"});
    let got = s
        .commands
        .run(&owner, "content.draft.start", start.clone())
        .await;
    assert_eq!(code(got.unwrap_err()), "content.draft.ai_off");
    let ai = json!({"group": "ai", "version": 1, "value": {"mode": "online"}});
    s.commands.run(&owner, "settings.update", ai).await.unwrap();
    let got = s.commands.run(&owner, "content.draft.start", start).await;
    assert_eq!(code(got.unwrap_err()), "content.draft.workflow_off");
    assert_eq!(
        count(&s, "SELECT COUNT(*) FROM content_draft_request").await,
        0
    );
}

/// The writer's engine files, as a site installs them, load: every command they
/// name is registered and both workflows are listed, off.
#[cfg(all(feature = "shop", feature = "appointments"))]
#[tokio::test]
async fn the_writers_engine_files_load() {
    let dir = tempfile::tempdir().unwrap();
    let engine = dir.path().join("engine");
    let files = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../modules/content/engine");
    for folder in ["agents", "workflows", "prompts"] {
        std::fs::create_dir_all(engine.join(folder)).unwrap();
        for file in std::fs::read_dir(files.join(folder)).unwrap() {
            let file = file.unwrap();
            std::fs::copy(file.path(), engine.join(folder).join(file.file_name())).unwrap();
        }
    }
    std::fs::copy(files.join("policy.toml"), engine.join("policy.toml")).unwrap();
    for (name, text) in [
        ("budgets.toml", ""),
        ("routing.toml", "[classes.writer]\nhub = [\"p1\"]\n"),
        ("nodes.toml", "this_node = \"hub\"\n[roles]\n"),
    ] {
        std::fs::write(engine.join(name), text).unwrap();
    }
    let s = state(dir.path()).await;
    let list = s
        .commands
        .run(
            &ctx(&s, ActorKind::Human, None),
            "engine.workflow.list",
            json!({}),
        )
        .await
        .unwrap()
        .to_string();
    for name in ["content_post_product", "content_post_service"] {
        assert!(list.contains(name), "{name}: {list}");
    }
}

/// A draft about p1 that states `claim`.
fn claiming(claim: &str) -> Value {
    let body = format!("{}{claim}", body());
    json!({"title": "عنوان آزمایشی", "body": body, "sources": ["shop_product:p1"]})
}

#[cfg(all(feature = "shop", feature = "appointments"))]
#[tokio::test]
async fn numbers_and_sources_are_checked_on_the_card_and_again_at_publishing() {
    let dir = tempfile::tempdir().unwrap();
    let s = state(dir.path()).await;
    records(&s).await;
    step(&s, 1, "tool", json!({"items": [{"id": "p1"}]})).await;
    let owner = ctx(&s, ActorKind::Human, Some("engine:r1:3:for:owner-1"));
    let name = "content.post.publish_new";

    // A made-up number; "1" is in the category's id only, which is not a fact
    // about the product. A made-up source.
    for (input, expected) in [
        (claiming("قیمت ۹۰٬۰۰۰ تومان است."), "content.unknown_number"),
        (claiming("ضمانت ۱ ساله دارد."), "content.unknown_number"),
        (draft("shop_product:none"), "content.source_unknown"),
    ] {
        let card = s.commands.dry_run(&owner, name, input.clone()).await;
        assert_eq!(code(card.unwrap_err()), expected, "card: {input}");
        let done = s.commands.run(&owner, name, input.clone()).await;
        assert_eq!(code(done.unwrap_err()), expected, "publish: {input}");
    }

    // The price changes between the card and the approval.
    let input = claiming("قیمت ۱۵۰٬۰۰۰ تومان است.");
    s.commands
        .dry_run(&owner, name, input.clone())
        .await
        .unwrap();
    sqlx::query(
        "UPDATE shop_shop_product SET data = json_set(data, '$.price_rial', 1600000) \
         WHERE id = 'p1'",
    )
    .execute(&s.pool)
    .await
    .unwrap();
    let done = s.commands.run(&owner, name, input).await;
    assert_eq!(code(done.unwrap_err()), "content.unknown_number");
    assert_eq!(count(&s, "SELECT COUNT(*) FROM site_post").await, 0);
}
