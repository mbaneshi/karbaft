use chrono::{DateTime, Duration, TimeZone, Utc};
use karb_core::auth::Actor;
use karb_core::clock::Clock;
use karb_core::ctx::Ctx;
use karb_core::document::{self, DocError, DocWrite, Documents};
use karb_core::ids::UuidV7;
use karb_core::proposal::canonical_hash;
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::{Arc, Mutex};

struct MoveClock(Mutex<DateTime<Utc>>);
impl Clock for MoveClock {
    fn now(&self) -> DateTime<Utc> {
        *self.0.lock().unwrap()
    }
}

struct T {
    _dir: tempfile::TempDir,
    pool: SqlitePool,
    clock: Arc<MoveClock>,
    ctx: Ctx,
    docs: Documents,
}

fn start() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 21, 9, 0, 0).unwrap()
}

async fn setup() -> T {
    let dir = tempfile::tempdir().unwrap();
    let pool = karb_core::db::open(dir.path()).await.unwrap();
    let clock = Arc::new(MoveClock(Mutex::new(start())));
    let ctx = Ctx {
        actor: Actor::system(),
        clock: clock.clone(),
        ids: Arc::new(UuidV7),
        cause: Some("test:1".to_owned()),
        lang: None,
    };
    T {
        _dir: dir,
        docs: Documents::new(pool.clone()),
        pool,
        clock,
        ctx,
    }
}

fn body(n: i64) -> Value {
    json!({"title": format!("page {n}"), "blocks": [{"kind": "text", "text": n}]})
}

