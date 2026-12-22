//! The envelope spine (#575): the door sets trust and sensitivity, what is
//! derived never loosens them, an unknown type is quarantined, and no
//! payload reaches the event log.

use chrono::{Duration, Utc};
use karb_core::auth::{Actor, create_user};
use karb_core::capability::AiMode;
use karb_core::clock::SystemClock;
use karb_core::command::{CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::envelope::{
    self, ArtifactKind, ArtifactStatus, Channel, Direction, Envelopes, NewArtifact, Policy,
    Receptor, Registry, Relation, Route, Sensitivity, State, Trust, Visibility, ai_route, inherit,
};
use karb_core::policy::RolePolicy;
use karb_core::proposal::{Proposals, Submitted};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::Arc;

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
    carries: Sensitivity::Public,
};
const DESK: Channel = Channel {
    id: "desk",
    ceiling: Trust::Internal,
    default_sensitivity: Sensitivity::Public,
    carries: Sensitivity::Medical,
};
const BALE: Channel = Channel {
    id: "bale",
    ceiling: Trust::Verified,
    default_sensitivity: Sensitivity::Personal,
    carries: Sensitivity::Medical,
};
const SMS: Channel = Channel {
    id: "sms",
    ceiling: Trust::External,
    default_sensitivity: Sensitivity::Personal,
    carries: Sensitivity::Personal,
};

struct T {
    _dir: tempfile::TempDir,
    pool: SqlitePool,
    commands: Arc<Commands>,
    envelopes: Envelopes,
    props: Proposals,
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
    let envelopes = Envelopes::new(pool.clone(), registry);
    let props = Proposals::new(pool.clone(), Arc::new(SystemClock));
    let mut commands = Commands::new(Arc::new(RolePolicy));
    envelopes.register_commands(&mut commands);
    props.register_commands(&mut commands);
    let commands = Arc::new(commands);
    props.bind(&commands);
    T {
        _dir: dir,
        pool,
        commands,
        envelopes,
        props,
        owner: Ctx::system(owner),
    }
}

fn agent(t: &T) -> Ctx {
    let mut actor = Actor::agent_for(&t.owner.actor);
    actor.perms = vec!["envelope:*".into()];
    Ctx::system(actor)
}

fn input(type_: &str, source: &str, payload: Value) -> Value {
    json!({"type": type_, "source": source, "principal_kind": "channel",
           "principal_id": source, "payload": payload})
}

