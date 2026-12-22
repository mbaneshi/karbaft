//! The envelope spine (#575): the door sets trust and sensitivity, what is
//! derived never loosens them, an unknown type is quarantined, and no
//! payload reaches the event log. A door admits in process (`admit_in`).

use chrono::{DateTime, Duration, Utc};
use karb_core::auth::create_user;
use karb_core::command::CommandError;
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::envelope::{
    self, Channel, Direction, Envelopes, NewEnvelope, Payload, Policy, PrincipalKind, Receptor,
    Registry, Relation, Sensitivity, State, Trust, Visibility, admit_in, inherit,
};
use serde_json::{Value, json};
use sqlx::SqlitePool;

fn any(_: &Value) -> Result<(), String> {
    Ok(())
}

fn has_text(v: &Value) -> Result<(), String> {
    match v["text"].as_str() {
        Some(_) => Ok(()),
        None => Err("a message has a text".into()),
    }
}

const TEXT: Receptor = Receptor {
    type_id: "message.text",
    version: 1,
    direction: Direction::In,
    max_inline_bytes: 200,
    default_trust: Trust::Verified,
    default_sensitivity: Sensitivity::Business,
    retention_days: 90,
    allowed_channels: &[],
    validate: has_text,
};
/// A type that is public and internal by default: only its channel and its
/// parent can make it stricter.
const NOTICE: Receptor = Receptor {
    type_id: "notice.public",
    version: 1,
    direction: Direction::In,
    max_inline_bytes: 200,
    default_trust: Trust::Internal,
    default_sensitivity: Sensitivity::Public,
    retention_days: 0,
    allowed_channels: &[],
    validate: any,
};
const SCAN: Receptor = Receptor {
    type_id: "scan.medical",
    default_sensitivity: Sensitivity::Medical,
    allowed_channels: &["desk"],
    ..NOTICE
};
const OUT: Receptor = Receptor {
    type_id: "message.out",
    direction: Direction::Out,
    default_sensitivity: Sensitivity::Business,
    allowed_channels: &["bale", "sms"],
    ..NOTICE
};

const FORM: Channel = Channel {
    id: "form",
    ceiling: Trust::External,
    default_sensitivity: Sensitivity::Public,
};
const DESK: Channel = Channel {
    id: "desk",
    ceiling: Trust::Internal,
    default_sensitivity: Sensitivity::Public,
};
const BALE: Channel = Channel {
    id: "bale",
    ceiling: Trust::Verified,
    default_sensitivity: Sensitivity::Personal,
};
const SMS: Channel = Channel {
    id: "sms",
    ceiling: Trust::External,
    default_sensitivity: Sensitivity::Personal,
};

struct T {
    _dir: tempfile::TempDir,
    pool: SqlitePool,
    envelopes: Envelopes,
    owner: Ctx,
}

/// A password made once per test run, so no literal secret sits in the tests.
fn test_password() -> String {
    format!(
        "pw-{}-{:?}",
        std::process::id(),
        std::time::SystemTime::now()
    )
}

async fn setup() -> T {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let owner = create_user(&pool, "admin", &test_password(), "admin")
        .await
        .unwrap();
    let mut registry = Registry::default();
    for r in [TEXT, NOTICE, SCAN, OUT] {
        registry.register_receptor(r).unwrap();
    }
    for c in [FORM, DESK, BALE, SMS] {
        registry.register_channel(c).unwrap();
    }
    T {
        _dir: dir,
        envelopes: Envelopes::new(pool.clone(), registry),
        pool,
        owner: Ctx::system(owner),
    }
}

/// What a door hands to `admit_in`, written as JSON for the tests' sake.
fn input(type_: &str, source: &str, payload: Value) -> Value {
    json!({"type": type_, "source": source, "payload": payload})
}

/// Admits as a door does: in process, on its own write transaction.
async fn admit_as(t: &T, ctx: &Ctx, i: Value) -> Result<Value, CommandError> {
    let text = |k: &str| i[k].as_str().map(str::to_owned);
    let new = NewEnvelope {
        type_: text("type").unwrap(),
        source: text("source").unwrap(),
        dedupe_key: text("dedupe_key"),
        principal_kind: PrincipalKind::Channel,
        principal_id: text("source").unwrap(),
        occurred_at: text("occurred_at").map(|s| {
            DateTime::parse_from_rfc3339(&s)
                .unwrap()
                .with_timezone(&Utc)
        }),
        subject: text("subject"),
        caused_by: text("caused_by"),
        payload: Payload::Inline(i["payload"].clone()),
    };
    let mut tx = t.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
    let out = admit_in(&mut tx, ctx, t.envelopes.registry(), "test.admit", new).await?;
    tx.commit().await.unwrap();
    Ok(serde_json::to_value(out).unwrap())
}