async fn record(t: &T, id: &str, version: i64) -> anyhow::Result<()> {
    let b = body(version);
    let mut tx = t.pool.begin_with("BEGIN IMMEDIATE").await?;
    document::record_in(
        &mut tx,
        &t.ctx,
        DocWrite {
            kind: "page",
            id,
            version,
            body: &b,
            ops: None,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

async fn versions(t: &T, id: &str) -> Vec<i64> {
    t.docs
        .history("page", id, None, 100)
        .await
        .unwrap()
        .into_iter()
        .map(|m| m.version)
        .collect()
}

#[tokio::test]
async fn a_version_is_stored_with_its_hash() {
    let t = setup().await;
    record(&t, "p1", 1).await.unwrap();
    record(&t, "p1", 2).await.unwrap();

    let hist = t.docs.history("page", "p1", None, 100).await.unwrap();
    assert_eq!(hist.iter().map(|m| m.version).collect::<Vec<_>>(), [2, 1]);
    assert_eq!(hist[1].hash, canonical_hash(&body(1)));
    assert_eq!(hist[1].author, Actor::system().sub);
    assert!(!hist[1].has_ops);
    assert!(hist[1].pinned.is_none());

    let v1 = t.docs.version("page", "p1", 1).await.unwrap().unwrap();
    assert_eq!(v1.body, body(1));
    assert_eq!(v1.meta.hash, canonical_hash(&body(1)));
    assert_eq!(t.docs.head("page", "p1").await.unwrap(), Some(2));
    assert!(t.docs.version("page", "p1", 9).await.unwrap().is_none());

    let cause: Option<String> =
        sqlx::query_scalar("SELECT cause FROM document_version WHERE id = 'p1' AND version = 1")
            .fetch_one(&t.pool)
            .await
            .unwrap();
    assert_eq!(cause.as_deref(), Some("test:1"));
}

#[tokio::test]
async fn ops_are_kept_when_given() {
    let t = setup().await;
    let b = body(1);
    let ops = json!([{"op": "set", "path": "/title"}]);
    let mut tx = t.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
    document::record_in(
        &mut tx,
        &t.ctx,
        DocWrite {
            kind: "page",
            id: "p1",
            version: 4,
            body: &b,
            ops: Some(&ops),
        },
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    // A new document may start at any version (the boot backfill starts at
    // the row's own version).
    assert_eq!(t.docs.head("page", "p1").await.unwrap(), Some(4));
    let hist = t.docs.history("page", "p1", None, 100).await.unwrap();
    assert!(hist[0].has_ops);
}

#[tokio::test]
async fn a_gap_is_accepted_and_a_repeat_or_lower_is_refused() {
    let t = setup().await;
    record(&t, "p1", 1).await.unwrap();
    // A gap (the owner's row moved past the head, e.g. an operator's edit):
    // accepted, and the head follows it.
    record(&t, "p1", 3).await.unwrap();
    assert_eq!(t.docs.head("page", "p1").await.unwrap(), Some(3));
    for (id, v, head) in [
        ("p1", 3, Some(3)),
        ("p1", 2, Some(3)),
        ("p1", 1, Some(3)),
        ("p2", 0, None),
    ] {
        let err = record(&t, id, v).await.unwrap_err();
        match err.downcast_ref::<DocError>() {
            Some(DocError::OutOfOrder {
                head: h, version, ..
            }) => {
                assert_eq!((*h, *version), (head, v));
            }
            other => panic!("{id} v{v}: expected OutOfOrder, got {other:?} ({err})"),
        }
    }
    assert_eq!(versions(&t, "p1").await, [3, 1]);
    assert_eq!(t.docs.head("page", "p1").await.unwrap(), Some(3));
}

#[tokio::test]
async fn a_rolled_back_write_leaves_nothing() {
    let t = setup().await;
    {
        let b = body(1);
        let mut tx = t.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
        document::record_in(
            &mut tx,
            &t.ctx,
            DocWrite {
                kind: "page",
                id: "p1",
                version: 1,
                body: &b,
                ops: None,
            },
        )
        .await
        .unwrap();
        // dropped without commit
    }
    assert_eq!(t.docs.head("page", "p1").await.unwrap(), None);
    assert!(versions(&t, "p1").await.is_empty());
}

#[tokio::test]
async fn history_pages_newest_first() {
    let t = setup().await;
    for v in 1..=130 {
        record(&t, "p1", v).await.unwrap();
    }
    let first = t.docs.history("page", "p1", None, 100).await.unwrap();
    assert_eq!(first.len(), 100);
    assert_eq!(first[0].version, 130);
    assert_eq!(first[99].version, 31);
    let rest = t.docs.history("page", "p1", Some(31), 100).await.unwrap();
    assert_eq!(
        rest.iter().map(|m| m.version).collect::<Vec<_>>(),
        (1..=30).rev().collect::<Vec<_>>()
    );
    // At most 100, whatever is asked.
    let capped = t.docs.history("page", "p1", None, 500).await.unwrap();
    assert_eq!(capped.len(), 100);
    // Another document's history is its own.
    assert!(versions(&t, "p2").await.is_empty());
}

#[tokio::test]
async fn pins_are_shown_and_labels_are_short() {
    let t = setup().await;
    record(&t, "p1", 1).await.unwrap();
    let mut tx = t.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
    document::pin_in(&mut tx, &t.ctx, "page", "p1", 1, Some("launch"))
        .await
        .unwrap();
    let long = "x".repeat(61);
    assert!(
        document::pin_in(&mut tx, &t.ctx, "page", "p1", 1, Some(&long))
            .await
            .is_err()
    );
    // Only a stored version can be pinned.
    assert!(
        document::pin_in(&mut tx, &t.ctx, "page", "p1", 7, None)
            .await
            .is_err()
    );
    tx.commit().await.unwrap();

    let hist = t.docs.history("page", "p1", None, 100).await.unwrap();
    let pin = hist[0].pinned.as_ref().unwrap();
    assert_eq!(pin.label.as_deref(), Some("launch"));
    assert_eq!(pin.pinned_by, Actor::system().sub);

    let mut tx = t.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
    document::unpin_in(&mut tx, "page", "p1", 1).await.unwrap();
    tx.commit().await.unwrap();
    let hist = t.docs.history("page", "p1", None, 100).await.unwrap();
    assert!(hist[0].pinned.is_none());
}

#[tokio::test]
async fn prune_keeps_pinned_newest_and_recent() {
    let t = setup().await;
    *t.clock.0.lock().unwrap() = start() - Duration::days(200);
    for v in 1..=30 {
        record(&t, "p1", v).await.unwrap();
    }
    *t.clock.0.lock().unwrap() = start();
    for v in 31..=40 {
        record(&t, "p1", v).await.unwrap();
    }
    // Another document with few old versions keeps them all (newest 20).
    *t.clock.0.lock().unwrap() = start() - Duration::days(200);
    for v in 1..=5 {
        record(&t, "p2", v).await.unwrap();
    }
    // Thirty versions, all younger than 90 days: none goes, though only 20
    // are the newest.
    *t.clock.0.lock().unwrap() = start() - Duration::days(89);
    for v in 1..=30 {
        record(&t, "p3", v).await.unwrap();
    }
    // The boundary: version 1 just past 90 days goes, version 2 exactly at
    // 90 days stays; 3 to 22 are the newest 20.
    let cutoff = start() - Duration::days(90);
    *t.clock.0.lock().unwrap() = cutoff - Duration::milliseconds(1);
    record(&t, "p4", 1).await.unwrap();
    *t.clock.0.lock().unwrap() = cutoff;
    record(&t, "p4", 2).await.unwrap();
    *t.clock.0.lock().unwrap() = start();
    for v in 3..=22 {
        record(&t, "p4", v).await.unwrap();
    }

    let mut tx = t.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
    document::pin_in(&mut tx, &t.ctx, "page", "p1", 3, None)
        .await
        .unwrap();
    let gone = document::prune(&mut tx, start()).await.unwrap();
    tx.commit().await.unwrap();

    // Kept: pinned (3), the newest 20 (21 to 40), younger than 90 days
    // (31 to 40). Gone: 1, 2 and 4 to 20 of p1, and 1 of p4.
    assert_eq!(gone, 20);
    let mut kept = versions(&t, "p1").await;
    kept.reverse();
    let mut want = vec![3];
    want.extend(21..=40);
    assert_eq!(kept, want);
    assert_eq!(versions(&t, "p2").await, [5, 4, 3, 2, 1]);
    assert_eq!(t.docs.head("page", "p1").await.unwrap(), Some(40));
    assert_eq!(versions(&t, "p3").await.len(), 30);
    let p4 = versions(&t, "p4").await;
    assert_eq!(p4.len(), 21);
    assert_eq!(p4.last(), Some(&2));
}

#[tokio::test]
async fn erase_removes_versions_and_pins() {
    let t = setup().await;
    record(&t, "p1", 1).await.unwrap();
    record(&t, "p1", 2).await.unwrap();
    record(&t, "p2", 1).await.unwrap();
    let mut tx = t.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
    document::pin_in(&mut tx, &t.ctx, "page", "p1", 1, Some("keep"))
        .await
        .unwrap();
    let n = document::erase_in(&mut tx, "page", "p1").await.unwrap();
    tx.commit().await.unwrap();
    assert_eq!(n, 2);

    assert_eq!(t.docs.head("page", "p1").await.unwrap(), None);
    assert!(versions(&t, "p1").await.is_empty());
    let pins: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM document_pin")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(pins, 0);
    // The other document is untouched, and a new one under the same id
    // starts a fresh history.
    assert_eq!(versions(&t, "p2").await, [1]);
    record(&t, "p1", 1).await.unwrap();
    assert_eq!(versions(&t, "p1").await, [1]);
}

#[tokio::test]
async fn prune_keeps_the_newest_20_rows_across_a_gap() {
    let t = setup().await;
    // Twenty-five old versions, then the owner's row jumps to 1,000 (an
    // operator edit): the newest 20 rows are 7 to 25 and 1,000.
    *t.clock.0.lock().unwrap() = start() - Duration::days(200);
    for v in 1..=25 {
        record(&t, "g", v).await.unwrap();
    }
    record(&t, "g", 1_000).await.unwrap();

    let mut tx = t.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
    let gone = document::prune(&mut tx, start()).await.unwrap();
    tx.commit().await.unwrap();

    assert_eq!(gone, 6);
    let mut kept = versions(&t, "g").await;
    kept.sort_unstable();
    let mut want: Vec<i64> = (7..=25).collect();
    want.push(1_000);
    assert_eq!(kept, want);
}
