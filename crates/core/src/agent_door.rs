//! The agent's door: what an agent that acts for a person is offered, how its
//! change is filed, and where that change stands. Both doors for keys, MCP and
//! the engine by code, stand behind it.
//!
//! A change of some fields: `<type>.update` asks the record whole. Through this
//! door the caller sends the id, the version it saw and only the fields to
//! change; the rest comes from the stored record, when the change is filed.
//!
//! **Guarantees.** A caller sends only fields it may read, and gets back no
//! stored value: the answer names the fields that were kept, and a refusal
//! says nothing about their content. A record changed since the caller saw it
//! is a conflict, at filing and again at accepting.
//!
//! A record type with no field marked for agents has nothing to hide from a
//! write (the caller could not send any of it otherwise), so all its fields
//! may be sent.
//!
//! A change names only rows the caller may see: for one that reads published
//! records only, any other row answers as one that does not exist.

use crate::{
    address::{KeyHolder, Refuse, Request},
    auth::{Actor, ActorKind},
    command::{CommandError, Commands, FieldErrors},
    command_tools::{OUR_NOTES, parameters, tool_name},
    ctx::Ctx,
    entity::{EntityDef, EntityStore, partial},
    module::ModuleRegistry,
    proposal::{ProposalStatus, Proposals, Provenance, Submitted, Why, content_hash},
};
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, SqlitePool};
use std::{collections::BTreeSet, sync::Arc};

/// How many changes of one origin may wait for the owner at once.
pub const MAX_PENDING: u32 = 20;

/// Of those, how many one share may hold: under the origin's cap, so one
/// caller does not fill it alone.
const PER_SHARE: i64 = MAX_PENDING as i64 / 2;

/// One filing that counts a share at a time, so that two calls at the same
/// moment cannot both take the last place.
static FILING: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// The door, over the site's own registry and store.
pub struct AgentDoor<'a> {
    pub commands: &'a Commands,
    pub modules: &'a ModuleRegistry,
    pub entities: &'a EntityStore,
    pub proposals: &'a Proposals,
    pub pool: &'a SqlitePool,
}

/// One command the door offers.
pub struct Offered {
    pub command: String,
    /// The command's name as an agent's tool.
    pub tool: String,
    pub about: String,
    /// The plural name of the record type it is about; `None` for a command
    /// asked for by name.
    pub of: Option<String>,
    /// The input it takes through this door.
    pub takes: Value,
    /// Whether a call waits for the owner.
    pub waits: bool,
}

impl Offered {
    /// The input as a tool's parameters.
    pub fn parameters(&self) -> Value {
        parameters(&self.takes)
    }
}

/// What [`AgentDoor::submit`] is asked to file.
pub struct Ask<'a> {
    pub command: &'a str,
    pub input: &'a Value,
    pub why: Why<'a>,
    /// The record types the caller is limited to; `None` for no limit.
    pub types: Option<&'a [String]>,
    /// Commands offered to the caller beside the record ones.
    pub also: &'a [&'a str],
    /// Judge the call as if every row that is not published were not there.
    pub published_only: bool,
    /// The caller whose own share of the waiting is limited: `why.key` begins
    /// with it and a colon. `None`: only the origin's cap.
    pub share: Option<&'a str>,
}

/// Why nothing was filed.
pub enum Refused {
    /// The door does not offer this caller the command.
    NotOffered,
    /// A caller that sees published records only asked a read for others.
    OthersAsked,
    /// The caller's share of the waiting is full.
    ShareFull,
    /// The share could not be counted.
    Uncounted(sqlx::Error),
    Command(CommandError),
}

/// Holds a record read by a caller that sees published records only to those;
/// `false`: it asked for others. An agent carries its person's right to edit,
/// which would show it every row.
pub fn held_to_published(command: &str, input: &mut Value) -> bool {
    if !(command.ends_with(".read") || command.ends_with(".find")) {
        return true;
    }
    if input.get("rows").is_some_and(|r| r != "public") {
        return false;
    }
    input["rows"] = json!("public");
    true
}

