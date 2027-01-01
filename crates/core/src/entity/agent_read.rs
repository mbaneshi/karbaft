//! Generated reads for agents. A record marks the fields an agent may read
//! with `x-agent` in its schema; the kernel then generates `<type>.read`
//! and `<type>.find`, so reading business data is not one hand-written
//! command per need. The answer holds only the marked fields. Each call is
//! audited with the field names, never with values.
//!
//! Both take `rows`: `"all"` or `"public"`, which answers only what the
//! type's [`super::Entity::PUBLIC`] rule lets a visitor see. Without it, who
//! may edit the type gets all rows, and who may only read gets the public
//! ones. A type with no rule answers all rows to who may read it.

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

/// Which rows a read answers from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Rows {
    All,
    /// Only what the type's public rule lets a visitor see.
    Public,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReadIn {
    id: String,
    #[serde(default)]
    rows: Option<Rows>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FindIn {
    #[serde(default, rename = "where")]
    filter: Map<String, Value>,
    #[serde(default)]
    limit: Option<u32>,
    #[serde(default)]
    rows: Option<Rows>,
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
    /// The rows this caller gets: all of them for who may edit the type, or
    /// when it has no public rule; its public rows for who may only read.
    /// Asking for more than that is refused, not narrowed.
    fn rows(&self, ctx: &Ctx, asked: Option<Rows>) -> Result<Rows, CommandError> {
        if asked == Some(Rows::Public) {
            return Ok(Rows::Public);
        }
        if self.def.public.is_none() || ctx.actor.can(&format!("{}:write", self.def.type_)) {
            return Ok(Rows::All);
        }
        match asked {
            Some(_) => Err(CommandError::Forbidden {
                reason: format!("{}: all rows need {}:write", self.name, self.def.type_),
            }),
            None => Ok(Rows::Public),
        }
    }

    /// The fields an answer may hold: the marked ones, and for public rows
    /// only those a visitor sees too.
    fn visible(&self, rows: Rows) -> Vec<String> {
        let marked = self.def.agent_fields().iter();
        match rows {
            Rows::All => marked.cloned().collect(),
            Rows::Public => {
                let public = self.def.public.map_or(&[][..], |r| r.fields);
                marked
                    .filter(|f| public.contains(&f.as_str()))
                    .cloned()
                    .collect()
            }
        }
    }

    /// What narrows a query on this type's table to the rows asked for.
    fn narrowed_to(&self, rows: Rows) -> String {
        match rows {
            Rows::All => "1 = 1".to_owned(),
            // No rule: no row.
            Rows::Public => self
                .def
                .public_condition(&self.def.table)
                .unwrap_or_else(|| "0".to_owned()),
        }
    }

    /// Only the `fields` of a stored row.
    fn project(&self, data: &Value, fields: &[String]) -> Value {
        let mut out = Map::new();
        for f in fields {
            if let Some(v) = data.get(f) {
                out.insert(f.clone(), v.clone());
            }
        }
        Value::Object(out)
    }

    /// Whether an answer with these `fields` holds an amount (`x-money`).
    fn needs_currency(&self, fields: &[String]) -> bool {
        fields.iter().any(|f| self.def.money_fields().contains(f))
    }

    /// The site's currency code, unless the type states its own on each
    /// record (an order): then `None`.
    async fn site_currency(&self) -> Result<Option<String>, CommandError> {
        if self.def.has_own_currency() {
            return Ok(None);
        }
        let mut conn = self
            .store
            .pool
            .acquire()
            .await
            .map_err(anyhow::Error::from)?;
        Ok(Some(
            crate::settings::currency_in(&mut conn)
                .await?
                .code()
                .to_owned(),
        ))
    }

    /// Puts the currency of the amounts beside them: the site's, or the
    /// record's own (absent means rial). Never the site's for a record that
    /// states its own.
    fn stamp(&self, shown: &mut Value, data: &Value, site: Option<&str>) {
        let code = match site {
            Some(code) => code.to_owned(),
            None => data["currency"]
                .as_str()
                .filter(|c| !c.is_empty())
                .unwrap_or("IRR")
                .to_owned(),
        };
        shown["currency"] = Value::from(code);
    }

    /// One event per call: which record (or `*` for a search), which fields,
    /// and for a search how many rows and which fields it searched on.
    async fn audit(
        &self,
        ctx: &Ctx,
        id: &str,
        fields: Vec<String>,
        after: Option<Value>,
    ) -> Result<(), CommandError> {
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
                changed: Some(fields),
            },
        )
        .await?;
        tx.commit().await.map_err(anyhow::Error::from)?;
        Ok(())
    }

    async fn read(&self, ctx: &Ctx, input: Value) -> Result<Value, CommandError> {
        let i: ReadIn = parse(input)?;
        let rows = self.rows(ctx, i.rows)?;
        let data = match rows {
            Rows::All => self
                .store
                .get(&self.def, &i.id)
                .await?
                .map(|mut row| row["data"].take()),
            Rows::Public => {
                let sql = format!(
                    "SELECT data FROM {} WHERE id = ? AND {}",
                    self.def.table,
                    self.narrowed_to(rows)
                );
                sqlx::query_scalar::<_, String>(AssertSqlSafe(sql))
                    .bind(&i.id)
                    .fetch_optional(&self.store.pool)
                    .await
                    .map_err(anyhow::Error::from)?
                    .map(|data| stored(&data).and_then(|d| self.def.opened(d)))
                    .transpose()?
            }
        }
        // A hidden row answers as one that is not there.
        .ok_or(CommandError::EntityNotFound)?;
        let fields = self.visible(rows);
        let mut shown = self.project(&data, &fields);
        if self.needs_currency(&fields) {
            let site = self.site_currency().await?;
            self.stamp(&mut shown, &data, site.as_deref());
        }
        self.audit(ctx, &i.id, fields, None).await?;
        Ok(json!({"id": i.id, "data": shown}))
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
        let rows = self.rows(ctx, i.rows)?;
        let fields = self.visible(rows);
        let mut sql = format!(
            "SELECT id, data FROM {} WHERE {}",
            self.def.table,
            self.narrowed_to(rows)
        );
        for (field, value) in &i.filter {
            if !fields.contains(field) {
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
        let by = crate::by_creation::by_creation(i.filter.is_empty());
        sql.push_str(&format!(" ORDER BY {by} DESC, id DESC LIMIT ?"));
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
        let site = if self.needs_currency(&fields) {
            Some(self.site_currency().await?)
        } else {
            None
        };
        for (id, data) in rows {
            let Ok(data) = self.def.opened(stored(&data)?) else {
                continue;
            };
            let mut shown = self.project(&data, &fields);
            if let Some(site) = &site {
                self.stamp(&mut shown, &data, site.as_deref());
            }
            items.push(json!({"id": id, "data": shown}));
        }
        let searched: Vec<&String> = i.filter.keys().collect();
        self.audit(
            ctx,
            "*",
            fields,
            Some(json!({"count": items.len(), "where": searched})),
        )
        .await?;
        Ok(json!({"items": items}))
    }
}

fn stored(data: &str) -> Result<Value, CommandError> {
    serde_json::from_str(data)
        .map_err(|e| CommandError::Other(anyhow::anyhow!("stored entity corrupt: {e}")))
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
        // Offered only where a rule exists; asking a type without one for
        // its public rows is still answered, with none.
        let rows = self.def.public.map(|_| {
            json!({
                "type": "string",
                "enum": ["all", "public"],
                "description": "public: only what a visitor of the site sees. all: needs the right to edit.",
            })
        });
        let with_rows = |mut schema: Value| {
            if let Some(rows) = &rows {
                schema["properties"]["rows"] = rows.clone();
            }
            schema
        };
        if !self.find {
            return with_rows(
                json!({"type": "object", "properties": {"id": {"type": "string"}}, "required": ["id"]}),
            );
        }
        let conditions: Map<String, Value> = self
            .def
            .agent_fields()
            .iter()
            .map(|f| (f.clone(), json!({"type": ["string", "number", "boolean"]})))
            .collect();
        with_rows(json!({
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
        }))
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
