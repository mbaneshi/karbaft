//! Generated reads for agents. A record marks the fields an agent may read
//! with `x-agent` in its schema; the kernel then generates `<type>.read`
//! and `<type>.find`, so reading business data is not one hand-written
//! command per need. The answer holds only the marked fields. Each call is
//! audited with the field names, never with values.

use super::{EntityDef, EntityStore};
use crate::auth::ActorKind;
use crate::command::{Autonomy, CommandError, ErasedCommand, FieldErrors};
use crate::ctx::Ctx;
use crate::eventlog::{self, NewEvent};
use async_trait::async_trait;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use sqlx::AssertSqlSafe;
use std::sync::Arc;

/// `<type>.find` returns at most this many rows.
pub const MAX_FIND: u32 = 50;
const DEFAULT_FIND: u32 = 20;

struct ReadCommand {
    def: Arc<EntityDef>,
    store: EntityStore,
    find: bool,
    name: String,
    permission: String,
    description: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReadIn {
    id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FindIn {
    #[serde(default, rename = "where")]
    filter: Map<String, Value>,
    #[serde(default)]
    limit: Option<u32>,
}

fn parse<T: serde::de::DeserializeOwned>(input: Value) -> Result<T, CommandError> {
    serde_json::from_value(input).map_err(|e| {
        CommandError::Invalid(FieldErrors::root(
            "invalid",
            format!("input does not match the command's schema: {e}"),
        ))
    })
}

fn invalid(pointer: String, code: &str, message: &str) -> CommandError {
    let mut errors = FieldErrors::default();
    errors.insert(pointer, code.to_owned(), message.to_owned());
    CommandError::Invalid(errors)
}

impl ReadCommand {
    /// Only the marked fields of a stored row.
    fn project(&self, data: &Value) -> Value {
        let mut out = Map::new();
        for f in self.def.agent_fields() {
            if let Some(v) = data.get(f) {
                out.insert(f.clone(), v.clone());
            }
        }
        Value::Object(out)
    }

    /// One event per call: which record (or `*` for a search), which fields,
    /// and for a search how many rows and which fields it searched on.
    async fn audit(&self, ctx: &Ctx, id: &str, after: Option<Value>) -> Result<(), CommandError> {
        let mut tx = self.store.begin().await?;
        eventlog::append(
            &mut tx,
            ctx,
            Some(&self.name),
            NewEvent {
                entity_type: &self.def.type_,
                entity_id: id,
                event: &format!(
                    "{}.{}",
                    self.def.type_,
                    if self.find { "found" } else { "read" }
                ),
                before: None,
                after,
                changed: Some(self.def.agent_fields().to_vec()),
            },
        )
        .await?;
        tx.commit().await.map_err(anyhow::Error::from)?;
        Ok(())
    }

    async fn read(&self, ctx: &Ctx, input: Value) -> Result<Value, CommandError> {
        let i: ReadIn = parse(input)?;
        let row = self
            .store
            .get(&self.def, &i.id)
            .await?
            .ok_or(CommandError::EntityNotFound)?;
        self.audit(ctx, &i.id, None).await?;
        Ok(json!({"id": i.id, "data": self.project(&row["data"])}))
    }

    async fn find(&self, ctx: &Ctx, input: Value) -> Result<Value, CommandError> {
        let i: FindIn = parse(input)?;
        let limit = i.limit.unwrap_or(DEFAULT_FIND);
        if !(1..=MAX_FIND).contains(&limit) {
            return Err(invalid(
                "/limit".to_owned(),
                "limit.range",
                "limit is 1 to 50",
            ));
        }
        // Only a marked field may be searched: a search on another field
        // would tell whether a value is on file.
        let mut sql = format!("SELECT id, data FROM {} WHERE 1 = 1", self.def.table);
        for (field, value) in &i.filter {
            if !self.def.agent_fields().contains(field) {
                return Err(invalid(
                    format!("/where/{field}"),
                    "field.not_readable",
                    "only a field an agent may read can be searched",
                ));
            }
            if !(value.is_string() || value.is_number() || value.is_boolean()) {
                return Err(invalid(
                    format!("/where/{field}"),
                    "value.plain",
                    "a condition is a string, a number or true/false",
                ));
            }
            // `field` is one of the record's own marked property names
            // (checked above), and those are plain identifiers.
            sql.push_str(&format!(" AND json_extract(data, '$.\"{field}\"') = ?"));
        }
        sql.push_str(" ORDER BY created_at DESC, id DESC LIMIT ?");
        let mut q = sqlx::query_as::<_, (String, String)>(AssertSqlSafe(sql));
        for value in i.filter.values() {
            q = match value {
                Value::String(s) => q.bind(s.clone()),
                Value::Bool(b) => q.bind(i64::from(*b)),
                Value::Number(n) => match n.as_i64() {
                    Some(n) => q.bind(n),
                    None => q.bind(n.as_f64()),
                },
                _ => q,
            };
        }
        let rows = q
            .bind(i64::from(limit))
            .fetch_all(&self.store.pool)
            .await
            .map_err(anyhow::Error::from)?;
        let mut items = Vec::with_capacity(rows.len());
        for (id, data) in rows {
            let data: Value = serde_json::from_str(&data)
                .map_err(|e| CommandError::Other(anyhow::anyhow!("stored entity corrupt: {e}")))?;
            items.push(json!({"id": id, "data": self.project(&data)}));
        }
        let searched: Vec<&String> = i.filter.keys().collect();
        self.audit(
            ctx,
            "*",
            Some(json!({"count": items.len(), "where": searched})),
        )
        .await?;
        Ok(json!({"items": items}))
    }
}

#[async_trait]
impl ErasedCommand for ReadCommand {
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
        // A read of the marked fields only: an agent runs it itself.
        Autonomy::Auto
    }
    fn input_schema(&self) -> Value {
        if !self.find {
            return json!({"type": "object", "properties": {"id": {"type": "string"}}, "required": ["id"]});
        }
        let conditions: Map<String, Value> = self
            .def
            .agent_fields()
            .iter()
            .map(|f| (f.clone(), json!({"type": ["string", "number", "boolean"]})))
            .collect();
        json!({
            "type": "object",
            "properties": {
                "where": {
                    "type": "object",
                    "description": "Equal to each given value.",
                    "properties": conditions,
                    "additionalProperties": false,
                },
                "limit": {"type": "integer", "minimum": 1, "maximum": MAX_FIND},
            },
        })
    }
    async fn run(&self, ctx: &Ctx, input: Value) -> Result<Value, CommandError> {
        // `Auto` would let an anonymous visitor in: these reads are for a
        // person's agent, never for the public.
        if ctx.actor.kind == ActorKind::Visitor {
            return Err(CommandError::Forbidden {
                reason: format!("visitors may not run {}", self.name),
            });
        }
        if self.find {
            self.find(ctx, input).await
        } else {
            self.read(ctx, input).await
        }
    }
}

/// `<type>.read` and `<type>.find` for a record with at least one field
/// marked `x-agent`; none otherwise.
pub fn agent_read_commands(
    def: &Arc<EntityDef>,
    store: &EntityStore,
) -> Vec<Box<dyn ErasedCommand>> {
    if def.agent_fields().is_empty() {
        return Vec::new();
    }
    let fields = def.agent_fields().join(", ");
    [false, true]
        .into_iter()
        .map(|find| {
            Box::new(ReadCommand {
                def: def.clone(),
                store: store.clone(),
                find,
                name: format!("{}.{}", def.type_, if find { "find" } else { "read" }),
                permission: format!("{}:read", def.type_),
                description: if find {
                    format!(
                        "Find {} rows ({}), newest first, by equal values of: {fields}. Returns only those fields.",
                        def.type_, def.label
                    )
                } else {
                    format!(
                        "Read one {} ({}) by id. Returns only: {fields}.",
                        def.type_, def.label
                    )
                },
            }) as Box<dyn ErasedCommand>
        })
        .collect()
}