impl AgentDoor<'_> {
    /// The commands offered to `agent`: what records opted in to, of those
    /// only what the agent's person may run, and of those only the record
    /// types named in `types` (`None` for no limit). Without `unpublished`, a
    /// type with no public rule has no read at all. `also` names commands that
    /// are offered beside the record ones, to the same person.
    pub fn offered(
        &self,
        agent: &Actor,
        types: Option<&[String]>,
        unpublished: bool,
        also: &[&str],
    ) -> Vec<Offered> {
        let within = |type_: &str| types.is_none_or(|t| t.iter().any(|x| x == type_));
        let mut names = BTreeSet::new();
        let mut labels = std::collections::BTreeMap::new();
        for def in self.modules.agent_readable() {
            if within(&def.type_) && (unpublished || def.public.is_some()) {
                names.insert(format!("{}.read", def.type_));
                names.insert(format!("{}.find", def.type_));
                labels.insert(def.type_.clone(), def.label_plural.clone());
            }
        }
        for def in self.modules.agent_proposed() {
            if within(&def.type_) {
                names.insert(format!("{}.create", def.type_));
                names.insert(format!("{}.update", def.type_));
                labels.insert(def.type_.clone(), def.label_plural.clone());
            }
        }
        let mut list = self.commands.list_for(agent);
        let listed = list.as_array_mut().map(std::mem::take).unwrap_or_default();
        listed
            .into_iter()
            .filter_map(|mut c| {
                let command = c["name"].as_str()?.to_owned();
                let of = if names.contains(&command) {
                    let (type_, _) = command.split_once('.')?;
                    Some(labels.get(type_)?.clone())
                } else if also.contains(&command.as_str()) {
                    None
                } else {
                    return None;
                };
                let mut takes = self.takes(&command, c["input_schema"].take());
                // Which rows to read is not such a caller's to choose.
                if !unpublished && let Some(props) = takes["properties"].as_object_mut() {
                    props.remove("rows");
                }
                Some(Offered {
                    tool: tool_name(&command),
                    about: c["description"].as_str().unwrap_or_default().to_owned(),
                    waits: c["autonomy"] != "auto",
                    command,
                    of,
                    takes,
                })
            })
            .collect()
    }

    /// Files a call: the change is completed from the stored record and goes
    /// through [`Proposals::submit`]. Only an agent's call is filed, since a
    /// anyone else's change would run at once; only a command
    /// [`AgentDoor::offered`] to it; and with `published_only` a read is held
    /// to published rows whether or not the caller saw to it.
    pub async fn submit(&self, ctx: &Ctx, ask: Ask<'_>) -> Result<Submitted, Refused> {
        if ctx.actor.kind != ActorKind::Agent {
            return Err(Refused::NotOffered);
        }
        let unpublished = !ask.published_only;
        if !self
            .offered(&ctx.actor, ask.types, unpublished, ask.also)
            .iter()
            .any(|o| o.command == ask.command)
        {
            return Err(Refused::NotOffered);
        }
        let mut held = ask.input.clone();
        if ask.published_only && !held_to_published(ask.command, &mut held) {
            return Err(Refused::OthersAsked);
        }
        let _filing = match ask.share {
            Some(share) => {
                let held = FILING.lock().await;
                match self.has_room(ctx, &ask.why, share).await {
                    Ok(true) => Some(held),
                    Ok(false) => return Err(Refused::ShareFull),
                    Err(e) => return Err(Refused::Uncounted(e)),
                }
            }
            None => None,
        };
        self.file(ctx, held, ask).await.map_err(Refused::Command)
    }

    /// Where a proposal stands, and the id of what it made once accepted.
    pub async fn state(&self, id: &str) -> anyhow::Result<(ProposalStatus, Option<String>)> {
        let status = self.proposals.status(id).await?;
        let made = if matches!(status, ProposalStatus::Approved) {
            let result = self.proposals.result(id).await?;
            result.and_then(|r| r["id"].as_str().map(str::to_owned))
        } else {
            None
        };
        Ok((status, made))
    }

    /// The fields of the record that `input` left to the store: names only.
    pub fn kept(&self, command: &str, input: &Value) -> Option<Vec<String>> {
        let def = self.target(command)?;
        let sent = input["data"].as_object()?;
        let fields = def.schema["properties"].as_object()?;
        Some(
            fields
                .keys()
                .filter(|f| !sent.contains_key(*f) && !partial::may_send(&def, f))
                .cloned()
                .collect(),
        )
    }

    /// Whether this share may file another change. The same change, still
    /// waiting, is not another one.
    async fn has_room(&self, ctx: &Ctx, why: &Why<'_>, share: &str) -> Result<bool, sqlx::Error> {
        let prefix = format!("{share}:");
        let waiting: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM proposal WHERE origin = ? AND status = 'pending' \
             AND expires_at > ? AND substr(key, 1, ?) = ? AND key <> ?",
        )
        .bind(why.origin)
        .bind(
            ctx.clock
                .now()
                .to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
        )
        .bind(i64::try_from(prefix.len()).unwrap_or(i64::MAX))
        .bind(&prefix)
        .bind(why.key)
        .fetch_one(self.pool)
        .await?;
        Ok(waiting < PER_SHARE)
    }

    async fn file(
        &self,
        ctx: &Ctx,
        mut input: Value,
        ask: Ask<'_>,
    ) -> Result<Submitted, CommandError> {
        let Ask {
            command,
            input: sent,
            why,
            published_only,
            ..
        } = ask;
        let swaps = if published_only {
            self.hide(command, &mut input).await?
        } else {
            Vec::new()
        };
        let whole = match self.target(command) {
            Some(def) => partial::fill(self.entities, &def, input).await,
            None => Ok(input),
        };
        let done = match whole {
            Ok(whole) => self
                .proposals
                .submit(ctx, command, whole, why)
                .await
                // A refusal of an update says nothing about stored values.
                .map_err(|e| match self.target(command) {
                    Some(_) => partial::guard(sent, e),
                    None => e,
                }),
            Err(e) => Err(e),
        };
        done.map_err(|e| unhide(e, &swaps))
    }

    /// The record type of an update the door offers.
    fn target(&self, command: &str) -> Option<Arc<EntityDef>> {
        let type_ = command.strip_suffix(".update")?;
        self.modules
            .agent_proposed()
            .into_iter()
            .find(|d| d.type_ == type_)
    }

    /// What the door says `command` takes: for an update, any of the fields
    /// the caller may send, none of them required.
    fn takes(&self, command: &str, schema: Value) -> Value {
        let mut schema = match self.target(command) {
            Some(def) => partial::schema(&def, schema),
            None => schema,
        };
        without_our_notes(&mut schema);
        schema
    }

    /// Puts an id that no row has where a create or an update names a row
    /// that no visitor sees, so that whatever judges the call next answers
    /// exactly as for a missing row. Returns (stand-in, the id sent).
    async fn hide(
        &self,
        command: &str,
        input: &mut Value,
    ) -> Result<Vec<(String, String)>, CommandError> {
        let mut swaps = Vec::new();
        let Some((type_, verb @ ("create" | "update"))) = command.split_once('.') else {
            return Ok(swaps);
        };
        let Some(def) = self.modules.entity(type_) else {
            return Ok(swaps);
        };
        let mut named = Vec::new();
        if verb == "update" {
            named.push(("/id".to_owned(), def.clone()));
        }
        for r in &def.refs {
            if let Some(target) = self.modules.entity(&r.target) {
                named.push((format!("/data/{}", r.field), target));
            }
        }
        for (at, def) in named {
            let Some(slot) = input.pointer_mut(&at) else {
                continue;
            };
            let Some(id) = slot.as_str().map(str::to_owned) else {
                continue;
            };
            if self.hidden(&def, &id).await? {
                let stand_in = format!("00000000-0000-0000-0000-{:012}", swaps.len());
                *slot = stand_in.clone().into();
                swaps.push((stand_in, id));
            }
        }
        Ok(swaps)
    }

    /// Whether the row is there and the type's public rule hides it; with no
    /// rule no row is public.
    async fn hidden(&self, def: &EntityDef, id: &str) -> Result<bool, CommandError> {
        let public = def
            .public_condition(&def.table)
            .unwrap_or_else(|| "0".to_owned());
        let sql = format!(
            "SELECT EXISTS(SELECT 1 FROM {} WHERE id = ? AND NOT ({public}))",
            def.table
        );
        Ok(sqlx::query_scalar(AssertSqlSafe(sql))
            .bind(id)
            .fetch_one(self.pool)
            .await
            .map_err(anyhow::Error::from)?)
    }
}

