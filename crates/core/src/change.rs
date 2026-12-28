//! A change of some fields of a record, proposed by an agent for a person.
//!
//! **Guarantees.** Only an agent that acts for a person files here; who that
//! is comes from the caller's actor, never from an argument. It only files: a
//! command that would run is refused. The right is the command's own, of the
//! agent and of the person, when filed, and the approver's when accepted. A
//! caller sends only fields it may read, gets no stored value back, and a
//! record changed since it was seen is a conflict.

use crate::auth::{self, Actor, ActorKind};
use crate::command::CommandError;
use crate::ctx::Ctx;
use crate::entity::{EntityDef, EntityStore, partial};
use crate::proposal::{Proposals, Submitted, Why};
use serde_json::Value;
use std::sync::Arc;

/// The door: proposals, the records and the types agents may propose to.
pub struct Changes {
    proposals: Proposals,
    store: EntityStore,
    types: Vec<Arc<EntityDef>>,
}

fn refused(reason: &str) -> CommandError {
    CommandError::Forbidden {
        reason: reason.to_owned(),
    }
}

impl Changes {
    pub fn new(proposals: Proposals, store: EntityStore, types: Vec<Arc<EntityDef>>) -> Changes {
        Changes {
            proposals,
            store,
            types,
        }
    }

    fn def(&self, command: &str) -> Option<&EntityDef> {
        let type_ = command.strip_suffix(".update")?;
        let def = self.types.iter().find(|d| d.type_ == type_)?;
        Some(def)
    }

    /// Whether `command` is a change that is proposed here.
    pub fn takes(&self, command: &str) -> bool {
        self.def(command).is_some()
    }

    /// What `command` takes here: any of the fields the caller may send,
    /// none of them required. Another command's schema comes back as it was.
    pub fn schema(&self, command: &str, schema: Value) -> Value {
        match self.def(command) {
            Some(def) => partial::schema(def, schema),
            None => schema,
        }
    }

    /// The fields of the record that `sent` leaves to the store: names only.
    pub fn kept(&self, command: &str, sent: &Value) -> Option<Vec<String>> {
        let def = self.def(command)?;
        let data = sent["data"].as_object()?;
        let fields = def.schema["properties"].as_object()?;
        Some(
            fields
                .keys()
                .filter(|f| !data.contains_key(*f) && !partial::may_send(def, f))
                .cloned()
                .collect(),
        )
    }

    /// Files a proposal to run `command` with `sent` (id, version seen, the
    /// fields to change), completed from the stored record. The answer is the
    /// waiting proposal's id.
    pub async fn propose(
        &self,
        ctx: &Ctx,
        command: &str,
        sent: &Value,
        why: Why<'_>,
    ) -> Result<String, CommandError> {
        let person = self.person(&ctx.actor).await?;
        let def = self
            .def(command)
            .ok_or_else(|| CommandError::NotFound(command.to_owned()))?;
        let whole = partial::fill(&self.store, def, sent.clone()).await?;
        let registry = self.proposals.registry()?;
        let theirs = Ctx {
            actor: Actor::agent_for(&person),
            ..ctx.clone()
        };
        for who in [ctx, &theirs] {
            match registry.authorize(who, command) {
                Err(CommandError::NeedsApproval) => {}
                Err(e) => return Err(e),
                Ok(_) => return Err(refused("a command that runs is not proposed")),
            }
        }
        match self.proposals.submit(ctx, command, whole, why).await {
            Ok(Submitted::Proposed(id)) => Ok(id),
            Ok(Submitted::Ran(_)) => Err(refused("a command that runs is not proposed")),
            Err(e) => Err(partial::guard(sent, e)),
        }
    }

    /// The person the agent `actor` acts for, as they are now.
    async fn person(&self, actor: &Actor) -> Result<Actor, CommandError> {
        let id = match actor.kind {
            ActorKind::Agent => actor.sub.strip_prefix("agent:"),
            _ => None,
        };
        let person = match id {
            Some(id) => auth::user_by_id(&self.proposals.pool, id).await?,
            None => None,
        };
        person
            .filter(|p| p.kind == ActorKind::Human)
            .map(|p| Actor {
                sub: p.sub,
                username: p.username,
                perms: p.perms,
                kind: p.kind,
            })
            .ok_or_else(|| refused("only an agent acting for a person proposes here"))
    }
}
