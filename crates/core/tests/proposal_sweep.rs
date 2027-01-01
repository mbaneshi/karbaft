//! `proposal.sweep` and what a proposal may hold (F's law: `timed_jobs.rs`).

use chrono::{Duration, TimeZone, Utc};
use karb_core::auth::Actor;
use karb_core::clock::{FixedClock, to_db};
use karb_core::ctx::Ctx;
use karb_core::ids::UuidV7;
use karb_core::proposal::Proposals;
use std::sync::Arc;

/// Whatever one proposal holds, the others expire and lose their text in
/// the same pass, and so does it. Tried one by one, the odd one first.
#[tokio::test]
async fn an_odd_proposal_keeps_no_other_open() {
    let start = Utc.with_ymd_and_hms(2026, 12, 20, 9, 0, 0).unwrap();
    for odd in [
        "input = 'not json'",
        "input = NULL",
        "input = x'ff00'",
        "summary = x'ff00'",
        "summary = NULL",
        "result = 'not json'",
        "command = 'gone.command'",
        "command = ''",
        "origin = '', key = ''",
        "content_hash = ''",
        "effect_key = ''",
        "effect_key = 'e-sound'",
        "created_at = 'some day'",
        "expires_at = ''",
        "decided_at = 'some day', decided_by = ''",
    ] {
        let dir = tempfile::tempdir().unwrap();
        let pool = karb_core::db::open(dir.path()).await.unwrap();
        for (id, hours) in [("odd", 1), ("sound", 2)] {
            sqlx::query(
                "INSERT INTO proposal (id, origin, key, command, input, content_hash, summary,
                                       provenance, effect_key, proposed_by, created_at, expires_at)
                 VALUES (?1, 'o', ?1, 'c', '{}', 'h', 's', 'trusted', 'e-' || ?1, 'u', ?2, ?3)",
            )
            .bind(id)
            .bind(to_db(start))
            .bind(to_db(start + Duration::hours(hours)))
            .execute(&pool)
            .await
            .unwrap();
        }
        let spoil = format!("UPDATE proposal SET {odd} WHERE id = 'odd'");
        let spoil = sqlx::query(sqlx::AssertSqlSafe(spoil));
        spoil.execute(&pool).await.unwrap();
        for (days, status, with_text) in [(1, "expired", 1), (40, "expired", 0)] {
            let at = Arc::new(FixedClock(start + Duration::days(days)));
            let ctx = Ctx {
                actor: Actor::system(),
                clock: at.clone(),
                ids: Arc::new(UuidV7),
                cause: None,
                lang: None,
            };
            let props = Proposals::new(pool.clone(), at);
            props
                .sweep(&ctx)
                .await
                .unwrap_or_else(|e| panic!("{odd}: {e:?}"));
            for id in ["odd", "sound"] {
                let row: (String, i64) = sqlx::query_as(
                    "SELECT status, input IS NOT NULL OR summary IS NOT NULL
                     FROM proposal WHERE id = ?",
                )
                .bind(id)
                .fetch_one(&pool)
                .await
                .unwrap();
                assert_eq!(row.0, status, "{odd}: {id} after {days} days");
                if id == "sound" || with_text == 0 {
                    assert_eq!(row.1, with_text, "{odd}: {id} after {days} days");
                }
            }
        }
    }
}
