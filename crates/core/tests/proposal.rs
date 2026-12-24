use chrono::{DateTime, Duration, TimeZone, Utc};
use karb_core::auth::Actor;
use karb_core::clock::Clock;
use karb_core::ctx::Ctx;
use karb_core::ids::UuidV7;
use karb_core::proposal::{
    NewProposal, ProposalError, ProposalStatus, Proposals, Provenance, canonical_hash, content_hash,
};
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
    props: Proposals,
}

async fn setup() -> T {
    // The page blocks live in their own crate since UI stage 5a (#706).
    karb_module_blocks::install();
    let dir = tempfile::tempdir().unwrap();
    let pool = karb_core::db::open(dir.path()).await.unwrap();
    let clock = Arc::new(MoveClock(Mutex::new(
        Utc.with_ymd_and_hms(2026, 12, 20, 9, 0, 0).unwrap(),
    )));
    let ctx = Ctx {
        actor: Actor::system(),
        clock: clock.clone(),
        ids: Arc::new(UuidV7),
        cause: None,
        lang: None,
    };
    T {
        _dir: dir,
        props: Proposals::new(pool.clone(), clock.clone()),
        pool,
        clock,
        ctx,
    }
}

fn new<'a>(origin: &'a str, key: &'a str, input: &'a Value) -> NewProposal<'a> {
    NewProposal {
        origin,
        key,
        command: "test.do",
        input,
        summary: "do the thing",
        provenance: Provenance::Trusted,
        effect_key: None,
        ttl: None,
    }
}

