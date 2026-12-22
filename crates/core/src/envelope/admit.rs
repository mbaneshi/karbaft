//! The door in: `envelope.admit`.

use super::{Envelopes, bad, db, log, policy_of, source_in, sqlite, type_id_ok};
use super::{Policy, Registry, inherit, types::*};
use crate::command::{Autonomy, Command, CommandError};
use crate::ctx::Ctx;
use crate::proposal::canonical_hash;
use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::SqliteConnection;

/// An envelope of a type nobody declared is kept this long and no longer.
const QUARANTINE_DAYS: i64 = 30;
const QUARANTINE_MAX_INLINE: usize = 64 * 1024;

pub enum Payload {
    Inline(Value),
    /// A stored object. The hash is the SHA-256 of its bytes, computed by
    /// the store that holds them.
    Blob {
        blob_id: String,
        content_hash: String,
        mime: String,
        size: i64,
    },
}

pub struct NewEnvelope {
    pub type_: String,
    /// The channel it came through.
    pub source: String,
    pub dedupe_key: Option<String>,
    pub principal_kind: PrincipalKind,
    pub principal_id: String,
    pub occurred_at: Option<DateTime<Utc>>,
    pub subject: Option<String>,
    pub caused_by: Option<String>,
    pub payload: Payload,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Admitted {
    pub id: String,
    pub state: State,
    /// This source already admitted this key: `id` is the first envelope.
    pub duplicate: bool,
}

/// Admits one envelope inside the caller's transaction, with its event.
/// Trust and sensitivity come from the channel and the type, never from
/// the caller.
pub async fn admit_in(
    conn: &mut SqliteConnection,
    ctx: &Ctx,
    registry: &Registry,
    new: NewEnvelope,
) -> Result<Admitted, CommandError> {
    if !type_id_ok(&new.type_) {
        return Err(bad("/type", "envelope.invalid_type", "not a type id"));
    }
    if !ctx.actor.can(&format!("envelope:admit:{}", new.type_)) {
        return Err(CommandError::Forbidden {
            reason: format!("this actor may not admit {}", new.type_),
        });
    }
    let Some(channel) = registry.channel(&new.source) else {
        return Err(bad(
            "/source",
            "envelope.unknown_channel",
            "no such channel",
        ));
    };
    let now = ctx.clock.now();
    let occurred_at = new.occurred_at.unwrap_or(now);
    if occurred_at > now + Duration::days(1) {
        return Err(bad(
            "/occurred_at",
            "envelope.in_the_future",
            "more than one day ahead of now",
        ));
    }
    let receptor = registry.receptor(&new.type_);
    if let Some(r) = receptor {
        if r.direction != Direction::In {
            return Err(bad(
                "/type",
                "envelope.not_inbound",
                "this type only leaves",
            ));
        }
        if !r.allowed_channels.is_empty() && !r.allowed_channels.contains(&channel.id) {
            return Err(bad(
                "/source",
                "envelope.channel_not_allowed",
                "this type does not come through this channel",
            ));
        }
    }
    if let Some(key) = &new.dedupe_key
        && let Some((id, state)) = sqlite::by_key_in(conn, &new.source, key).await?
    {
        return Ok(Admitted {
            id,
            state: State::parse(&state)?,
            duplicate: true,
        });
    }
    let (kind, inline, blob_id, hash, mime, size) = match new.payload {
        Payload::Inline(v) => {
            let size = v.to_string().len();
            if size > receptor.map_or(QUARANTINE_MAX_INLINE, |r| r.max_inline_bytes) {
                return Err(bad(
                    "/payload",
                    "envelope.too_large",
                    "too large to hold inline",
                ));
            }
            if let Some(Err(why)) = receptor.map(|r| (r.validate)(&v)) {
                return Err(bad("/payload", "envelope.invalid_payload", why));
            }
            let hash = canonical_hash(&v);
            (PayloadKind::Inline, Some(v), None, hash, None, size as i64)
        }
        Payload::Blob {
            blob_id,
            content_hash,
            mime,
            size,
        } => (
            PayloadKind::Blob,
            None,
            Some(blob_id),
            content_hash,
            Some(mime),
            size,
        ),
    };
    let parent = match &new.caused_by {
        None => None,
        Some(id) => Some(source_in(conn, "/caused_by", id).await?),
    };
    let stricter = |a: Sensitivity, b: Sensitivity| if a.rank() >= b.rank() { a } else { b };
    let (trust, own, days, state) = match receptor {
        Some(r) => (
            if r.default_trust.rank() < channel.ceiling.rank() {
                r.default_trust
            } else {
                channel.ceiling
            },
            stricter(r.default_sensitivity, channel.default_sensitivity),
            i64::from(r.retention_days),
            State::Admitted,
        ),
        None => (
            Trust::External,
            stricter(Sensitivity::Personal, channel.default_sensitivity),
            QUARANTINE_DAYS,
            State::Quarantined,
        ),
    };
    // What is made from a less trusted source is no more trusted than it.
    let trust = match &parent {
        Some(p) if p.trust.rank() < trust.rank() => p.trust,
        _ => trust,
    };
    let own = Policy {
        sensitivity: own,
        retention_until: (days > 0).then(|| now + Duration::days(days)),
        visibility: Visibility::Staff,
        consent: None,
    };
    let sources: Vec<Policy> = parent.iter().map(policy_of).collect();
    let policy = if sources.is_empty() {
        own
    } else {
        inherit(own, &sources)
    };
    let envelope = Envelope {
        id: ctx.ids.new_id(),
        direction: Direction::In,
        type_: new.type_,
        type_version: receptor.map_or(0, |r| r.version),
        source: new.source,
        dedupe_key: new.dedupe_key,
        principal_kind: new.principal_kind,
        principal_id: new.principal_id,
        occurred_at,
        received_at: now,
        subject: new.subject,
        trust,
        sensitivity: policy.sensitivity,
        retention_until: policy.retention_until,
        visibility: policy.visibility,
        consent_ref: policy.consent,
        licence: None,
        payload_kind: kind,
        inline,
        blob_id,
        content_hash: Some(hash),
        mime,
        size: Some(size),
        caused_by: new.caused_by,
        run_id: None,
        state,
    };
    sqlite::insert_in(conn, &envelope).await?;
    if let Some(parent) = &envelope.caused_by {
        sqlite::link_in(conn, &envelope.id, parent, Relation::DerivedFrom, now).await?;
    }
    let event = match state {
        State::Quarantined => "envelope.quarantined",
        _ => "envelope.admitted",
    };
    log(conn, ctx, Admit::NAME, event, &envelope).await?;
    Ok(Admitted {
        id: envelope.id,
        state,
        duplicate: false,
    })
}

/// There is no field for trust or sensitivity: the door sets them.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AdmitInput {
    #[serde(rename = "type")]
    #[schemars(rename = "type")]
    pub type_: String,
    /// The channel it came through.
    pub source: String,
    /// The source's own id for it: the same key twice is one envelope.
    pub dedupe_key: Option<String>,
    pub principal_kind: PrincipalKind,
    pub principal_id: String,
    /// When it happened at its origin, RFC 3339; absent: now.
    pub occurred_at: Option<String>,
    /// The party it concerns.
    pub subject: Option<String>,
    /// The envelope this one was made from.
    pub caused_by: Option<String>,
    /// The content, held inline.
    pub payload: Value,
}

