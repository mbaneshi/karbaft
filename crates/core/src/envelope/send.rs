//! The door out: `envelope.send`. Delivery is the outbox's (K5, K7).

use super::{Envelopes, bad, db, log, policy_of, source_in, sqlite};
use super::{Policy, inherit, types::*};
use crate::auth::ActorKind;
use crate::command::{Autonomy, Command, CommandError};
use crate::ctx::Ctx;
use crate::outbox;
use crate::proposal::canonical_hash;
use async_trait::async_trait;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SendInput {
    /// An outbound type, e.g. `message.out.bale`.
    #[serde(rename = "type")]
    #[schemars(rename = "type")]
    pub type_: String,
    pub channel: String,
    pub recipient: String,
    pub body: String,
    /// The incoming envelope this answers.
    pub reply_to: Option<String>,
    /// The envelope this was made from.
    pub caused_by: Option<String>,
}

pub(super) struct Send(pub Envelopes);

#[async_trait]
impl Command for Send {
    const NAME: &'static str = "envelope.send";
    const DESCRIPTION: &'static str = "Queue a message to leave by a channel. It carries the labels of what it answers, and a channel refuses what is too private for it.";
    const PERMISSION: &'static str = "envelope:send";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = SendInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, i: SendInput) -> Result<Value, CommandError> {
        self.run(ctx, i, true).await
    }

    /// The labels it would leave with, with every check the door runs.
    async fn dry_run(&self, ctx: &Ctx, i: SendInput) -> Result<Option<Value>, CommandError> {
        let out = self.run(ctx, i, false).await?;
        Ok(Some(json!({"before": Value::Null, "after": {
            "channel": out["channel"], "sensitivity": out["sensitivity"]}})))
    }
}

impl Send {
    async fn run(&self, ctx: &Ctx, i: SendInput, commit: bool) -> Result<Value, CommandError> {
        let registry = &self.0.registry;
        let Some(r) = registry
            .receptor(&i.type_)
            .filter(|r| r.direction == Direction::Out)
        else {
            return Err(bad(
                "/type",
                "envelope.unknown_type",
                "no such outbound type",
            ));
        };
        let Some(channel) = registry
            .channel(&i.channel)
            .filter(|c| r.allowed_channels.is_empty() || r.allowed_channels.contains(&c.id))
        else {
            return Err(bad(
                "/channel",
                "envelope.channel_not_allowed",
                "this type does not leave by this channel",
            ));
        };
        if i.body.len() > r.max_inline_bytes {
            return Err(bad("/body", "envelope.too_large", "too long for this type"));
        }
        let mut tx = self
            .0
            .pool
            .begin_with("BEGIN IMMEDIATE")
            .await
            .map_err(db)?;
        let mut sources = Vec::new();
        for (pointer, id) in [("/reply_to", &i.reply_to), ("/caused_by", &i.caused_by)] {
            if let Some(id) = id {
                sources.push(policy_of(&source_in(&mut tx, pointer, id).await?));
            }
        }
        let now = ctx.clock.now();
        let own = Policy {
            sensitivity: r.default_sensitivity,
            retention_until: (r.retention_days > 0)
                .then(|| now + chrono::Duration::days(i64::from(r.retention_days))),
            visibility: Visibility::Staff,
            consent: None,
        };
        let policy = if sources.is_empty() {
            own
        } else {
            inherit(own, &sources)
        };
        if policy.sensitivity.rank() > channel.carries.rank() {
            return Err(bad(
                "/channel",
                "envelope.too_private_for_channel",
                "what this answers is too private to leave by this channel",
            ));
        }
        let (principal_kind, trust) = match ctx.actor.kind {
            ActorKind::Human => (PrincipalKind::Person, Trust::Internal),
            ActorKind::System => (PrincipalKind::System, Trust::Internal),
            ActorKind::Agent => (PrincipalKind::AgentRun, Trust::Agent),
            ActorKind::Visitor => (PrincipalKind::Channel, Trust::External),
        };
        let inline = json!({"body": i.body});
        if let Err(why) = (r.validate)(&inline) {
            return Err(bad("/body", "envelope.invalid_payload", why));
        }
        let envelope = Envelope {
            id: ctx.ids.new_id(),
            direction: Direction::Out,
            type_: i.type_,
            type_version: r.version,
            source: i.channel,
            dedupe_key: None,
            principal_kind,
            principal_id: ctx.actor.sub.clone(),
            occurred_at: now,
            received_at: now,
            subject: Some(i.recipient),
            trust,
            sensitivity: policy.sensitivity,
            retention_until: policy.retention_until,
            visibility: policy.visibility,
            consent_ref: policy.consent,
            licence: None,
            payload_kind: PayloadKind::Inline,
            content_hash: Some(canonical_hash(&inline)),
            size: Some(i.body.len() as i64),
            inline: Some(inline),
            blob_id: None,
            mime: None,
            caused_by: i.caused_by,
            run_id: None,
            state: State::Admitted,
        };
        sqlite::insert_in(&mut tx, &envelope).await?;
        if let Some(to) = &i.reply_to {
            sqlite::link_in(&mut tx, &envelope.id, to, Relation::ReplyTo, now).await?;
        }
        if let Some(to) = &envelope.caused_by {
            sqlite::link_in(&mut tx, &envelope.id, to, Relation::DerivedFrom, now).await?;
        }
        let recipient = envelope.subject.as_deref().unwrap_or_default();
        let outbox_id = outbox::enqueue_for(
            &mut tx,
            ctx,
            &envelope.source,
            recipient,
            &i.body,
            Some(&envelope.id),
        )
        .await
        .map_err(
            |e| match e.to_string().starts_with("unknown outbox channel") {
                true => bad(
                    "/channel",
                    "envelope.channel_not_allowed",
                    "nothing delivers it",
                ),
                false => CommandError::Other(e),
            },
        )?;
        log(&mut tx, ctx, Self::NAME, "envelope.queued", &envelope).await?;
        if commit {
            tx.commit().await.map_err(db)?;
        }
        Ok(
            json!({"id": envelope.id, "outbox_id": outbox_id, "state": "admitted",
                  "channel": envelope.source, "sensitivity": envelope.sensitivity.as_str()}),
        )
    }
}