async fn admit(t: &T, input: Value) -> Result<Value, CommandError> {
    admit_as(t, &t.owner, input).await
}

async fn admitted(t: &T, input: Value) -> envelope::Envelope {
    let out = admit(t, input).await.unwrap();
    t.envelopes
        .get(out["id"].as_str().unwrap())
        .await
        .unwrap()
        .unwrap()
}

fn code(e: CommandError) -> String {
    match e {
        CommandError::Invalid(f) => format!("{f:?}"),
        other => other.code().to_owned(),
    }
}

async fn count(t: &T, sql: &'static str) -> i64 {
    sqlx::query_scalar(sql).fetch_one(&t.pool).await.unwrap()
}

// ------------------------------------------------------------ the labels

#[test]
fn sensitivity_and_trust_rank_as_the_design_says() {
    use Sensitivity::*;
    let order = [Public, Business, Personal, Financial, Location, Medical];
    assert!(order.windows(2).all(|w| w[0].rank() < w[1].rank()));
    assert!(!Trust::External.authorizes() && !Trust::Agent.authorizes());
    assert!(Trust::Verified.authorizes() && Trust::Internal.authorizes());
    assert_eq!(Sensitivity::parse("medical").unwrap(), Medical);
    assert!(Trust::parse("root").is_err());
}

fn policy(s: Sensitivity) -> Policy {
    Policy {
        sensitivity: s,
        retention_until: None,
        visibility: Visibility::Staff,
        consent: Some("c1".into()),
    }
}

#[test]
fn inherit_never_loosens() {
    let soon = Utc::now() + Duration::days(1);
    let source = Policy {
        retention_until: Some(soon),
        visibility: Visibility::Owner,
        consent: None,
        ..policy(Sensitivity::Medical)
    };
    let own = Policy {
        retention_until: Some(soon + Duration::days(30)),
        ..policy(Sensitivity::Public)
    };
    let got = inherit(own.clone(), &[policy(Sensitivity::Business), source]);
    assert_eq!(got.sensitivity, Sensitivity::Medical);
    assert_eq!(got.retention_until, Some(soon));
    assert_eq!(got.visibility, Visibility::Owner);
    assert_eq!(got.consent, None);
    assert_eq!(inherit(own.clone(), &[]), own, "no sources: its own policy");
}

#[test]
fn a_type_declared_twice_differently_stops_the_boot() {
    let mut r = Registry::default();
    r.register_receptor(TEXT).unwrap();
    r.register_receptor(TEXT).unwrap();
    let other = Receptor {
        default_trust: Trust::Internal,
        ..TEXT
    };
    assert!(r.register_receptor(other).is_err());
    r.register_channel(FORM).unwrap();
    let wider = Channel {
        ceiling: Trust::Internal,
        ..FORM
    };
    assert!(r.register_channel(wider).is_err());
    assert!(r.receptor("gps.point").is_none());
}

// ------------------------------------------------------------ the door in

#[tokio::test]
async fn an_envelope_roundtrips_with_its_labels() {
    let t = setup().await;
    let e = admitted(&t, input("message.text", "desk", json!({"text": "سلام"}))).await;
    assert_eq!(e.direction, Direction::In);
    assert_eq!((e.type_.as_str(), e.type_version), ("message.text", 1));
    assert_eq!(e.state, State::Admitted);
    assert_eq!(e.inline, Some(json!({"text": "سلام"})));
    assert_eq!(e.content_hash.as_deref().map(str::len), Some(64));
    assert!(e.retention_until.is_some());
    assert_eq!(e.visibility, Visibility::Staff);
}

#[tokio::test]
async fn trust_is_the_lower_of_channel_and_type_and_sensitivity_the_stricter() {
    let t = setup().await;
    let via = |source: &'static str| input("message.text", source, json!({"text": "x"}));
    let form = admitted(&t, via("form")).await;
    assert_eq!(
        (form.trust, form.sensitivity),
        (Trust::External, Sensitivity::Business)
    );
    let desk = admitted(&t, via("desk")).await;
    assert_eq!(
        desk.trust,
        Trust::Verified,
        "the type's default is below the desk's ceiling"
    );
    let bale = admitted(&t, via("bale")).await;
    assert_eq!(
        (bale.trust, bale.sensitivity),
        (Trust::Verified, Sensitivity::Personal)
    );
    // An internal type through an external door is external.
    let notice = admitted(&t, input("notice.public", "form", json!({}))).await;
    assert_eq!(notice.trust, Trust::External);
}