pub(super) struct Admit(pub Envelopes);

#[async_trait]
impl Command for Admit {
    const NAME: &'static str = "envelope.admit";
    const DESCRIPTION: &'static str = "Admit something that arrived through a channel: it gets an id, its origin, and trust and sensitivity labels set from the channel and its type.";
    const PERMISSION: &'static str = "envelope:admit";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = AdmitInput;
    type Output = Admitted;

    async fn execute(&self, ctx: &Ctx, i: AdmitInput) -> Result<Admitted, CommandError> {
        self.run(ctx, i, true).await
    }

    /// The labels it would get, with every check the door runs.
    async fn dry_run(&self, ctx: &Ctx, i: AdmitInput) -> Result<Option<Value>, CommandError> {
        let out = self.run(ctx, i, false).await?;
        Ok(Some(json!({"before": Value::Null, "after": out})))
    }
}

impl Admit {
    async fn run(&self, ctx: &Ctx, i: AdmitInput, commit: bool) -> Result<Admitted, CommandError> {
        let occurred_at = match i.occurred_at.as_deref().map(DateTime::parse_from_rfc3339) {
            None => None,
            Some(Ok(t)) => Some(t.with_timezone(&Utc)),
            Some(Err(_)) => {
                return Err(bad("/occurred_at", "envelope.invalid_time", "not RFC 3339"));
            }
        };
        let mut tx = self
            .0
            .pool
            .begin_with("BEGIN IMMEDIATE")
            .await
            .map_err(db)?;
        let new = NewEnvelope {
            type_: i.type_,
            source: i.source,
            dedupe_key: i.dedupe_key,
            principal_kind: i.principal_kind,
            principal_id: i.principal_id,
            occurred_at,
            subject: i.subject,
            caused_by: i.caused_by,
            payload: Payload::Inline(i.payload),
        };
        let out = admit_in(&mut tx, ctx, &self.0.registry, new).await?;
        if commit {
            tx.commit().await.map_err(db)?;
        }
        Ok(out)
    }
}
