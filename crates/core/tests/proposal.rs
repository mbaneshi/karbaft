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