/// Our own notes on a schema: no key sees them.
fn without_our_notes(schema: &mut Value) {
    match schema {
        Value::Object(map) => {
            map.retain(|key, _| !OUR_NOTES.iter().any(|note| note == key));
            map.values_mut().for_each(without_our_notes);
        }
        Value::Array(items) => items.iter_mut().for_each(without_our_notes),
        _ => {}
    }
}

/// A refusal quotes the id that was sent, not its stand-in.
fn unhide(e: CommandError, swaps: &[(String, String)]) -> CommandError {
    let CommandError::Invalid(errors) = e else {
        return e;
    };
    let mut told = FieldErrors::default();
    for (pointer, message) in errors.iter() {
        let message = swaps.iter().fold(message.clone(), |m, (stand_in, sent)| {
            m.replace(&format!("{stand_in:?}"), &format!("{sent:?}"))
        });
        let code = errors.codes.get(pointer).cloned().unwrap_or_default();
        told.insert(pointer.clone(), code, message);
    }
    CommandError::Invalid(told)
}

/// What the site hands a request so that it can offer and file.
#[derive(Clone)]
pub struct AgentHouse {
    pub commands: Arc<Commands>,
    pub modules: Arc<ModuleRegistry>,
    pub entities: EntityStore,
    pub proposals: Proposals,
    pub pool: SqlitePool,
}