async fn events(t: &T, id: &str) -> Vec<(String, Option<String>)> {
    sqlx::query_as("SELECT event, after FROM event_log WHERE entity_id = ? ORDER BY seq")
        .bind(id)
        .fetch_all(&t.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn propose_stores_a_pending_row_and_logs_no_content() {
    let t = setup().await;
    let input = json!({"secret": "hunter2"});
    let id = t
        .props
        .propose(&t.ctx, new("engine", "k1", &input))
        .await
        .unwrap();
    let row: (String, String, String, String) = sqlx::query_as(
        "SELECT status, created_at, expires_at, effect_key FROM proposal WHERE id = ?",
    )
    .bind(&id)
    .fetch_one(&t.pool)
    .await
    .unwrap();
    assert_eq!(row.0, "pending");
    let created = DateTime::parse_from_rfc3339(&row.1).unwrap();
    let expires = DateTime::parse_from_rfc3339(&row.2).unwrap();
    assert_eq!(expires - created, Duration::hours(24));
    assert_eq!(row.3, format!("proposal:{id}"));
    let ev = events(&t, &id).await;
    assert_eq!(ev.len(), 1);
    assert_eq!(ev[0].0, "proposal.proposed");
    let after: Value = serde_json::from_str(ev[0].1.as_deref().unwrap()).unwrap();
    assert_eq!(
        after,
        json!({
            "command": "test.do", "origin": "engine", "key": "k1",
            "content_hash": content_hash("test.do", &input), "status": "pending",
        })
    );
    assert!(!ev[0].1.as_deref().unwrap().contains("hunter2"));
    assert_eq!(t.props.status(&id).await.unwrap(), ProposalStatus::Pending);
}

#[tokio::test]
async fn the_same_request_twice_returns_the_same_id() {
    let t = setup().await;
    let input = json!({"a": 1});
    let a = t
        .props
        .propose(&t.ctx, new("engine", "k", &input))
        .await
        .unwrap();
    let b = t
        .props
        .propose(&t.ctx, new("engine", "k", &input))
        .await
        .unwrap();
    assert_eq!(a, b);
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM proposal")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(n, 1);
    assert_eq!(events(&t, &a).await.len(), 1);
}

#[tokio::test]
async fn a_changed_input_under_the_same_key_is_a_new_proposal() {
    let t = setup().await;
    let (i1, i2) = (json!({"a": 1}), json!({"a": 2}));
    let a = t
        .props
        .propose(&t.ctx, new("engine", "k", &i1))
        .await
        .unwrap();
    let b = t
        .props
        .propose(&t.ctx, new("engine", "k", &i2))
        .await
        .unwrap();
    assert_ne!(a, b);
}

#[tokio::test]
async fn the_cap_is_per_origin() {
    let t = setup().await;
    t.props.limit("a", 2);
    let inputs: Vec<Value> = (0..3).map(|n| json!({"n": n})).collect();
    t.props
        .propose(&t.ctx, new("a", "k0", &inputs[0]))
        .await
        .unwrap();
    t.props
        .propose(&t.ctx, new("a", "k1", &inputs[1]))
        .await
        .unwrap();
    let err = t
        .props
        .propose(&t.ctx, new("a", "k2", &inputs[2]))
        .await
        .unwrap_err();
    assert!(matches!(
        err.downcast_ref::<ProposalError>(),
        Some(ProposalError::QueueFull)
    ));
    t.props
        .propose(&t.ctx, new("b", "k2", &inputs[2]))
        .await
        .unwrap();
}

#[tokio::test]
async fn one_proposer_of_an_origin_leaves_room_for_the_others() {
    let t = setup().await;
    t.props.limit("a", 3);
    t.props.limit_each("a", 1);
    let inputs: Vec<Value> = (0..2).map(|n| json!({"n": n})).collect();
    t.props
        .propose(&t.ctx, new("a", "k0", &inputs[0]))
        .await
        .unwrap();
    let err = t
        .props
        .propose(&t.ctx, new("a", "k1", &inputs[1]))
        .await
        .unwrap_err();
    assert!(err.downcast_ref::<ProposalError>().is_some());
    let mut other = t.ctx.clone();
    other.actor.sub = "someone-else".to_owned();
    assert_eq!(t.props.room_for("a", &other.actor.sub).await.unwrap(), 1);
    t.props
        .propose(&other, new("a", "k1", &inputs[1]))
        .await
        .unwrap();
}

#[tokio::test]
async fn pending_leaves_out_expired_rows_and_filters_by_origin() {
    let t = setup().await;
    let input = json!({});
    let short = NewProposal {
        ttl: Some(Duration::hours(1)),
        ..new("a", "short", &input)
    };
    let first = t.props.propose(&t.ctx, short).await.unwrap();
    *t.clock.0.lock().unwrap() = Utc.with_ymd_and_hms(2026, 12, 20, 9, 1, 0).unwrap();
    let second = t
        .props
        .propose(&t.ctx, new("a", "long", &input))
        .await
        .unwrap();
    let other = t
        .props
        .propose(&t.ctx, new("b", "long", &input))
        .await
        .unwrap();
    let ids =
        |v: Vec<karb_core::proposal::Proposal>| v.into_iter().map(|p| p.id).collect::<Vec<_>>();
    assert_eq!(
        ids(t.props.pending(None).await.unwrap()),
        vec![first.clone(), second.clone(), other.clone()]
    );
    assert_eq!(
        ids(t.props.pending(Some("a")).await.unwrap()),
        vec![first.clone(), second.clone()]
    );
    *t.clock.0.lock().unwrap() = Utc.with_ymd_and_hms(2026, 12, 20, 11, 0, 0).unwrap();
    assert_eq!(ids(t.props.pending(Some("a")).await.unwrap()), vec![second]);
    assert_eq!(
        t.props.status(&first).await.unwrap(),
        ProposalStatus::Expired
    );
}

#[tokio::test]
async fn check_unchanged_compares_the_pinned_content() {
    let t = setup().await;
    let input = json!({"a": 1, "b": 2});
    let id = t
        .props
        .propose(&t.ctx, new("engine", "k", &input))
        .await
        .unwrap();
    assert!(
        t.props
            .check_unchanged(&id, "test.do", &json!({"b": 2, "a": 1}))
            .await
            .unwrap()
    );
    assert!(
        !t.props
            .check_unchanged(&id, "test.do", &json!({"a": 9}))
            .await
            .unwrap()
    );
    assert!(
        !t.props
            .check_unchanged(&id, "test.other", &input)
            .await
            .unwrap()
    );
    assert_eq!(t.props.result(&id).await.unwrap(), None);
}

#[test]
fn canonical_hash_ignores_key_order_and_matches_the_engine_value() {
    let a = json!({"b": [1, {"z": null, "a": "ب"}], "a": 1.5});
    let b = json!({"a": 1.5, "b": [1, {"a": "ب", "z": null}]});
    assert_eq!(canonical_hash(&a), canonical_hash(&b));
    assert_eq!(
        canonical_hash(&a),
        "36cd3818cc84425b052301e09069acfd46b1c116be7fb604c4b740d4bd25f4f1"
    );
}

async fn status_row(t: &T, id: &str) -> (String, Option<String>, Option<String>, Option<String>) {
    sqlx::query_as("SELECT status, summary, input, result FROM proposal WHERE id = ?")
        .bind(id)
        .fetch_one(&t.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn sweep_expires_what_is_due_and_logs_each() {
    let t = setup().await;
    let a = t
        .props
        .propose(&t.ctx, new("engine", "a", &json!({"n": 1})))
        .await
        .unwrap();
    let b = t
        .props
        .propose(&t.ctx, new("engine", "b", &json!({"n": 2})))
        .await
        .unwrap();
    // Nothing is due yet: the sweep does nothing and writes nothing.
    assert_eq!(t.props.sweep(&t.ctx).await.unwrap(), (0, 0));
    assert_eq!(events(&t, &a).await.len(), 1);
    *t.clock.0.lock().unwrap() = Utc.with_ymd_and_hms(2026, 12, 21, 9, 0, 1).unwrap();
    assert_eq!(t.props.sweep(&t.ctx).await.unwrap(), (2, 0));
    for id in [&a, &b] {
        assert_eq!(status_row(&t, id).await.0, "expired");
        let ev = events(&t, id).await;
        assert_eq!(ev.last().unwrap().0, "proposal.expired");
    }
    // A second sweep finds nothing and logs nothing.
    assert_eq!(t.props.sweep(&t.ctx).await.unwrap(), (0, 0));
    assert_eq!(events(&t, &a).await.len(), 2);
}

#[tokio::test]
async fn sweep_settles_as_approved_when_the_effect_already_happened() {
    let t = setup().await;
    let input = json!({"n": 1});
    let id = t
        .props
        .propose(
            &t.ctx,
            NewProposal {
                effect_key: Some("test:effect:1"),
                ..new("engine", "a", &input)
            },
        )
        .await
        .unwrap();
    // The approver's command committed; the proposal was never marked.
    let ran = Ctx {
        cause: Some("test:effect:1".into()),
        actor: Actor {
            sub: "uA".into(),
            ..Actor::system()
        },
        ..t.ctx.clone()
    };
    let mut tx = t.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
    karb_core::eventlog::append(
        &mut tx,
        &ran,
        None,
        karb_core::eventlog::NewEvent {
            entity_type: "thing",
            entity_id: "x",
            event: "thing.created",
            before: None,
            after: None,
            changed: None,
        },
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    *t.clock.0.lock().unwrap() = Utc.with_ymd_and_hms(2026, 12, 21, 9, 0, 1).unwrap();
    assert_eq!(t.props.sweep(&t.ctx).await.unwrap(), (0, 0));
    assert_eq!(status_row(&t, &id).await.0, "approved");
    let names: Vec<String> = events(&t, &id).await.into_iter().map(|e| e.0).collect();
    assert_eq!(names, ["proposal.proposed", "proposal.decided"]);
}

#[tokio::test]
async fn sweep_blanks_text_thirty_days_after_settling_and_keeps_the_hash() {
    let t = setup().await;
    let input = json!({"secret": "hunter2"});
    let rejected = t
        .props
        .propose(&t.ctx, new("engine", "r", &input))
        .await
        .unwrap();
    let expired = t
        .props
        .propose(&t.ctx, new("engine", "e", &input))
        .await
        .unwrap();
    sqlx::query("UPDATE proposal SET status='rejected', result='null', decided_at=?, decided_by='u1' WHERE id=?")
        .bind(karb_core::clock::to_db(t.clock.now()))
        .bind(&rejected)
        .execute(&t.pool)
        .await
        .unwrap();
    // Day 20: the expiry (day 1) is 19 days old, the rejection 20: both kept.
    *t.clock.0.lock().unwrap() = Utc.with_ymd_and_hms(2027, 1, 9, 9, 0, 0).unwrap();
    assert_eq!(t.props.sweep(&t.ctx).await.unwrap(), (1, 0));
    assert!(status_row(&t, &rejected).await.2.is_some());
    // Past 30 days from the rejection (day 0) but not from the expiry (day 1)?
    // Day 30.5 from creation: rejection 30.5 old, expiry 29.5 old.
    *t.clock.0.lock().unwrap() = Utc.with_ymd_and_hms(2027, 1, 19, 21, 0, 0).unwrap();
    assert_eq!(t.props.sweep(&t.ctx).await.unwrap(), (0, 1));
    let r = status_row(&t, &rejected).await;
    assert_eq!(
        (r.0.as_str(), &r.1, &r.2, &r.3),
        ("rejected", &None, &None, &None)
    );
    assert!(status_row(&t, &expired).await.2.is_some());
    // The next day the expired row follows; the hash and keys stay.
    *t.clock.0.lock().unwrap() = Utc.with_ymd_and_hms(2027, 1, 21, 9, 0, 0).unwrap();
    assert_eq!(t.props.sweep(&t.ctx).await.unwrap(), (0, 1));
    let e = status_row(&t, &expired).await;
    assert_eq!(
        (e.0.as_str(), &e.1, &e.2, &e.3),
        ("expired", &None, &None, &None)
    );
    let kept: (String, String, String) =
        sqlx::query_as("SELECT content_hash, command, key FROM proposal WHERE id = ?")
            .bind(&expired)
            .fetch_one(&t.pool)
            .await
            .unwrap();
    assert_eq!(kept.0, content_hash("test.do", &input));
    assert_eq!((kept.1.as_str(), kept.2.as_str()), ("test.do", "e"));
    // One event per sweep that blanked, holding a count and nothing else.
    let blanked: Vec<(String, Option<String>)> =
        sqlx::query_as("SELECT event, after FROM event_log WHERE entity_id = 'sweep' ORDER BY seq")
            .fetch_all(&t.pool)
            .await
            .unwrap();
    assert_eq!(blanked.len(), 2);
    assert_eq!(blanked[0].0, "proposal.blanked");
    assert_eq!(
        serde_json::from_str::<Value>(blanked[0].1.as_deref().unwrap()).unwrap(),
        json!({"count": 1})
    );
    // Nothing left to blank: no new event.
    assert_eq!(t.props.sweep(&t.ctx).await.unwrap(), (0, 0));
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM event_log WHERE entity_id='sweep'")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(n, 2);
}

#[tokio::test]
async fn sweep_never_blanks_a_pending_proposal() {
    let t = setup().await;
    let id = t
        .props
        .propose(
            &t.ctx,
            NewProposal {
                ttl: Some(Duration::days(400)),
                ..new("engine", "p", &json!({"n": 1}))
            },
        )
        .await
        .unwrap();
    *t.clock.0.lock().unwrap() = Utc.with_ymd_and_hms(2027, 3, 1, 9, 0, 0).unwrap();
    assert_eq!(t.props.sweep(&t.ctx).await.unwrap(), (0, 0));
    let row = status_row(&t, &id).await;
    assert_eq!(row.0, "pending");
    assert!(row.1.is_some() && row.2.is_some());
}

#[tokio::test]
async fn sweep_settles_and_blanks_in_one_transaction() {
    let t = setup().await;
    let a = t
        .props
        .propose(&t.ctx, new("engine", "a", &json!({"n": 1})))
        .await
        .unwrap();
    let b = t
        .props
        .propose(&t.ctx, new("engine", "b", &json!({"n": 2})))
        .await
        .unwrap();
    let old = t
        .props
        .propose(&t.ctx, new("engine", "o", &json!({"n": 3})))
        .await
        .unwrap();
    sqlx::query(
        "UPDATE proposal SET status='rejected', result='null', decided_at='2026-11-01T00:00:00.000Z',
                decided_by='u1' WHERE id = ?",
    )
    .bind(&old)
    .execute(&t.pool)
    .await
    .unwrap();
    *t.clock.0.lock().unwrap() = Utc.with_ymd_and_hms(2026, 12, 21, 9, 0, 1).unwrap();
    let before: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM event_log")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    // The pass would write three events (two expiries, one blanking); the
    // second insert of it fails.
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "CREATE TRIGGER boom BEFORE INSERT ON event_log
         WHEN (SELECT COUNT(*) FROM event_log) >= {} BEGIN SELECT RAISE(ABORT, 'boom'); END",
        before + 1
    )))
    .execute(&t.pool)
    .await
    .unwrap();
    assert!(t.props.sweep(&t.ctx).await.is_err());
    for id in [&a, &b] {
        assert_eq!(status_row(&t, id).await.0, "pending");
    }
    assert!(status_row(&t, &old).await.2.is_some());
    let after: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM event_log")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(after, before);
    sqlx::query("DROP TRIGGER boom")
        .execute(&t.pool)
        .await
        .unwrap();
    assert_eq!(t.props.sweep(&t.ctx).await.unwrap(), (2, 1));
    let row = status_row(&t, &old).await;
    assert_eq!((row.1, row.2, row.3), (None, None, None));
}

#[tokio::test]
async fn proposals_are_found_again_by_the_start_of_their_key() {
    let t = setup().await;
    let input = json!({"n": 1});
    let mut ids = std::collections::BTreeMap::new();
    for key in ["a:1:1", "a:1:0", "a:10:0", "a:1:x:0", "a:1:+2", "a:1:"] {
        let id = t
            .props
            .propose(&t.ctx, new("assistant", key, &input))
            .await
            .unwrap();
        ids.insert(key, id);
    }
    t.props
        .propose(&t.ctx, new("engine", "a:1:5", &input))
        .await
        .unwrap();
    // Only this origin's keys that are the prefix plus plain digits, in number order.
    let found = t
        .props
        .ids_by_key_prefix("assistant", "a:1:")
        .await
        .unwrap();
    assert_eq!(found, [ids["a:1:0"].clone(), ids["a:1:1"].clone()]);
}