#[tokio::test]
async fn the_same_source_and_key_is_one_envelope_and_one_event() {
    let t = setup().await;
    let mut i = input("message.text", "bale", json!({"text": "x"}));
    i["dedupe_key"] = json!("m-1");
    let first = admit(&t, i.clone()).await.unwrap();
    let again = admit(&t, i.clone()).await.unwrap();
    assert_eq!(first["duplicate"], false);
    assert_eq!(again["duplicate"], true);
    assert_eq!(again["id"], first["id"]);
    assert_eq!(count(&t, "SELECT COUNT(*) FROM envelope").await, 1);
    assert_eq!(
        count(
            &t,
            "SELECT COUNT(*) FROM event_log WHERE entity_type = 'envelope'"
        )
        .await,
        1
    );
    // The same key from another source is another envelope.
    i["source"] = json!("form");
    assert_eq!(admit(&t, i).await.unwrap()["duplicate"], false);
    assert_eq!(count(&t, "SELECT COUNT(*) FROM envelope").await, 2);
}

#[tokio::test]
async fn two_racing_admits_with_one_key_leave_one_row() {
    let t = setup().await;
    let mut i = input("message.text", "bale", json!({"text": "x"}));
    i["dedupe_key"] = json!("m-1");
    let (a, b) = tokio::join!(admit(&t, i.clone()), admit(&t, i));
    let (a, b) = (a.unwrap(), b.unwrap());
    assert_eq!(a["id"], b["id"]);
    assert_ne!(a["duplicate"], b["duplicate"]);
    assert_eq!(count(&t, "SELECT COUNT(*) FROM envelope").await, 1);
}

#[tokio::test]
async fn an_unknown_type_is_quarantined_not_guessed() {
    let t = setup().await;
    let e = admitted(&t, input("gps.point", "desk", json!({"lat": 1}))).await;
    assert_eq!(e.state, State::Quarantined);
    assert_eq!(
        e.trust,
        Trust::External,
        "the desk's ceiling does not vouch for it"
    );
    assert_eq!(e.sensitivity, Sensitivity::Personal);
    assert!(e.retention_until.is_some());
    let events: Vec<String> =
        sqlx::query_scalar("SELECT event FROM event_log WHERE entity_type = 'envelope'")
            .fetch_all(&t.pool)
            .await
            .unwrap();
    assert_eq!(events, ["envelope.quarantined"]);
    // An unknown channel is refused: nothing vouches for the door itself.
    let refused = admit(&t, input("message.text", "telepathy", json!({"text": "x"}))).await;
    assert!(code(refused.unwrap_err()).contains("envelope.unknown_channel"));
}

#[tokio::test]
async fn what_does_not_fit_the_type_is_refused() {
    let t = setup().await;
    let long = "x".repeat(300);
    let too_large = admit(&t, input("message.text", "desk", json!({"text": long}))).await;
    assert!(code(too_large.unwrap_err()).contains("envelope.too_large"));
    let invalid = admit(&t, input("message.text", "desk", json!({"body": "x"}))).await;
    assert!(code(invalid.unwrap_err()).contains("envelope.invalid_payload"));
    let wrong_door = admit(&t, input("scan.medical", "form", json!({}))).await;
    assert!(code(wrong_door.unwrap_err()).contains("envelope.channel_not_allowed"));
    let outbound = admit(&t, input("message.out", "bale", json!({}))).await;
    assert!(code(outbound.unwrap_err()).contains("envelope.not_inbound"));
    assert_eq!(count(&t, "SELECT COUNT(*) FROM envelope").await, 0);
}

#[tokio::test]
async fn occurred_at_may_be_past_but_not_over_a_day_ahead() {
    let t = setup().await;
    let at = |d: Duration| {
        let mut i = input("message.text", "desk", json!({"text": "x"}));
        i["occurred_at"] = json!((Utc::now() + d).to_rfc3339());
        i
    };
    let ahead = admit(&t, at(Duration::days(2))).await;
    assert!(code(ahead.unwrap_err()).contains("envelope.in_the_future"));
    let past = admitted(&t, at(-Duration::days(400))).await;
    assert!(past.occurred_at < past.received_at - Duration::days(399));
    assert!(Utc::now() - past.received_at < Duration::minutes(1));
}

