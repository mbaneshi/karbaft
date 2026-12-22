//! What a processor derives from an envelope. It is stored as `proposed`
//! under the envelope's own labels and becomes live only when a person
//! accepts it through the one approval store (ADR 0037).

use super::{Envelopes, bad, db, sqlite, types::*};
use crate::auth::ActorKind;
use crate::command::FieldErrors;
use crate::command::{Autonomy, Command, CommandError};
use crate::ctx::Ctx;
use crate::eventlog::{self, NewEvent};
use crate::proposal::{
    NewProposal, ProposalError, Proposals, Provenance, Submitted, Why, canonical_hash,
};
use async_trait::async_trait;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::SqliteConnection;

pub struct NewArtifact {
    pub envelope_id: String,
    pub kind: ArtifactKind,
    pub processor: String,
    pub processor_version: String,
    pub model: Option<String>,
    pub language: Option<String>,
    /// 0 to 1.
    pub confidence: f64,
    pub content: Value,
}

async fn log(
    conn: &mut SqliteConnection,
    ctx: &Ctx,
    event: &str,
    a: &Artifact,
    status: ArtifactStatus,
) -> Result<(), CommandError> {
    let after = json!({"kind": a.kind.as_str(), "processor": a.processor,
                       "status": status.as_str()});
    let new = NewEvent {
        entity_type: "envelope_artifact",
        entity_id: &a.id,
        event,
        before: None,
        after: Some(after),
        changed: None,
    };
    eventlog::append(conn, ctx, Some(AcceptArtifact::NAME), new).await?;
    Ok(())
}