impl AgentHouse {
    fn door(&self) -> AgentDoor<'_> {
        AgentDoor {
            commands: &self.commands,
            modules: &self.modules,
            entities: &self.entities,
            proposals: &self.proposals,
            pool: &self.pool,
        }
    }
}

/// The agent's door for one request. What the caller may reach is the key's,
/// set by the kernel: a module passes no types, no rights and no rows.
pub struct RequestAgent<'a> {
    house: &'a AgentHouse,
    ctx: &'a Ctx,
    holder: Option<&'a KeyHolder>,
}

impl RequestAgent<'_> {
    fn published_only(&self) -> bool {
        self.holder.is_some_and(|h| !h.unpublished)
    }

    fn types(&self) -> Option<&[String]> {
        self.holder.and_then(|h| h.types.as_deref())
    }

    /// What the caller is offered as an agent. A signed-in person, who has no
    /// key, is told what their own agent would be offered at most.
    pub fn offered(&self) -> Vec<Offered> {
        let agent = match self.ctx.actor.kind {
            ActorKind::Agent => self.ctx.actor.clone(),
            _ => Actor::agent_for(&self.ctx.actor),
        };
        let (also, door) = (self.also(), self.house.door());
        let mut list = door.offered(&agent, self.types(), !self.published_only(), &also);
        list.retain(|o| self.given(&o.command));
        list
    }

    /// What a key of the signed-in person could be given: the offer with
    /// `also`, over published rows only or over all. A caller with a key is
    /// told nothing here.
    pub fn offered_to_a_key(&self, also: &[&str], unpublished: bool) -> Vec<Offered> {
        if self.holder.is_some() {
            return Vec::new();
        }
        let agent = Actor::agent_for(&self.ctx.actor);
        self.house.door().offered(&agent, None, unpublished, also)
    }

    fn also(&self) -> Vec<&str> {
        let also = self.holder.map(|h| h.also.iter());
        also.into_iter().flatten().map(String::as_str).collect()
    }

    fn given(&self, command: &str) -> bool {
        let only = self.holder.and_then(|h| h.commands.as_ref());
        only.is_none_or(|c| c.iter().any(|x| x == command))
    }

    /// Holds `input` to what the key may see; `false`: it asked for more.
    pub fn held(&self, command: &str, input: &mut Value) -> bool {
        !self.published_only() || held_to_published(command, input)
    }

    /// Files a call of a caller with a key. The same call of the same key,
    /// while its proposal waits, files nothing new.
    pub async fn submit(
        &self,
        command: &str,
        input: &Value,
        origin: &str,
        summary: &str,
    ) -> Result<Submitted, Refused> {
        let Some(holder) = self.holder.filter(|_| self.given(command)) else {
            return Err(Refused::NotOffered);
        };
        let mut held = input.clone();
        if !self.held(command, &mut held) {
            return Err(Refused::OthersAsked);
        }
        let key = format!("{}:{}", holder.id, content_hash(command, &held));
        // Only a change that would wait is held to the key's share.
        let waits = self
            .offered()
            .iter()
            .any(|o| o.command == command && o.waits);
        let why = Why {
            origin,
            key: &key,
            summary,
            provenance: Provenance::Untrusted,
        };
        let ask = Ask {
            command,
            input: &held,
            why,
            types: self.types(),
            also: &self.also(),
            published_only: self.published_only(),
            share: (holder.share && waits).then_some(holder.id.as_str()),
        };
        self.house.door().submit(self.ctx, ask).await
    }

    /// What tells one call from another: the command and its input, hashed.
    pub fn digest(&self, command: &str, input: &Value) -> String {
        content_hash(command, input)
    }

    /// Where a proposal of this key stands (`pending`, `approved`, `rejected`
    /// or `expired`) and the id of what it made; `None`: it is not this key's.
    pub async fn state(&self, id: &str) -> anyhow::Result<Option<(&'static str, Option<String>)>> {
        let Some(holder) = self.holder else {
            return Ok(None);
        };
        let filed = self.house.proposals.key_of(id).await?;
        let own = format!("{}:", holder.id);
        if !filed.is_some_and(|k| k.starts_with(&own)) {
            return Ok(None);
        }
        let (status, made) = self.house.door().state(id).await?;
        let word = match status {
            ProposalStatus::Pending => "pending",
            ProposalStatus::Approved => "approved",
            ProposalStatus::Rejected => "rejected",
            ProposalStatus::Expired => "expired",
        };
        Ok(Some((word, made)))
    }

    /// The fields a filed change leaves as they are.
    pub fn kept(&self, command: &str, input: &Value) -> Option<Vec<String>> {
        self.house.door().kept(command, input)
    }
}