async fn admit(t: &T, input: Value) -> Result<Value, CommandError> {
    t.commands.run(&t.owner, "envelope.admit", input).await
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
fn ai_route_never_goes_online_for_personal_or_stricter() {
    use Sensitivity::*;
    for s in [Public, Business, Personal, Financial, Location, Medical] {
        for mode in [AiMode::Off, AiMode::Online, AiMode::LocalOnly] {
            for local in [false, true] {
                let route = ai_route(s, mode, local);
                let private = s.rank() >= Personal.rank();
                let want = match (mode, private) {
                    (AiMode::Off, _) => Route::Deny,
                    (AiMode::Online, false) => Route::Online,
                    _ if local => Route::Local,
                    _ => Route::Deny,
                };
                assert_eq!(route, want, "{s:?} {mode:?} local={local}");
                assert!(!(private && route == Route::Online));
            }
        }
    }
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
async fn a_forged_trust_field_is_refused() {
    let t = setup().await;
    for field in ["trust", "sensitivity", "state"] {
        let mut i = input("message.text", "form", json!({"text": "x"}));
        i[field] = json!("internal");
        assert!(admit(&t, i).await.is_err(), "{field} was accepted");
    }
    assert_eq!(count(&t, "SELECT COUNT(*) FROM envelope").await, 0);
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
async fn an_agent_admit_needs_approval_and_the_type_needs_its_permission() {
    let t = setup().await;
    let i = input("message.text", "desk", json!({"text": "x"}));
    let by_agent = t
        .commands
        .run(&agent(&t), "envelope.admit", i.clone())
        .await;
    assert!(matches!(by_agent, Err(CommandError::NeedsApproval)));
    let mut clerk = t.owner.actor.clone();
    clerk.perms = vec![
        "envelope:admit".into(),
        "envelope:admit:notice.public".into(),
    ];
    let clerk = Ctx::system(clerk);
    let other_type = t.commands.run(&clerk, "envelope.admit", i).await;
    assert!(matches!(other_type, Err(CommandError::Forbidden { .. })));
    let own_type = input("notice.public", "desk", json!({}));
    t.commands
        .run(&clerk, "envelope.admit", own_type)
        .await
        .unwrap();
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
    let mut later = input("notice.public", "desk", json!({}));
    later["caused_by"] = json!(parent.id);
    assert_eq!(admitted(&t, later).await.sensitivity, Sensitivity::Medical);

    let mut orphan = input("notice.public", "desk", json!({}));
    orphan["caused_by"] = json!("nope");
    assert!(code(admit(&t, orphan).await.unwrap_err()).contains("envelope.unknown_parent"));
}

fn transcript(envelope_id: &str, version: &str, text: &str) -> NewArtifact {
    NewArtifact {
        envelope_id: envelope_id.to_owned(),
        kind: ArtifactKind::Transcript,
        processor: "test-stt".into(),
        processor_version: version.into(),
        model: None,
        language: Some("fa".into()),
        confidence: 0.8,
        content: json!({"text": text}),
    }
}

#[tokio::test]
async fn an_artifact_takes_the_envelopes_policy_and_waits_for_a_person() {
    let t = setup().await;
    let e = admitted(&t, input("scan.medical", "desk", json!({}))).await;
    let (id, asked) = t
        .envelopes
        .propose_artifact(&agent(&t), &t.props, transcript(&e.id, "1", "متن"))
        .await
        .unwrap();
    let Submitted::Proposed(proposal) = asked else {
        panic!("an agent's artifact was accepted without a person");
    };
    let a = t.envelopes.artifact(&id).await.unwrap().unwrap();
    assert_eq!(a.status, ArtifactStatus::Proposed);
    assert_eq!(a.sensitivity, Sensitivity::Medical);
    assert_eq!(a.retention_until, e.retention_until);

    // The agent cannot accept it itself.
    let own = json!({"artifact_id": id, "hash": a.content_hash});
    let direct = t
        .commands
        .run(&agent(&t), "envelope.accept_artifact", own)
        .await;
    assert!(matches!(direct, Err(CommandError::NeedsApproval)));

    // The proposal holds the id and the hash, not the content.
    let stored: String = sqlx::query_scalar("SELECT input FROM proposal WHERE id = ?")
        .bind(&proposal)
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert!(!stored.contains("متن"));

    t.props.decide(&t.owner, &proposal, true).await.unwrap();
    let a = t.envelopes.artifact(&id).await.unwrap().unwrap();
    assert_eq!(a.status, ArtifactStatus::Accepted);
    let e = t.envelopes.get(&e.id).await.unwrap().unwrap();
    assert_eq!(e.state, State::Understood);
}

#[tokio::test]
async fn reprocessing_adds_an_artifact_and_supersedes_on_accept() {
    let t = setup().await;
    let e = admitted(&t, input("message.text", "desk", json!({"text": "x"}))).await;
    let mut ids = Vec::new();
    for (version, text) in [("1", "اول"), ("2", "دوم"), ("3", "سوم")] {
        let (id, asked) = t
            .envelopes
            .propose_artifact(&agent(&t), &t.props, transcript(&e.id, version, text))
            .await
            .unwrap();
        let Submitted::Proposed(proposal) = asked else {
            panic!("not proposed");
        };
        ids.push((id, proposal));
    }
    t.props.decide(&t.owner, &ids[0].1, true).await.unwrap();
    t.props.decide(&t.owner, &ids[1].1, true).await.unwrap();
    t.props.decide(&t.owner, &ids[2].1, false).await.unwrap();
    let status = |i: usize| {
        let (envelopes, id) = (t.envelopes.clone(), ids[i].0.clone());
        async move { envelopes.artifact(&id).await.unwrap().unwrap().status }
    };
    assert_eq!(status(0).await, ArtifactStatus::Superseded);
    assert_eq!(status(1).await, ArtifactStatus::Accepted);
    assert_eq!(status(2).await, ArtifactStatus::Rejected);
    assert_eq!(count(&t, "SELECT COUNT(*) FROM envelope_artifact").await, 3);
}

#[tokio::test]
async fn nothing_is_derived_from_a_quarantined_envelope() {
    let t = setup().await;
    let e = admitted(&t, input("gps.point", "desk", json!({}))).await;
    let refused = t
        .envelopes
        .propose_artifact(&agent(&t), &t.props, transcript(&e.id, "1", "x"))
        .await;
    assert!(matches!(refused, Err(CommandError::NotFound(_))));
}

// ----------------------------------------------------------- the door out

fn send(channel: &str) -> Value {
    json!({"type": "message.out", "channel": channel, "recipient": "chat-1", "body": "سلام"})
}

#[tokio::test]
async fn send_writes_the_envelope_and_the_outbox_row_together() {
    let t = setup().await;
    let incoming = admitted(&t, input("message.text", "bale", json!({"text": "x"}))).await;
    let mut i = send("bale");
    i["reply_to"] = json!(incoming.id);
    let out = t.commands.run(&t.owner, "envelope.send", i).await.unwrap();
    let id = out["id"].as_str().unwrap();
    let e = t.envelopes.get(id).await.unwrap().unwrap();
    assert_eq!((e.direction, e.state), (Direction::Out, State::Admitted));
    assert_eq!(
        e.sensitivity,
        Sensitivity::Personal,
        "it answers a personal message"
    );
    assert_eq!(
        t.envelopes.links(id).await.unwrap(),
        [(incoming.id, Relation::ReplyTo)]
    );
    let row: (String, String, String) =
        sqlx::query_as("SELECT envelope_id, channel, status FROM outbox WHERE id = ?")
            .bind(out["outbox_id"].as_str().unwrap())
            .fetch_one(&t.pool)
            .await
            .unwrap();
    assert_eq!(row, (id.to_owned(), "bale".into(), "pending".into()));

    // The outbox row's status is the envelope's delivery state (K7: the
    // envelope row itself is not written by delivery).
    for (status, state) in [("sent", State::Delivered), ("failed", State::Failed)] {
        sqlx::query("UPDATE outbox SET status = ?")
            .bind(status)
            .execute(&t.pool)
            .await
            .unwrap();
        assert_eq!(t.envelopes.get(id).await.unwrap().unwrap().state, state);
    }
    assert_eq!(
        count(&t, "SELECT COUNT(*) FROM envelope WHERE state = 'admitted'").await,
        2
    );
}

#[tokio::test]
async fn a_medical_derived_reply_cannot_go_by_sms() {
    let t = setup().await;
    let scan = admitted(&t, input("scan.medical", "desk", json!({}))).await;
    let mut i = send("sms");
    i["caused_by"] = json!(scan.id);
    let refused = t.commands.run(&t.owner, "envelope.send", i.clone()).await;
    assert!(code(refused.unwrap_err()).contains("envelope.too_private_for_channel"));
    assert_eq!(count(&t, "SELECT COUNT(*) FROM outbox").await, 0);
    assert_eq!(count(&t, "SELECT COUNT(*) FROM envelope").await, 1);
    // Bale may carry it.
    i["channel"] = json!("bale");
    t.commands.run(&t.owner, "envelope.send", i).await.unwrap();
    // A plain message may go by SMS; a channel the type does not name may not.
    t.commands
        .run(&t.owner, "envelope.send", send("sms"))
        .await
        .unwrap();
    let wrong = t
        .commands
        .run(&t.owner, "envelope.send", send("desk"))
        .await;
    assert!(code(wrong.unwrap_err()).contains("envelope.channel_not_allowed"));
    let agent_send = t
        .commands
        .run(&agent(&t), "envelope.send", send("bale"))
        .await;
    assert!(matches!(agent_send, Err(CommandError::NeedsApproval)));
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
    let mut reply = send("bale");
    reply["reply_to"] = json!(held.id);
    let refused = t.commands.run(&t.owner, "envelope.send", reply).await;
    assert!(code(refused.unwrap_err()).contains("envelope.unknown_parent"));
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

async fn proposed_transcript(t: &T, envelope_id: &str) -> (String, String) {
    let (id, asked) = t
        .envelopes
        .propose_artifact(&agent(t), &t.props, transcript(envelope_id, "1", "متن"))
        .await
        .unwrap();
    let Submitted::Proposed(proposal) = asked else {
        panic!("not proposed");
    };
    (id, proposal)
}

#[tokio::test]
async fn nothing_is_accepted_after_its_envelope_is_deleted_or_its_ask_expired() {
    let t = setup().await;
    // Deleted: the artifact cannot be accepted, by the inbox or directly.
    let e = admitted(&t, input("message.text", "desk", json!({"text": "x"}))).await;
    let (id, proposal) = proposed_transcript(&t, &e.id).await;
    let hash = t
        .envelopes
        .artifact(&id)
        .await
        .unwrap()
        .unwrap()
        .content_hash;
    let mut tx = t.pool.begin().await.unwrap();
    envelope::tombstone_in(&mut tx, &t.owner, "test.delete", &e.id)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    assert!(t.props.decide(&t.owner, &proposal, true).await.is_err());
    let direct = json!({"artifact_id": id, "hash": hash});
    let refused = t
        .commands
        .run(&t.owner, "envelope.accept_artifact", direct)
        .await;
    assert!(matches!(refused, Err(CommandError::NotFound(_))));
    let gone = t.envelopes.get(&e.id).await.unwrap().unwrap();
    assert_eq!(
        gone.content_hash, None,
        "a short payload's hash goes with it"
    );

    // Expired and not yet swept: it reads as rejected and stays so.
    let e = admitted(&t, input("message.text", "desk", json!({"text": "y"}))).await;
    let (id, proposal) = proposed_transcript(&t, &e.id).await;
    sqlx::query("UPDATE proposal SET expires_at = '2000-01-01T00:00:00.000Z' WHERE id = ?")
        .bind(&proposal)
        .execute(&t.pool)
        .await
        .unwrap();
    let a = t.envelopes.artifact(&id).await.unwrap().unwrap();
    assert_eq!(a.status, ArtifactStatus::Rejected);
    let direct = json!({"artifact_id": id, "hash": a.content_hash});
    let refused = t
        .commands
        .run(&t.owner, "envelope.accept_artifact", direct)
        .await;
    assert!(code(refused.unwrap_err()).contains("envelope.artifact_decided"));
}

#[tokio::test]
async fn an_ask_that_reaches_nobody_leaves_no_artifact_waiting() {
    let t = setup().await;
    let e = admitted(&t, input("message.text", "desk", json!({"text": "x"}))).await;
    // The kernel's own processor asks like an agent does.
    let mut system = Actor::agent_for(&t.owner.actor);
    system.kind = karb_core::auth::ActorKind::System;
    system.perms = vec!["envelope:derive".into()];
    let (_, asked) = t
        .envelopes
        .propose_artifact(
            &Ctx::system(system),
            &t.props,
            transcript(&e.id, "0", "الف"),
        )
        .await
        .unwrap();
    assert!(matches!(asked, Submitted::Proposed(_)));
    // Without the permission nothing is stored.
    let mut stranger = Actor::agent_for(&t.owner.actor);
    stranger.perms = vec![];
    let refused = t
        .envelopes
        .propose_artifact(
            &Ctx::system(stranger),
            &t.props,
            transcript(&e.id, "1", "ب"),
        )
        .await;
    assert!(matches!(refused, Err(CommandError::Forbidden { .. })));
    assert_eq!(count(&t, "SELECT COUNT(*) FROM envelope_artifact").await, 1);
    // A full inbox: the artifact is stored, then marked rejected and blanked.
    t.props.limit("envelope", 1);
    let full = t
        .envelopes
        .propose_artifact(&agent(&t), &t.props, transcript(&e.id, "2", "ج"))
        .await;
    assert!(code(full.unwrap_err()).contains("approval.queue_full"));
    assert_eq!(
        count(
            &t,
            "SELECT COUNT(*) FROM envelope_artifact WHERE status = 'rejected' AND content IS NULL"
        )
        .await,
        1
    );
    assert_eq!(
        count(
            &t,
            "SELECT COUNT(*) FROM envelope_artifact WHERE status = 'proposed'"
        )
        .await,
        1
    );
}

#[tokio::test]
async fn an_agents_send_waits_for_a_person_and_a_deleted_message_is_not_sent() {
    let t = setup().await;
    let why = karb_core::proposal::Why {
        origin: "assistant",
        key: "chat-1",
        summary: "پاسخ",
        provenance: karb_core::proposal::Provenance::Internal,
    };
    let asked = t
        .props
        .submit(&agent(&t), "envelope.send", send("bale"), why)
        .await
        .unwrap();
    let Submitted::Proposed(proposal) = asked else {
        panic!("an agent sent without a person");
    };
    assert_eq!(
        count(&t, "SELECT COUNT(*) FROM envelope").await,
        0,
        "a dry run writes nothing"
    );
    assert_eq!(count(&t, "SELECT COUNT(*) FROM outbox").await, 0);
    let out = t.props.decide(&t.owner, &proposal, true).await.unwrap();
    let id = out["result"]["id"].as_str().unwrap().to_owned();
    assert_eq!(
        count(&t, "SELECT COUNT(*) FROM outbox WHERE status = 'pending'").await,
        1
    );

    let mut tx = t.pool.begin().await.unwrap();
    envelope::tombstone_in(&mut tx, &t.owner, "test.delete", &id)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let row: (String, String, String) =
        sqlx::query_as("SELECT status, body, recipient FROM outbox WHERE envelope_id = ?")
            .bind(&id)
            .fetch_one(&t.pool)
            .await
            .unwrap();
    assert_eq!(row, ("failed".into(), String::new(), String::new()));
}