impl Envelopes {
    /// Stores what a processor derived, as `proposed`, and asks for its
    /// acceptance. Its sensitivity and retention are the envelope's. Returns
    /// the artifact's id and what became of the ask: a proposal in the
    /// inbox, or, for a person who may accept, the acceptance itself.
    pub async fn propose_artifact(
        &self,
        ctx: &Ctx,
        proposals: &Proposals,
        new: NewArtifact,
    ) -> Result<(String, Submitted), CommandError> {
        if !(0.0..=1.0).contains(&new.confidence) {
            return Err(bad("/confidence", "envelope.invalid_confidence", "0 to 1"));
        }
        if !ctx.actor.can("envelope:derive") {
            return Err(CommandError::Forbidden {
                reason: "this actor may not derive from an envelope".into(),
            });
        }
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await.map_err(db)?;
        let envelope = sqlite::get_in(&mut tx, &new.envelope_id)
            .await?
            .filter(|e| !matches!(e.state, State::Quarantined | State::Tombstoned))
            .ok_or_else(|| CommandError::NotFound("envelope".into()))?;
        let hash = canonical_hash(
            &json!({"kind": new.kind.as_str(), "processor": new.processor,
            "version": new.processor_version, "content": new.content}),
        );
        let artifact = Artifact {
            id: ctx.ids.new_id(),
            envelope_id: envelope.id,
            kind: new.kind,
            processor: new.processor,
            processor_version: new.processor_version,
            model: new.model,
            language: new.language,
            confidence: new.confidence,
            content: Some(new.content),
            content_hash: hash,
            sensitivity: envelope.sensitivity,
            retention_until: envelope.retention_until,
            status: ArtifactStatus::Proposed,
        };
        sqlite::insert_artifact_in(&mut tx, &artifact, &ctx.actor.sub, ctx.clock.now()).await?;
        log(
            &mut tx,
            ctx,
            "envelope.artifact_proposed",
            &artifact,
            ArtifactStatus::Proposed,
        )
        .await?;
        tx.commit().await.map_err(db)?;
        let input = json!({"artifact_id": artifact.id, "hash": artifact.content_hash});
        let summary = format!("{} · {}", artifact.kind.as_str(), artifact.processor);
        // A person who may accept accepts by proposing; anyone else's ask
        // waits in the inbox.
        let asked = if ctx.actor.kind == ActorKind::Human {
            let why = Why {
                origin: "envelope",
                key: &artifact.id,
                summary: &summary,
                provenance: Provenance::Untrusted,
            };
            proposals
                .submit(ctx, AcceptArtifact::NAME, input, why)
                .await
        } else {
            let new = NewProposal {
                origin: "envelope",
                key: &artifact.id,
                command: AcceptArtifact::NAME,
                input: &input,
                summary: &summary,
                provenance: Provenance::Untrusted,
                effect_key: None,
                ttl: None,
            };
            match proposals.propose(ctx, new).await {
                Ok(id) => Ok(Submitted::Proposed(id)),
                Err(e) if e.downcast_ref::<ProposalError>().is_some() => Err(
                    CommandError::Invalid(FieldErrors::root("approval.queue_full", e.to_string())),
                ),
                Err(e) => Err(e.into()),
            }
        };
        let submitted = match asked {
            Ok(s) => s,
            // Nobody was asked, so the artifact does not stay waiting.
            Err(e) => {
                let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await.map_err(db)?;
                sqlite::reject_in(&mut tx, &artifact.id).await?;
                log(
                    &mut tx,
                    ctx,
                    "envelope.artifact_rejected",
                    &artifact,
                    ArtifactStatus::Rejected,
                )
                .await?;
                tx.commit().await.map_err(db)?;
                return Err(e);
            }
        };
        Ok((artifact.id, submitted))
    }
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AcceptInput {
    pub artifact_id: String,
    /// The hash of the content the person saw.
    pub hash: String,
}

pub(super) struct AcceptArtifact(pub Envelopes);

/// The proposed artifact this input names, unchanged since it was shown.
async fn proposed(
    conn: &mut SqliteConnection,
    ctx: &Ctx,
    i: &AcceptInput,
) -> Result<Artifact, CommandError> {
    let gone = || CommandError::NotFound("artifact".into());
    let a = sqlite::artifact_in(conn, &i.artifact_id, ctx.clock.now())
        .await?
        .ok_or_else(gone)?;
    // Its envelope was deleted: there is nothing left to accept.
    sqlite::get_in(conn, &a.envelope_id)
        .await?
        .filter(|e| !matches!(e.state, State::Quarantined | State::Tombstoned))
        .ok_or_else(gone)?;
    if a.content_hash != i.hash {
        return Err(bad(
            "/hash",
            "envelope.artifact_changed",
            "not the content shown",
        ));
    }
    if a.status != ArtifactStatus::Proposed {
        return Err(bad(
            "/artifact_id",
            "envelope.artifact_decided",
            "already decided",
        ));
    }
    Ok(a)
}

#[async_trait]
impl Command for AcceptArtifact {
    const NAME: &'static str = "envelope.accept_artifact";
    const DESCRIPTION: &'static str = "Accept what a processor derived from an envelope (a transcript, extracted fields, a summary), replacing the one accepted before.";
    const PERMISSION: &'static str = "envelope:accept";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = AcceptInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, i: AcceptInput) -> Result<Value, CommandError> {
        if ctx.actor.kind != ActorKind::Human {
            return Err(CommandError::Forbidden {
                reason: "only a person accepts an artifact".into(),
            });
        }
        let mut tx = self
            .0
            .pool
            .begin_with("BEGIN IMMEDIATE")
            .await
            .map_err(db)?;
        let a = proposed(&mut tx, ctx, &i).await?;
        let superseded = sqlite::accept_in(&mut tx, &a).await?;
        sqlite::set_state_in(&mut tx, &a.envelope_id, State::Admitted, State::Understood).await?;
        log(
            &mut tx,
            ctx,
            "envelope.artifact_accepted",
            &a,
            ArtifactStatus::Accepted,
        )
        .await?;
        tx.commit().await.map_err(db)?;
        Ok(json!({"id": a.id, "status": "accepted", "superseded": superseded}))
    }

    async fn dry_run(&self, ctx: &Ctx, i: AcceptInput) -> Result<Option<Value>, CommandError> {
        let mut conn = self.0.pool.acquire().await.map_err(db)?;
        let a = proposed(&mut conn, ctx, &i).await?;
        Ok(Some(json!({"before": Value::Null, "after": {
            "kind": a.kind.as_str(), "processor": a.processor,
            "processor_version": a.processor_version, "model": a.model,
            "language": a.language, "confidence": a.confidence, "content": a.content}})))
    }
}
