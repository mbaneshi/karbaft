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

async fn writer_on(s: &AppState) {
    s.commands
        .run(
            &ctx(s, ActorKind::Human, None),
            "settings.update",
            json!({"group": "content_writer", "version": 0, "value": {"enabled": true}}),
        )
        .await
        .unwrap();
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

fn draft(source: &str) -> Value {
    json!({"title": "عنوان", "body": "متن", "short_text": "کوتاه",
           "claims": [{"text": "با منبع", "source_id": source}, {"text": "بی‌منبع"}]})
}

#[tokio::test]
async fn a_source_must_come_from_a_fixed_step_of_the_run() {
    let dir = tempfile::tempdir().unwrap();
    let s = state(dir.path()).await;
    let owner = ctx(&s, ActorKind::Human, Some("engine:r1:3:for:owner-1"));
    let name = "content.post.publish_new";
    let off = s.commands.run(&owner, name, draft("svc-1")).await;
    assert!(matches!(off, Err(CommandError::Invalid(_))), "{off:?}");
    writer_on(&s).await;
    // A fixed step read svc-1; after the model spoke, its own call read svc-2.
    step(
        &s,
        1,
        "tool",
        json!({"result": {"items": [{"id": "svc-1"}]}}),
    )
    .await;
    step(&s, 2, "model", json!({})).await;
    step(&s, 3, "tool", json!({"result": {"id": "svc-2"}})).await;
    for source in ["svc-2", "made-up"] {
        let got = s.commands.run(&owner, name, draft(source)).await;
        assert!(
            matches!(got, Err(CommandError::Invalid(_))),
            "{source} {got:?}"
        );
    }
    // Outside a run no source is taken.
    let person = ctx(&s, ActorKind::Human, None);
    let got = s.commands.run(&person, name, draft("svc-1")).await;
    assert!(matches!(got, Err(CommandError::Invalid(_))), "{got:?}");
    assert_eq!(count(&s, "SELECT COUNT(*) FROM site_post").await, 0);

    let card = s
        .commands
        .dry_run(&person, name, draft("svc-1"))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(card["after"]["claims_without_source"], json!(["بی‌منبع"]));
    assert_eq!(count(&s, "SELECT COUNT(*) FROM site_post").await, 0);

    let out = s.commands.run(&owner, name, draft("svc-1")).await.unwrap();
    let post: String = sqlx::query_scalar("SELECT data FROM site_post WHERE id = ?")
        .bind(out["post_id"].as_str().unwrap())
        .fetch_one(&s.pool)
        .await
        .unwrap();
    assert!(post.contains("\"published\":true"), "{post}");
    assert_eq!(count(&s, "SELECT COUNT(*) FROM content_post_note").await, 1);
    assert_eq!(count(&s, "SELECT COUNT(*) FROM outbox").await, 0);
}

#[tokio::test]
async fn an_agent_only_proposes_it() {
    let dir = tempfile::tempdir().unwrap();
    let s = state(dir.path()).await;
    writer_on(&s).await;
    let agent = ctx(&s, ActorKind::Agent, None);
    let got = s
        .commands
        .run(
            &agent,
            "content.post.publish_new",
            json!({"title": "t", "body": "b"}),
        )
        .await;
    assert!(matches!(got, Err(CommandError::NeedsApproval)), "{got:?}");
    assert_eq!(count(&s, "SELECT COUNT(*) FROM site_post").await, 0);
}
