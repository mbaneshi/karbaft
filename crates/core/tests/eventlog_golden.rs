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
        Some("user-golden"),
        Some("human"),
        Some("shop.product.update"),
        "shop_product",
        "p-1",
        "shop_product.updated",
        Some(r#"{"price":100,"title":"چای"}"#),
        Some(r#"{"price":120,"title":"چای سبز"}"#),
        Some("run-golden-1"),
        Some(r#"["price","title"]"#),
        "5f84aa54c3676e7ac17394a1ad2bb87657d1e57bc37c2eeec430f0cd199ea41f",
    ),
    (
        2,
        "01900000-0000-7000-8000-0000000000a2",
        "2026-02-03T04:05:07.000Z",
        Some("agent-golden"),
        Some("agent"),
        Some("crm.deal.create"),
        "crm_deal",
        "d-9",
        "crm_deal.created",
        None,
        Some(r#"{"note":"say \"hi\"\n"}"#),
        Some("run-golden-1"),
        Some(r#"["note"]"#),
        "e12d7eabb2bf75eac2bc011342828b3cd38b2fef21faf7e086ea3c1fdfd44b49",
    ),
    (
        3,
        "01900000-0000-7000-8000-0000000000a3",
        "2026-02-03T04:05:08.123Z",
        None,
        None,
        None,
        "settings",
        "site",
        "settings.read",
        None,
        None,
        None,
        None,
        "319e3a8f4ab9cf7ca59045a8750e689fe654eb6c9f7b56b4f505aa1ef084b235",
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
