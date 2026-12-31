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
