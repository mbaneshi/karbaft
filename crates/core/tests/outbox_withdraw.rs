//! `outbox::withdraw`: what has not left never does, and what may be leaving
//! right now keeps its trace.

use karb_core::auth::Actor;
use karb_core::ctx::Ctx;
use karb_core::{db, outbox};
use sqlx::SqlitePool;

async fn queue(pool: &SqlitePool, ctx: &Ctx, status: &str, next_in: i64) -> String {
    let mut tx = db::begin_write_in(pool).await.unwrap();
    let id = outbox::enqueue(&mut tx, ctx, "bale", "1", "text")
        .await
        .unwrap();
    let next = karb_core::clock::to_db(ctx.clock.now() + chrono::Duration::seconds(next_in));
    sqlx::query("UPDATE outbox SET status = ?, next_at = ? WHERE id = ?")
        .bind(status)
        .bind(next)
        .bind(&id)
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    id
}

async fn body(pool: &SqlitePool, id: &str) -> Option<String> {
    sqlx::query_scalar("SELECT body FROM outbox WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn what_goes_and_what_stays() {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let ctx = Ctx::system(Actor::system());
    let due = queue(&pool, &ctx, "pending", -5).await;
    let waiting_long = queue(&pool, &ctx, "pending", 3600).await;
    // As a row is while it is being sent: its next turn is the lease's end.
    let in_hand = queue(&pool, &ctx, "pending", 100).await;
    let failed = queue(&pool, &ctx, "failed", -5).await;
    let sent = queue(&pool, &ctx, "sent", -5).await;
    let not_named = queue(&pool, &ctx, "pending", -5).await;

    let ids = [&due, &waiting_long, &in_hand, &failed, &sent].map(String::clone);
    let mut tx = db::begin_write_in(&pool).await.unwrap();
    assert_eq!(outbox::withdraw(&mut tx, &ctx, &ids).await.unwrap(), 3);
    assert_eq!(outbox::withdraw(&mut tx, &ctx, &ids).await.unwrap(), 0);
    tx.commit().await.unwrap();

    assert_eq!(body(&pool, &due).await, None);
    assert_eq!(body(&pool, &waiting_long).await, None);
    assert_eq!(body(&pool, &in_hand).await.as_deref(), Some("text"));
    assert_eq!(body(&pool, &failed).await.as_deref(), Some(""));
    assert_eq!(body(&pool, &sent).await.as_deref(), Some("text"));
    assert_eq!(body(&pool, &not_named).await.as_deref(), Some("text"));
}

/// A send that was killed half way leaves its row claimed. It is kept while the
/// lease runs and withdrawn by a call made after it.
#[tokio::test]
async fn a_row_left_claimed_goes_once_its_lease_is_over() {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let ctx = Ctx::system(Actor::system());
    let id = queue(&pool, &ctx, "pending", 100).await;
    let ids = [id.clone()];
    let mut tx = db::begin_write_in(&pool).await.unwrap();
    assert_eq!(outbox::withdraw(&mut tx, &ctx, &ids).await.unwrap(), 0);
    sqlx::query("UPDATE outbox SET next_at = ? WHERE id = ?")
        .bind(karb_core::clock::to_db(
            ctx.clock.now() - chrono::Duration::seconds(1),
        ))
        .bind(&id)
        .execute(&mut *tx)
        .await
        .unwrap();
    assert_eq!(outbox::withdraw(&mut tx, &ctx, &ids).await.unwrap(), 1);
    tx.commit().await.unwrap();
    assert_eq!(body(&pool, &id).await, None);
}

/// Who takes a message back, each only its own. A page says "left out" of a
/// message that is gone from the outbox, which is true only while nobody else
/// removes one: so a new caller is asked for here first.
///
/// `withdraw` doesn't ask whose an id is, so this list is its only guard. A
/// second module is not added by itself: its reason is read first, and that it
/// names only messages that passed that module's own "no" (F, 1 January 2027). That the CRM leaves a
/// booking's reminder in the queue, to a number that said no, is held by
/// `what_is_not_ours_stays` in `modules/crm/tests/take_back.rs`.
const CALLERS: [&str; 2] = [
    // The morning brief: one that is out of date.
    "engine/src/store/brief.rs",
    // The CRM: what asked about the "no" when it was queued, and waits for
    // somebody who has said it since.
    "modules/crm/src/take_back.rs",
];

fn rust_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.is_dir() {
            if !matches!(name.as_str(), "tests" | "target") {
                rust_files(&path, out);
            }
        } else if name.ends_with(".rs") {
            out.push(path);
        }
    }
}

#[test]
fn who_takes_a_message_back_is_listed() {
    let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    rust_files(&crates, &mut files);
    assert!(files.len() > 100, "the scan is broken");
    let has = |f: &std::path::Path, what: &str| {
        let text = std::fs::read_to_string(f).unwrap();
        text.lines()
            .any(|l| !l.trim_start().starts_with("//") && l.contains(what))
    };
    let name = |f: &std::path::Path| f.strip_prefix(&crates).unwrap().display().to_string();
    let calls = |f: &&std::path::PathBuf| has(f, "outbox::withdraw(");
    let mut found: Vec<String> = files.iter().filter(calls).map(|f| name(f)).collect();
    found.sort();
    assert_eq!(
        found, CALLERS,
        "a new caller of outbox::withdraw: ask first"
    );
    // And nobody deletes one beside it.
    let deletes = |f: &&std::path::PathBuf| has(f, "DELETE FROM outbox");
    let by_hand: Vec<String> = files.iter().filter(deletes).map(|f| name(f)).collect();
    assert_eq!(by_hand, ["core/src/outbox.rs"]);
}
