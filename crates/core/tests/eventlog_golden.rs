//! The event log's hash recipe, pinned on rows written out by hand.
//!
//! Three invented rows (nothing from a real site) go into an empty log with
//! the hashes the recipe gave when this file was written: one with every
//! optional field set (`cause`, `changed`, a person's name in Persian, quotes
//! and an escaped newline inside `after`), one with some left empty, one with
//! everything optional empty. `eventlog::verify` must still accept them and
//! name the same head. A change of field order, of encoding, or of which
//! fields are hashed turns this red, and so would break every stored chain:
//! the values here must never be edited to make the test pass.
//!
//! The old program (v0.18.35, `scripts/old-rows` on branch
//! `claude/lane-f-old-rows`) accepted an earlier version of these three rows
//! with its own `audit verify` and the same head recipe, and its own rows
//! agree with these in form: the actor is a user id or `agent:<id>` and is
//! never empty (so is `actor_kind`), `cause` is empty, `proposal:<id>` or
//! `api:<key id>`, times end `.mmmZ`. The values now here were made with the
//! same recipe after the actor and cause forms changed; they were not run
//! through the old program again.
//!
//! `crates/core/src/eventlog.rs` pins one more row, with `cause` and `changed`
//! left out (`golden_hash_is_stable`).

use karb_core::{db, eventlog};

const GENESIS: &str = "0000000000000000000000000000000000000000000000000000000000000000";

/// seq, id, at, actor, actor_kind, command, entity_type, entity_id, event,
/// before, after, cause, changed, hash.
type Golden = (
    i64,
    &'static str,
    &'static str,
    Option<&'static str>,
    Option<&'static str>,
    Option<&'static str>,
    &'static str,
    &'static str,
    &'static str,
    Option<&'static str>,
    Option<&'static str>,
    Option<&'static str>,
    Option<&'static str>,
    &'static str,
);

const ROWS: [Golden; 3] = [
    (
        1,
        "01900000-0000-7000-8000-0000000000a1",
        "2026-02-03T04:05:06.007Z",
        Some("01900000-0000-7000-8000-0000000000e1"),
        Some("human"),
        Some("shop.product.update"),
        "shop_product",
        "p-1",
        "shop_product.updated",
        Some(r#"{"price":100,"title":"چای"}"#),
        Some(r#"{"price":120,"title":"چای سبز"}"#),
        Some("proposal:01900000-0000-7000-8000-0000000000d1"),
        Some(r#"["price","title"]"#),
        "14945257307a4f4f486d46e3a6325fc93238240aa4542ed26dd57c6d87f2f0c8",
    ),
    (
        2,
        "01900000-0000-7000-8000-0000000000a2",
        "2026-02-03T04:05:07.000Z",
        Some("agent:01900000-0000-7000-8000-0000000000e1"),
        Some("agent"),
        Some("crm.deal.create"),
        "crm_deal",
        "d-9",
        "crm_deal.created",
        None,
        Some(r#"{"note":"say \"hi\"\n"}"#),
        Some("api:01900000-0000-7000-8000-0000000000f1"),
        Some(r#"["note"]"#),
        "ebc7b9515ca1696513e158b6c3c0aaad052f982bfda5deded40cc7f18c16a393",
    ),
    (
        3,
        "01900000-0000-7000-8000-0000000000a3",
        "2026-02-03T04:05:08.123Z",
        Some("01900000-0000-7000-8000-0000000000e2"),
        Some("human"),
        None,
        "settings",
        "site",
        "settings.read",
        None,
        None,
        None,
        None,
        "3496f7facead18941b34359003e3227c0526433955074022f0ef45fae047813e",
    ),
];

#[tokio::test]
async fn hand_written_rows_still_verify_with_the_same_head() {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    assert_eq!(
        eventlog::verify(&pool).await.unwrap().rows,
        0,
        "an empty log"
    );

    let mut prev = GENESIS;
    for r in ROWS {
        sqlx::query(
            "INSERT INTO event_log (seq, id, at, actor, actor_kind, command, entity_type,
                                    entity_id, event, before, after, prev_hash, hash, cause, changed)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(r.0)
        .bind(r.1)
        .bind(r.2)
        .bind(r.3)
        .bind(r.4)
        .bind(r.5)
        .bind(r.6)
        .bind(r.7)
        .bind(r.8)
        .bind(r.9)
        .bind(r.10)
        .bind(prev)
        .bind(r.13)
        .bind(r.11)
        .bind(r.12)
        .execute(&pool)
        .await
        .unwrap();
        prev = r.13;
    }

    let v = eventlog::verify(&pool).await.unwrap();
    assert_eq!(v.rows, 3);
    assert_eq!(
        v.first_bad_seq, None,
        "the hash recipe changed: stored chains would no longer verify"
    );
    assert_eq!(v.head, Some((3, ROWS[2].13.to_owned())));
}
