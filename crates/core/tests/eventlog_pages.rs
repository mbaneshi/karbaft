//! `verify` reads the event log a page at a time (#740). Its verdict must be
//! the same as one read of the whole log (a page longer than the log is
//! exactly that read): on a good chain, an empty one, and a chain broken at
//! every place, including the first and last row of a page.

use karb_core::auth::{Actor, ActorKind};
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::eventlog::{self, NewEvent, Verify};
use serde_json::json;
use sqlx::SqlitePool;

async fn log_of(n: usize, body: usize) -> (tempfile::TempDir, SqlitePool) {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let ctx = Ctx::system(Actor {
        sub: "k740".into(),
        username: "k740".into(),
        perms: vec![],
        kind: ActorKind::Human,
    });
    let text = "ا".repeat(body);
    let mut tx = pool.begin().await.unwrap();
    for i in 0..n {
        let id = format!("row-{i}");
        eventlog::append(
            &mut tx,
            &ctx,
            Some("test.append"),
            NewEvent {
                entity_type: "test",
                entity_id: &id,
                event: "test.appended",
                before: Some(json!({ "n": i, "text": text })),
                after: Some(json!({ "n": i + 1, "text": text })),
                changed: None,
            },
        )
        .await
        .unwrap();
    }
    tx.commit().await.unwrap();
    // The log refuses changes; the tests break it on purpose.
    for trig in ["event_log_no_update", "event_log_no_delete"] {
        sqlx::query(sqlx::AssertSqlSafe(format!("DROP TRIGGER {trig}")))
            .execute(&pool)
            .await
            .unwrap();
    }
    (dir, pool)
}

/// The verdict of one read of the whole log.
async fn whole(pool: &SqlitePool) -> Verify {
    eventlog::verify_in_pages(pool, i64::MAX).await.unwrap()
}

const PAGES: [i64; 6] = [1, 2, 3, 4, 7, 500];

async fn same_for_every_page(pool: &SqlitePool, why: &str) -> Verify {
    let one = whole(pool).await;
    for page in PAGES {
        let paged = eventlog::verify_in_pages(pool, page).await.unwrap();
        assert_eq!(paged, one, "{why}, page of {page}");
    }
    assert_eq!(eventlog::verify(pool).await.unwrap(), one, "{why}, default");
    one
}

