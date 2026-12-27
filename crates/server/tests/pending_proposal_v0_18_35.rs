//! A proposal that was waiting when a site ran v0.18.35 is still read and
//! decided by the code that runs after an upgrade.
//!
//! The row is the kind the old program's key door files: `origin` `api`,
//! `provenance` `untrusted`, `faq_item.create` with `{"data": {...}}`, the
//! proposer `agent:<a user id>`. It was compared with a row the old program
//! wrote (`scripts/old-rows`, branch `claude/lane-f-old-rows`): same columns,
//! same forms for NULL and text, same time format and status words, same
//! `content_hash` recipe. The text and the ids here are invented.
//!
//! Beside it: `crates/core/tests/pending_from_v0_18_35.rs` (a changeset, and
//! the hash recipe). Other modules' proposals are not covered here.

use karb_core::auth::{Actor, ActorKind};
use karb_core::config::Config;
use karb_core::ctx::Ctx;
use karb_core::proposal::{ProposalStatus, content_hash};
use karb_server::app::build_app;
use serde_json::json;

#[tokio::test]
async fn a_key_proposal_waiting_under_v0_18_35_is_listed_and_decided() {
    let dir = tempfile::tempdir().unwrap();
    let (_app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let owner = Ctx {
        lang: None,
        actor: Actor {
            sub: "01900000-0000-7000-8000-0000000000e1".into(),
            username: "owner".into(),
            perms: vec!["*:*".into()],
            kind: ActorKind::Human,
        },
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    let id = "01900000-0000-7000-8000-0000000000d1";
    let input = json!({"data": {"question": "پرسش قدیمی", "answer": "پاسخ", "position": 1,
                                "published": true}});
    sqlx::query(
        "INSERT INTO proposal
         (id, origin, key, command, input, content_hash, summary, provenance, effect_key,
          proposed_by, status, created_at, expires_at)
         VALUES (?, 'api', 'golden-key-1', 'faq_item.create', ?, ?, ?, 'untrusted', ?,
                 ?, 'pending', '2026-12-25T10:00:00.000Z', '2099-01-01T00:00:00.000Z')",
    )
    .bind(id)
    .bind(input.to_string())
    .bind(content_hash("faq_item.create", &input))
    .bind("افزودن یک پرسش")
    .bind(format!("proposal:{id}"))
    .bind(format!("agent:{}", owner.actor.sub))
    .execute(&state.pool)
    .await
    .unwrap();

    let waiting = state.proposals.pending(None).await.unwrap();
    assert_eq!(waiting.len(), 1, "the waiting proposal is read");
    assert_eq!(waiting[0].id, id);
    assert_eq!(waiting[0].command, "faq_item.create");
    assert_eq!(waiting[0].input, input);
    assert_eq!(waiting[0].provenance, "untrusted");
    assert_eq!(
        state.proposals.status(id).await.unwrap(),
        ProposalStatus::Pending
    );

    let decided = state.proposals.decide(&owner, id, true).await.unwrap();
    assert_eq!(decided["status"], "approved");
    assert_eq!(
        state.proposals.status(id).await.unwrap(),
        ProposalStatus::Approved
    );
    let made: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM event_log WHERE entity_type = 'faq_item' AND cause = ?",
    )
    .bind(format!("proposal:{id}"))
    .fetch_one(&state.pool)
    .await
    .unwrap();
    assert_eq!(
        made, 1,
        "its command ran as written, under the proposal's cause"
    );
}