impl Request {
    /// The agent's door, as this caller has it.
    pub fn agent(&self) -> Result<RequestAgent<'_>, Refuse> {
        let (house, ctx, holder) = self.parts();
        let house = house.and_then(|h| h.downcast_ref::<AgentHouse>());
        let house = house.ok_or_else(|| Refuse::Failed("no agent's door here".into()))?;
        Ok(RequestAgent { house, ctx, holder })
    }

    pub(crate) fn house(&self) -> Result<&AgentHouse, Refuse> {
        let (house, _, _) = self.parts();
        let house = house.and_then(|h| h.downcast_ref::<AgentHouse>());
        house.ok_or_else(|| Refuse::Failed("no house here".into()))
    }
}

/// The modules' dashboard reads (`NamedRead::screen`), as this person has them.
impl Request {
    /// Each read's name and how each field of it is shown.
    pub fn screens(&self) -> Result<Vec<(&'static str, Value)>, Refuse> {
        let reads = self.house()?.modules.screen_reads().screens();
        Ok(reads.into_iter().map(|s| (s.name, s.parts)).collect())
    }

    /// One read, `wheres` narrowing it. Asked in this order: the name, the
    /// module on or still open to read, the person's right, that a read for
    /// people is asked by one, then that each filter is the read's. `None` for a name with no such read.
    pub async fn screen(
        &self,
        name: &str,
        wheres: &std::collections::BTreeMap<String, String>,
    ) -> Result<Option<Value>, Refuse> {
        let house = self.house()?;
        let (_, ctx, _) = self.parts();
        let reads = house.modules.screen_reads();
        let Some(screen) = reads.screens().into_iter().find(|s| s.name == name) else {
            return Ok(None);
        };
        let owner = screen.owner.as_str();
        if !house.modules.is_enabled(owner) && !house.modules.open_to_read(owner) {
            return Err(CommandError::ModuleDisabled.into());
        }
        if !house.commands.may(&ctx.actor, screen.right) {
            let reason = format!("{name} needs {}", screen.right);
            return Err(CommandError::Forbidden { reason }.into());
        }
        if reads.people_only(name) && ctx.actor.kind != ActorKind::Human {
            let reason = format!("{name} is for people only");
            return Err(CommandError::Forbidden { reason }.into());
        }
        let declared = |k: &&String| screen.filters.contains(&k.as_str());
        if let Some(k) = wheres.keys().find(|k| !declared(k)) {
            let mut errors = crate::command::FieldErrors::default();
            let why = "a filter of the read".to_owned();
            errors.insert(k.clone(), "bind.where".to_owned(), why);
            return Err(CommandError::Invalid(errors).into());
        }
        let narrow = serde_json::json!(wheres);
        let load = reads.load_screen_as(ctx, self.readers(), name, narrow);
        Ok(Some(load.await?))
    }
}