#[tokio::test]
async fn payload_text_never_appears_in_the_event_log() {
    let t = setup().await;
    let secret = "09121234567";
    let mut known = input("message.text", "bale", json!({"text": secret}));
    known["subject"] = json!(secret);
    admit(&t, known).await.unwrap();
    admit(&t, input("gps.point", "bale", json!({"phone": secret})))
        .await
        .unwrap();
    let rows: Vec<String> = sqlx::query_scalar(
        "SELECT coalesce(before, '') || coalesce(after, '') || coalesce(changed, '') || entity_id
         FROM event_log WHERE entity_type = 'envelope'",
    )
    .fetch_all(&t.pool)
    .await
    .unwrap();
    assert_eq!(rows.len(), 2);
    for row in rows {
        assert!(!row.contains(secret));
    }
}

#[tokio::test]
async fn a_door_admits_only_the_types_its_actor_may() {
    let t = setup().await;
    let mut clerk = t.owner.actor.clone();
    clerk.perms = vec!["envelope:admit:notice.public".into()];
    let clerk = Ctx::system(clerk);
    let other_type = input("message.text", "desk", json!({"text": "x"}));
    let refused = admit_as(&t, &clerk, other_type).await;
    assert!(matches!(refused, Err(CommandError::Forbidden { .. })));
    admit_as(&t, &clerk, input("notice.public", "desk", json!({})))
        .await
        .unwrap();
    assert_eq!(count(&t, "SELECT COUNT(*) FROM envelope").await, 1);
}

// ------------------------------------------------- derived things and links

#[tokio::test]
async fn a_derived_envelope_is_never_more_permissive_than_its_parent() {
    let t = setup().await;
    let parent = admitted(&t, input("scan.medical", "desk", json!({}))).await;
    let mut child = input("notice.public", "desk", json!({}));
    child["caused_by"] = json!(parent.id);
    let child = admitted(&t, child).await;
    assert_eq!(child.sensitivity, Sensitivity::Medical);
    assert_eq!(
        t.envelopes.links(&child.id).await.unwrap(),
        [(parent.id.clone(), Relation::DerivedFrom)]
    );

    // The parent's payload goes; its labels stay and still bind what follows.
    let mut tx = t.pool.begin().await.unwrap();
    envelope::tombstone_in(&mut tx, &t.owner, "test.delete", &parent.id)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let gone = t.envelopes.get(&parent.id).await.unwrap().unwrap();
    assert_eq!((gone.state, gone.inline), (State::Tombstoned, None));
    assert_eq!(
        gone.content_hash, None,
        "a short payload's hash goes with it"
    );
    let mut later = input("notice.public", "desk", json!({}));
    later["caused_by"] = json!(parent.id);
    assert_eq!(admitted(&t, later).await.sensitivity, Sensitivity::Medical);

    let mut orphan = input("notice.public", "desk", json!({}));
    orphan["caused_by"] = json!("nope");
    assert!(code(admit(&t, orphan).await.unwrap_err()).contains("envelope.unknown_parent"));
}

// ------------------------------------------------------ what a review found

#[tokio::test]
async fn what_is_made_from_an_external_source_is_no_more_trusted_than_it() {
    let t = setup().await;
    let outside = admitted(&t, input("message.text", "form", json!({"text": "x"}))).await;
    assert_eq!(outside.trust, Trust::External);
    let mut child = input("notice.public", "desk", json!({}));
    child["caused_by"] = json!(outside.id);
    let child = admitted(&t, child).await;
    assert_eq!(child.trust, Trust::External);
    assert!(!child.trust.authorizes());
}

#[tokio::test]
async fn a_quarantined_envelope_is_a_source_of_nothing() {
    let t = setup().await;
    let held = admitted(&t, input("gps.point", "desk", json!({}))).await;
    let mut child = input("notice.public", "desk", json!({}));
    child["caused_by"] = json!(held.id);
    assert!(code(admit(&t, child).await.unwrap_err()).contains("envelope.unknown_parent"));
}

#[tokio::test]
async fn a_type_id_is_never_free_text() {
    let t = setup().await;
    for bad in ["", "Has Space", "09121234567 رضا", &"x".repeat(65)] {
        let refused = admit(&t, input(bad, "desk", json!({}))).await;
        assert!(
            code(refused.unwrap_err()).contains("envelope.invalid_type"),
            "{bad:?}"
        );
    }
    assert_eq!(
        count(
            &t,
            "SELECT COUNT(*) FROM event_log WHERE entity_type = 'envelope'"
        )
        .await,
        0
    );
}
