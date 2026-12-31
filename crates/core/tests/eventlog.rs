use karb_core::auth::{Actor, ActorKind};
use karb_core::command::{CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::eventlog::{self, NewEvent};
use karb_core::events::Bus;
use karb_core::notify::NotifySettings;
use karb_core::policy::RolePolicy;
use karb_core::settings::commands::UpdateSettings;
use karb_core::settings::{Registry, SettingsStore};
use karb_pages::settings::site::SiteSettings;
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::Arc;

struct T {
    _dir: tempfile::TempDir,
    pool: SqlitePool,
    commands: Commands,
    admin: Ctx,
}

async fn setup() -> T {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    // A hand-built admin, not `create_user`: that writes its own
    // `user.created` event, and these tests count from an empty log.
    let admin = Actor {
        sub: "admin-1".into(),
        username: "admin".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Human,
    };
    let mut registry = Registry::new();
    registry.register::<SiteSettings>();
    registry.register::<NotifySettings>();
    let store = SettingsStore::new(pool.clone(), Arc::new(registry), Bus::new());
    let mut commands = Commands::new(Arc::new(RolePolicy));
    commands.register(UpdateSettings::new(store));
    T {
        _dir: dir,
        pool,
        commands,
        admin: Ctx::system(admin),
    }
}

fn input(name: &str, version: i64) -> Value {
    json!({
        "group": "site",
        "version": version,
        "value": { "name": name, "tagline": "", "primary_color": "#16235A", "show_tagline": true }
    })
}

type Row = (
    i64,
    String,
    Option<String>,
    Option<String>,
    String,
    String,
    String,
);

async fn rows(pool: &SqlitePool) -> Vec<Row> {
    sqlx::query_as(
        "SELECT seq, event, before, after, prev_hash, hash, entity_id FROM event_log ORDER BY seq",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

#[tokio::test]
async fn first_event_chains_from_genesis() {
    let t = setup().await;
    t.commands
        .run(&t.admin, "settings.update", input("اول", 0))
        .await
        .unwrap();
    let r = rows(&t.pool).await;
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].0, 1);
    assert_eq!(r[0].1, "settings.updated");
    assert_eq!(r[0].2, None);
    assert_eq!(r[0].4, "0".repeat(64));
    assert_eq!(r[0].5.len(), 64);
    assert_eq!(r[0].6, "site");
    let (command, actor, kind, et): (String, String, String, String) =
        sqlx::query_as("SELECT command, actor, actor_kind, entity_type FROM event_log")
            .fetch_one(&t.pool)
            .await
            .unwrap();
    assert_eq!(command, "settings.update");
    assert_eq!(actor, t.admin.actor.sub);
    assert_eq!(kind, "human");
    assert_eq!(et, "settings");
}

#[tokio::test]
async fn settings_update_appends_before_and_after() {
    let t = setup().await;
    t.commands
        .run(&t.admin, "settings.update", input("اول", 0))
        .await
        .unwrap();
    t.commands
        .run(&t.admin, "settings.update", input("دوم", 1))
        .await
        .unwrap();
    let r = rows(&t.pool).await;
    assert_eq!(r.len(), 2);
    assert_eq!(r[1].2, r[0].3, "row 2 before == row 1 after");
    let after: Value = serde_json::from_str(r[1].3.as_ref().unwrap()).unwrap();
    assert_eq!(after["name"], "دوم");
    assert_eq!(r[1].4, r[0].5, "prev_hash links to previous hash");
}

#[tokio::test]
async fn chain_verifies() {
    let t = setup().await;
    t.commands
        .run(&t.admin, "settings.update", input("اول", 0))
        .await
        .unwrap();
    t.commands
        .run(&t.admin, "settings.update", input("دوم", 1))
        .await
        .unwrap();
    let v = eventlog::verify(&t.pool).await.unwrap();
    assert_eq!(v.rows, 2);
    assert_eq!(v.first_bad_seq, None);
}

#[tokio::test]
async fn update_and_delete_are_rejected() {
    let t = setup().await;
    t.commands
        .run(&t.admin, "settings.update", input("اول", 0))
        .await
        .unwrap();
    for sql in [
        "UPDATE event_log SET event = 'x'",
        "DELETE FROM event_log",
        "DELETE FROM revisions",
        "UPDATE revisions SET value = 'x'",
    ] {
        let err = sqlx::query(sql).execute(&t.pool).await.unwrap_err();
        assert!(err.to_string().contains("append-only"), "{sql}: {err}");
    }
    assert_eq!(rows(&t.pool).await.len(), 1);
}

#[tokio::test]
async fn tampering_is_detected() {
    let t = setup().await;
    for (i, n) in ["a", "b", "c"].iter().enumerate() {
        t.commands
            .run(&t.admin, "settings.update", input(n, i as i64))
            .await
            .unwrap();
    }
    let mut conn = t.pool.acquire().await.unwrap();
    for trig in [
        "event_log_no_update",
        "event_log_no_delete",
        "revisions_no_update",
        "revisions_no_delete",
    ] {
        sqlx::query(sqlx::AssertSqlSafe(format!("DROP TRIGGER {trig}")))
            .execute(&mut *conn)
            .await
            .unwrap();
    }
    sqlx::query(r#"UPDATE event_log SET after = '{"name":"forged"}' WHERE seq = 2"#)
        .execute(&mut *conn)
        .await
        .unwrap();
    drop(conn);
    let v = eventlog::verify(&t.pool).await.unwrap();
    assert_eq!(v.rows, 3);
    assert_eq!(v.first_bad_seq, Some(2));
}

#[tokio::test]
async fn forbidden_writes_no_event() {
    let t = setup().await;
    let viewer = Ctx::system(Actor {
        sub: "v".into(),
        username: "v".into(),
        perms: vec!["settings:read".into()],
        kind: ActorKind::Human,
    });
    let r = t
        .commands
        .run(&viewer, "settings.update", input("x", 0))
        .await;
    assert!(matches!(r, Err(CommandError::Forbidden { .. })));
    assert!(rows(&t.pool).await.is_empty());
}

#[tokio::test]
async fn append_is_usable_directly() {
    let t = setup().await;
    let mut tx = t.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
    let seq = eventlog::append(
        &mut tx,
        &t.admin,
        None,
        NewEvent {
            entity_type: "thing",
            entity_id: "1",
            event: "thing.made",
            before: None,
            after: Some(json!({"a": 1})),
            changed: None,
        },
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(seq, 1);
    assert_eq!(eventlog::verify(&t.pool).await.unwrap().first_bad_seq, None);
}

async fn drop_triggers(pool: &SqlitePool) {
    let mut conn = pool.acquire().await.unwrap();
    for trig in [
        "event_log_no_update",
        "event_log_no_delete",
        "revisions_no_update",
        "revisions_no_delete",
    ] {
        sqlx::query(sqlx::AssertSqlSafe(format!("DROP TRIGGER {trig}")))
            .execute(&mut *conn)
            .await
            .unwrap();
    }
}

#[tokio::test]
async fn rewriting_null_before_is_detected() {
    let t = setup().await;
    t.commands
        .run(&t.admin, "settings.update", input("اول", 0))
        .await
        .unwrap();
    drop_triggers(&t.pool).await;
    sqlx::query("UPDATE event_log SET before = 'x' WHERE seq = 1")
        .execute(&t.pool)
        .await
        .unwrap();
    assert_eq!(
        eventlog::verify(&t.pool).await.unwrap().first_bad_seq,
        Some(1)
    );
}

#[tokio::test]
async fn reformatting_stored_json_is_detected() {
    let t = setup().await;
    t.commands
        .run(&t.admin, "settings.update", input("اول", 0))
        .await
        .unwrap();
    drop_triggers(&t.pool).await;
    let after: String = sqlx::query_scalar("SELECT after FROM event_log WHERE seq = 1")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    let spaced =
        serde_json::to_string_pretty(&serde_json::from_str::<Value>(&after).unwrap()).unwrap();
    assert_ne!(spaced, after);
    sqlx::query("UPDATE event_log SET after = ? WHERE seq = 1")
        .bind(spaced)
        .execute(&t.pool)
        .await
        .unwrap();
    assert_eq!(
        eventlog::verify(&t.pool).await.unwrap().first_bad_seq,
        Some(1)
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_updates_never_error_as_other() {
    let t = setup().await;
    let commands = Arc::new(t.commands);
    let mut handles = Vec::new();
    for i in 0..8 {
        let commands = commands.clone();
        let ctx = t.admin.clone();
        handles.push(tokio::spawn(async move {
            commands
                .run(&ctx, "settings.update", input(&format!("n{i}"), 0))
                .await
        }));
    }
    let mut ok = 0;
    for h in handles {
        match h.await.unwrap() {
            Ok(_) => ok += 1,
            Err(CommandError::Conflict { .. }) => {}
            Err(other) => panic!("unexpected error: {other:?}"),
        }
    }
    assert_eq!(ok, 1);
    let v = eventlog::verify(&t.pool).await.unwrap();
    assert_eq!((v.rows, v.first_bad_seq), (1, None));
}

// --- H0-3 ---

#[tokio::test]
async fn new_columns_are_hashed_and_tamper_is_detected() {
    let t = setup().await;
    t.commands
        .run(&t.admin, "settings.update", input("اول", 0))
        .await
        .unwrap();
    t.commands
        .run(&t.admin, "settings.update", input("دوم", 1))
        .await
        .unwrap();
    let changed: Option<String> = sqlx::query_scalar("SELECT changed FROM event_log WHERE seq = 2")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(changed.as_deref(), Some(r#"["name"]"#));
    assert_eq!(eventlog::verify(&t.pool).await.unwrap().first_bad_seq, None);
    sqlx::query("DROP TRIGGER event_log_no_update")
        .execute(&t.pool)
        .await
        .unwrap();
    sqlx::query(r#"UPDATE event_log SET changed = '["tagline"]' WHERE seq = 2"#)
        .execute(&t.pool)
        .await
        .unwrap();
    assert_eq!(
        eventlog::verify(&t.pool).await.unwrap().first_bad_seq,
        Some(2)
    );
}

#[tokio::test]
async fn cause_is_recorded_and_hashed() {
    let t = setup().await;
    let caused = Ctx {
        cause: Some("changeset:abc".to_owned()),
        ..t.admin.clone()
    };
    t.commands
        .run(&caused, "settings.update", input("اول", 0))
        .await
        .unwrap();
    let cause: Option<String> = sqlx::query_scalar("SELECT cause FROM event_log WHERE seq = 1")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(cause.as_deref(), Some("changeset:abc"));
    assert_eq!(eventlog::verify(&t.pool).await.unwrap().first_bad_seq, None);
    sqlx::query("DROP TRIGGER event_log_no_update")
        .execute(&t.pool)
        .await
        .unwrap();
    sqlx::query("UPDATE event_log SET cause = 'changeset:other' WHERE seq = 1")
        .execute(&t.pool)
        .await
        .unwrap();
    assert_eq!(
        eventlog::verify(&t.pool).await.unwrap().first_bad_seq,
        Some(1)
    );
}

#[tokio::test]
async fn notify_chat_id_never_enters_the_log() {
    let t = setup().await;
    t.commands
        .run(
            &t.admin,
            "settings.update",
            json!({"group": "notify", "version": 0, "value": {"bale_chat_id": "5551234"}}),
        )
        .await
        .unwrap();
    let all: Vec<String> = sqlx::query_scalar(
        "SELECT coalesce(before,'') || coalesce(after,'') || coalesce(changed,'') FROM event_log",
    )
    .fetch_all(&t.pool)
    .await
    .unwrap();
    assert_eq!(all.len(), 1);
    assert!(!all[0].contains("5551234"), "{}", all[0]);
    assert!(
        all[0].contains("bale_chat_id"),
        "the field name is recorded: {}",
        all[0]
    );
}
