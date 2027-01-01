//! The generated `<type>.create|update|delete` commands, plus `<type>.intake`
//! for intake entities. The three writes offer a dry run
//! (`{"before": .., "after": ..}`); intake and erase offer none. `before`
//! is the stored row and is shown only to a caller who may read the type.

use super::{EntityDef, EntityStore};
use crate::command::{Autonomy, Caller, CommandError, ErasedCommand, FieldErrors};
use crate::ctx::Ctx;
use crate::customer::Customer;
use async_trait::async_trait;
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::Arc;

#[derive(Clone, Copy)]
enum Op {
    Create,
    Update,
    Delete,
    /// Public create: only the entity's intake fields are kept.
    Intake,
    /// Erasure on request (H0-4): only for entities with a retention rule,
    /// i.e. personal data. No version check, no values logged.
    Erase,
    Settle,
}

struct CrudCommand {
    def: Arc<EntityDef>,
    store: EntityStore,
    op: Op,
    name: String,
    permission: String,
    description: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SettleIn {
    id: String,
    #[serde(default)]
    keep: Option<super::Side>,
    #[serde(default)]
    version: Option<i64>,
}

#[derive(Deserialize)]
struct CreateIn {
    data: Value,
}
#[derive(Deserialize)]
struct UpdateIn {
    id: String,
    data: Value,
    version: i64,
}
#[derive(Deserialize)]
struct EraseIn {
    id: String,
}

#[derive(Deserialize)]
struct DeleteIn {
    id: String,
    version: i64,
}

fn parse<T: serde::de::DeserializeOwned>(input: Value) -> Result<T, CommandError> {
    serde_json::from_value(input).map_err(|e| {
        CommandError::Invalid(FieldErrors::root(
            "invalid",
            format!("input does not match the command's schema: {e}"),
        ))
    })
}

/// Keeps only `fields` of an object; anything else is left for validation to reject.
fn keep_fields(data: Value, fields: &[String]) -> Value {
    match data {
        Value::Object(mut o) => {
            o.retain(|k, _| fields.iter().any(|f| f == k));
            Value::Object(o)
        }
        other => other,
    }
}

/// `{ properties: { data: <entity schema> } }` with the entity's `$defs`
/// hoisted to the root so `#/$defs/...` references keep resolving.
fn input_schema(def: &EntityDef, with_id: bool, with_version: bool, with_data: bool) -> Value {
    let mut properties = serde_json::Map::new();
    let mut required = vec![];
    let mut defs = None;
    if with_id {
        properties.insert("id".into(), json!({"type": "string"}));
        required.push("id");
    }
    if with_data {
        let mut data = def.schema.clone();
        if let Some(o) = data.as_object_mut() {
            o.remove("$schema");
            defs = o.remove("$defs");
        }
        properties.insert("data".into(), data);
        required.push("data");
    }
    if with_version {
        properties.insert(
            "version".into(),
            json!({"type": "integer", "description": "The version the caller last saw."}),
        );
        required.push("version");
    }
    let mut schema = json!({"type": "object", "properties": properties, "required": required});
    if let Some(defs) = defs {
        schema["$defs"] = defs;
    }
    schema
}

impl CrudCommand {
    /// The customer's id is not written here: not on a new record, not changed
    /// on an old one, and an update that leaves it out keeps it.
    async fn customer_field(&self, id: Option<&str>, data: &mut Value) -> Result<(), CommandError> {
        let Some(Customer::GoesWith { field, .. }) = self.def.customer else {
            return Ok(());
        };
        let row = match id {
            Some(id) => {
                self.store.owner_known(&self.def, id).await?;
                self.store.get(&self.def, id).await?
            }
            None => None,
        };
        keep_owner(field, row, data)
    }
}

/// The owner in `data` is the one `row` has: one left out or empty is filled
/// in from it, any other is refused. With no `row`, none may be given.
pub(crate) fn keep_owner(
    field: &str,
    row: Option<Value>,
    data: &mut Value,
) -> Result<(), CommandError> {
    let set = |v: &Value| !v.is_null() && v.as_str() != Some("");
    let was = row.and_then(|r| r["data"].get(field).cloned()).filter(set);
    if set(&data[field]) && Some(&data[field]) != was.as_ref() {
        let mut errors = FieldErrors::default();
        let message = format!("{field} is not written by hand");
        errors.insert(format!("/data/{field}"), "field.locked".into(), message);
        return Err(CommandError::Invalid(errors));
    }
    if let (Some(was), Some(data)) = (was, data.as_object_mut()) {
        data.insert(field.to_owned(), was);
    }
    Ok(())
}

#[async_trait]
impl ErasedCommand for CrudCommand {
    fn name(&self) -> &str {
        &self.name
    }
    fn description(&self) -> &str {
        &self.description
    }
    fn permission(&self) -> &str {
        &self.permission
    }
    fn autonomy(&self) -> Autonomy {
        match self.op {
            // K4: agents write only through approval. Intake stays `Auto`
            // because it is the anonymous visitor's path and accepts only the
            // entity's intake fields (F1 allowlist).
            Op::Intake => Autonomy::Auto,
            Op::Create | Op::Update | Op::Delete => Autonomy::Ask,
            // Erasing a person is irreversible: a person decides, never an agent.
            Op::Erase => Autonomy::Never,
            // It drops one of two stored values: a person chooses.
            Op::Settle => Autonomy::Never,
        }
    }
    fn callers(&self) -> &'static [Caller] {
        // Intake is the anonymous visitor's path (F1 allowlist).
        match self.op {
            Op::Intake => Caller::WITH_VISITORS,
            Op::Create | Op::Update | Op::Delete | Op::Erase => Caller::DEFAULT,
            Op::Settle => &[Caller::Person],
        }
    }
    fn generated_intake(&self) -> bool {
        matches!(self.op, Op::Intake)
    }
    fn input_schema(&self) -> Value {
        match self.op {
            Op::Create | Op::Intake => input_schema(&self.def, false, false, true),
            Op::Update => input_schema(&self.def, true, true, true),
            Op::Delete => input_schema(&self.def, true, true, false),
            Op::Erase => input_schema(&self.def, true, false, false),
            Op::Settle => json!({
                "type": "object",
                "additionalProperties": false,
                "required": ["id"],
                "properties": {
                    "id": {"type": "string"},
                    "keep": {"enum": ["older", "newer"]},
                    "version": {"type": "integer"},
                },
            }),
        }
    }
    async fn run(&self, ctx: &Ctx, input: Value) -> Result<Value, CommandError> {
        match self.op {
            Op::Create => {
                let mut i: CreateIn = parse(input)?;
                self.customer_field(None, &mut i.data).await?;
                let (id, version) = self.store.create(ctx, &self.def, i.data, "create").await?;
                Ok(json!({"id": id, "version": version}))
            }
            Op::Intake => {
                let i: CreateIn = parse(input)?;
                let data = keep_fields(i.data, &self.def.intake_fields);
                let (id, version) = self.store.create(ctx, &self.def, data, "intake").await?;
                Ok(json!({"id": id, "version": version}))
            }
            Op::Update => {
                let mut i: UpdateIn = parse(input)?;
                self.customer_field(Some(&i.id), &mut i.data).await?;
                let version = self
                    .store
                    .update_or(
                        ctx,
                        &self.def,
                        &i.id,
                        i.data,
                        i.version,
                        None,
                        super::Unreadable::Anew,
                    )
                    .await?;
                Ok(json!({"version": version}))
            }
            Op::Delete => {
                let i: DeleteIn = parse(input)?;
                self.store.delete(ctx, &self.def, &i.id, i.version).await?;
                Ok(json!({}))
            }
            Op::Erase => {
                let i: EraseIn = parse(input)?;
                let erased = self
                    .store
                    .remove(ctx, &self.def, &i.id, "erased", &self.name)
                    .await?;
                if !erased {
                    return Err(CommandError::EntityNotFound);
                }
                Ok(json!({}))
            }
            Op::Settle => {
                let i: SettleIn = parse(input)?;
                let keep = match (i.keep, i.version) {
                    (Some(side), Some(version)) => Some((side, version)),
                    (None, _) => None,
                    (Some(_), None) => {
                        let mut errors = FieldErrors::default();
                        errors.insert(
                            "/version".to_owned(),
                            "required".to_owned(),
                            "keep needs the version".to_owned(),
                        );
                        return Err(CommandError::Invalid(errors));
                    }
                };
                // Looking shows the stored row: only for a caller who may
                // read this type, as the record API requires.
                let shown = keep.is_none();
                let mut out = self.store.settle(ctx, &self.def, &i.id, keep).await?;
                if shown && !ctx.actor.can(&format!("{}:read", self.def.type_)) {
                    out["older"] = Value::Null;
                    out["newer"] = Value::Null;
                }
                Ok(out)
            }
        }
    }
    async fn dry_run(&self, ctx: &Ctx, input: Value) -> Result<Option<Value>, CommandError> {
        let (before, after) = match self.op {
            Op::Create => {
                let mut i: CreateIn = parse(input)?;
                self.customer_field(None, &mut i.data).await?;
                let after = self.store.dry_create(ctx, &self.def, i.data).await?;
                (Value::Null, after)
            }
            Op::Update => {
                let mut i: UpdateIn = parse(input)?;
                self.customer_field(Some(&i.id), &mut i.data).await?;
                self.store
                    .dry_update(ctx, &self.def, &i.id, i.data, i.version)
                    .await?
            }
            Op::Delete => {
                let i: DeleteIn = parse(input)?;
                let before = self.store.dry_delete(&self.def, &i.id, i.version).await?;
                (before, Value::Null)
            }
            Op::Intake | Op::Erase | Op::Settle => return Ok(None),
        };
        // `after` is the caller's own input. `before` is the stored row: only
        // for a caller who may read this type, as the record API requires.
        let before = if ctx.actor.can(&format!("{}:read", self.def.type_)) {
            before
        } else {
            Value::Null
        };
        Ok(Some(json!({"before": before, "after": after})))
    }
}