async fn head_of(pool: &SqlitePool) -> Option<(i64, String)> {
    sqlx::query_as("SELECT seq, hash FROM event_log ORDER BY seq DESC LIMIT 1")
        .fetch_optional(pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn an_empty_log_is_good_and_has_no_head() {
    let (_d, pool) = log_of(0, 1).await;
    let v = same_for_every_page(&pool, "empty").await;
    assert_eq!(
        v,
        Verify {
            rows: 0,
            first_bad_seq: None,
            head: None
        }
    );
}

#[tokio::test]
async fn a_good_chain_is_good_whatever_the_page() {
    for n in [1, 2, 3, 4, 8, 12] {
        let (_d, pool) = log_of(n, 3).await;
        let v = same_for_every_page(&pool, &format!("good chain of {n}")).await;
        assert_eq!(v.rows, n as i64);
        assert_eq!(v.first_bad_seq, None);
        assert_eq!(v.head, head_of(&pool).await);
    }
}

#[tokio::test]
async fn a_forged_row_is_found_at_every_place() {
    const N: i64 = 12;
    for bad in 1..=N {
        let (_d, pool) = log_of(N as usize, 3).await;
        sqlx::query(r#"UPDATE event_log SET after = '{"n":0,"text":"forged"}' WHERE seq = ?"#)
            .bind(bad)
            .execute(&pool)
            .await
            .unwrap();
        let v = same_for_every_page(&pool, &format!("forged row {bad}")).await;
        assert_eq!(v.first_bad_seq, Some(bad));
        // Every row is still counted, and the head is the last row stored.
        assert_eq!(v.rows, N);
        assert_eq!(v.head, head_of(&pool).await);
    }
}

#[tokio::test]
async fn a_missing_row_and_a_wrong_link_are_found_at_every_place() {
    const N: i64 = 12;
    for bad in 1..=N {
        // A row taken out: the next one is the first that does not fit.
        let (_d, pool) = log_of(N as usize, 3).await;
        sqlx::query("DELETE FROM event_log WHERE seq = ?")
            .bind(bad)
            .execute(&pool)
            .await
            .unwrap();
        let v = same_for_every_page(&pool, &format!("row {bad} missing")).await;
        let expected = if bad == N { None } else { Some(bad + 1) };
        assert_eq!(v.first_bad_seq, expected, "row {bad} missing");
        assert_eq!(v.rows, N - 1);

        // A row whose link to the one before is wrong.
        let (_d, pool) = log_of(N as usize, 3).await;
        sqlx::query("UPDATE event_log SET prev_hash = ? WHERE seq = ?")
            .bind("f".repeat(64))
            .bind(bad)
            .execute(&pool)
            .await
            .unwrap();
        let v = same_for_every_page(&pool, &format!("row {bad} linked wrong")).await;
        assert_eq!(v.first_bad_seq, Some(bad));
    }
}

/// Memory, measured by hand (not in CI): build a long log once, then run
/// this test binary twice, with `K740_PAGE=500` and `K740_PAGE=0` (one read
/// of the whole log), under `/usr/bin/time -l`:
///
/// `K740_ROWS=100000 K740_PAGE=500 /usr/bin/time -l <test binary> --ignored --exact memory_of_a_long_log`
#[tokio::test]
#[ignore = "measured by hand; builds a long log"]
async fn memory_of_a_long_log() {
    let rows: usize = std::env::var("K740_ROWS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(100_000);
    let page: i64 = std::env::var("K740_PAGE")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(eventlog::VERIFY_PAGE);
    let (_d, pool) = log_of(rows, 400).await;
    let size: i64 =
        sqlx::query_scalar("SELECT SUM(length(before) + length(after) + 300) FROM event_log")
            .fetch_one(&pool)
            .await
            .unwrap();
    let started = std::time::Instant::now();
    let v = if page <= 0 {
        eventlog::verify_in_pages(&pool, i64::MAX).await.unwrap()
    } else {
        eventlog::verify_in_pages(&pool, page).await.unwrap()
    };
    println!(
        "rows {} first_bad {:?} page {} log about {} MB verify {:?}",
        v.rows,
        v.first_bad_seq,
        if page <= 0 {
            "whole".to_owned()
        } else {
            page.to_string()
        },
        size / 1_000_000,
        started.elapsed()
    );
    assert_eq!(v.rows, rows as i64);
    assert_eq!(v.first_bad_seq, None);
}

/// A row copied from row 1 with another row number and its own id and hash
/// (both are unique; the log's guards are dropped in `log_of`).
async fn copy_row_as(pool: &SqlitePool, seq: i64) {
    sqlx::query(
        "INSERT INTO event_log (seq, id, at, actor, actor_kind, command, entity_type, entity_id,
                                event, before, after, prev_hash, hash, cause, changed)
         SELECT ?, id || '-copy', at, actor, actor_kind, command, entity_type, entity_id,
                event, before, after, prev_hash, hash || '-copy', cause, changed
         FROM event_log WHERE seq = 1",
    )
    .bind(seq)
    .execute(pool)
    .await
    .unwrap();
}

/// The smallest row number is read too: such a row comes first and does
/// not fit, whatever the page.
#[tokio::test]
async fn a_row_with_the_smallest_number_is_found() {
    let (_d, pool) = log_of(3, 3).await;
    let last = head_of(&pool).await;
    copy_row_as(&pool, i64::MIN).await;
    for page in PAGES {
        let v = eventlog::verify_in_pages(&pool, page).await.unwrap();
        assert_eq!(
            v,
            Verify {
                rows: 4,
                first_bad_seq: Some(i64::MIN),
                head: last.clone()
            },
            "page of {page}"
        );
    }
}

/// The largest row number ends the reading without overflowing.
#[tokio::test]
async fn a_row_with_the_largest_number_is_found_and_ends_the_read() {
    let (_d, pool) = log_of(3, 3).await;
    copy_row_as(&pool, i64::MAX).await;
    let hash: String = sqlx::query_scalar("SELECT hash FROM event_log WHERE seq = ?")
        .bind(i64::MAX)
        .fetch_one(&pool)
        .await
        .unwrap();
    for page in PAGES {
        let v = eventlog::verify_in_pages(&pool, page).await.unwrap();
        assert_eq!(
            v,
            Verify {
                rows: 4,
                first_bad_seq: Some(i64::MAX),
                head: Some((i64::MAX, hash.clone()))
            },
            "page of {page}"
        );
    }
}
