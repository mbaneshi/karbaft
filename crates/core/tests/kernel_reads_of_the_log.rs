//! What a consumer of the kernel asks of the event log and the proposals
//! instead of reading their tables.

use karb_core::ctx::Ctx;
use karb_core::eventlog::{self, NewEvent};
use karb_core::{auth::Actor, db};
use sqlx::SqlitePool;

async fn log(pool: &SqlitePool, cause: Option<&str>, entity: &str, event: &str) {
    let mut ctx = Ctx::system(Actor::system());
    ctx.cause = cause.map(str::to_owned);
    let mut tx = db::begin_write_in(pool).await.unwrap();
    let new = NewEvent {
        entity_type: "thing",
        entity_id: entity,
        event,
        before: None,
        after: None,
        changed: None,
    };
    eventlog::append(&mut tx, &ctx, None, new).await.unwrap();
    tx.commit().await.unwrap();
}

#[tokio::test]
async fn what_a_cause_committed() {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    log(&pool, Some("engine:r1:1"), "a", "made").await;
    log(&pool, None, "b", "made").await;
    let of = |cause, event| eventlog::caused(&pool, cause, event);
    assert_eq!(of("engine:r1:1", None).await.unwrap().as_deref(), Some("a"));
    assert_eq!(
        of("engine:r1:1", Some("made")).await.unwrap().as_deref(),
        Some("a")
    );
    assert_eq!(of("engine:r1:1", Some("gone")).await.unwrap(), None);
    assert_eq!(of("engine:r1:2", None).await.unwrap(), None);
    let under = |prefix, event| eventlog::caused_under(&pool, prefix, event);
    assert!(under("engine:r1:", "made").await.unwrap());
    assert!(!under("engine:r1:", "gone").await.unwrap());
    // `r1` is not the start of `r10`'s causes, nor the other way round.
    assert!(!under("engine:r10:", "made").await.unwrap());
    assert!(!under("engine:r:", "made").await.unwrap());
}

#[tokio::test]
async fn what_was_logged_since() {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    log(&pool, None, "a", "made").await;
    let mut conn = pool.acquire().await.unwrap();
    for (id, since, want) in [
        ("a", "2000-01-01T00:00:00+00:00", true),
        ("a", "9000-01-01T00:00:00+00:00", false),
        ("b", "2000-01-01T00:00:00+00:00", false),
    ] {
        let found = eventlog::logged_since(&mut conn, "thing", id, since).await;
        assert_eq!(found.unwrap(), want, "{id} {since}");
    }
}

/// The sweep's one write to the proposals: decided ones of the named records
/// go, a pending one and another origin's stay.
#[tokio::test]
async fn forget_decided_never_takes_a_pending_one() {
    let dir = tempfile::tempdir().unwrap();
    let pool = karb_core::db::open(dir.path()).await.unwrap();
    for (id, origin, key, status) in [
        ("a", "engine", "r1:1", "approved"),
        ("b", "engine", "r1:2", "pending"),
        ("c", "engine", "r2:1", "rejected"),
        ("d", "other", "r1:3", "approved"),
    ] {
        sqlx::query(
            "INSERT INTO proposal (id, origin, key, command, content_hash, provenance,
                                   effect_key, proposed_by, status, created_at, expires_at)
             VALUES (?, ?, ?, 'c', 'h', 'internal', 'e', 'p', ?,
                     '2026-01-01T00:00:00.000Z', '2026-01-02T00:00:00.000Z')",
        )
        .bind(id)
        .bind(origin)
        .bind(key)
        .bind(status)
        .execute(&pool)
        .await
        .unwrap();
    }
    let mut conn = pool.acquire().await.unwrap();
    let gone = karb_core::proposal::Proposals::forget_decided(&mut conn, "engine", &["r1:".into()])
        .await
        .unwrap();
    assert_eq!(gone, 1);
    let left: Vec<String> = sqlx::query_scalar("SELECT id FROM proposal ORDER BY id")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(left, ["b", "c", "d"]);
}