/// `<type>.create`, `<type>.update`, `<type>.delete`, in that order, then
/// `<type>.intake` (permission `<type>:intake`) for an intake entity, then
/// `<type>.read` and `<type>.find` for a record with a field marked
/// `x-agent` (see `agent_read`).
pub fn crud_commands(def: Arc<EntityDef>, store: EntityStore) -> Vec<Box<dyn ErasedCommand>> {
    let mut ops = vec![
        (Op::Create, "create", "Create"),
        (Op::Update, "update", "Update"),
        (Op::Delete, "delete", "Delete"),
    ];
    if def.is_intake() {
        ops.push((Op::Intake, "intake", "Submit"));
    }
    if def.retention_days.is_some() {
        ops.push((Op::Erase, "erase", "Erase"));
    }
    if !def.changes.is_empty() {
        ops.push((Op::Settle, "settle", "Settle"));
    }
    let reads = super::agent_read::agent_read_commands(&def, &store);
    ops.into_iter()
        .map(|(op, verb, text)| {
            Box::new(CrudCommand {
                def: def.clone(),
                store: store.clone(),
                op,
                name: format!("{}.{verb}", def.type_),
                permission: match op {
                    Op::Intake => format!("{}:intake", def.type_),
                    Op::Erase => format!("{}:erase", def.type_),
                    Op::Delete if def.delete_apart => format!("{}:delete", def.type_),
                    _ => format!("{}:write", def.type_),
                },
                description: format!(
                    "{text} a {} ({}); {}.",
                    def.type_,
                    def.label,
                    match op {
                        Op::Create => "returns its id and version",
                        Op::Update => "optimistic lock by version",
                        Op::Delete => "optimistic lock by version, needs approval for agents",
                        Op::Intake => "public form submission, only the intake fields are kept",
                        Op::Erase => "erases personal data on request; people only, never agents",
                        Op::Settle =>
                            "shows both values of a row stored in two shapes, and keeps one",
                    }
                ),
            }) as Box<dyn ErasedCommand>
        })
        .chain(reads)
        .collect()
}
