//! Schema-driven settings: each group is a Rust struct whose JSON Schema (with
//! UI metadata) drives the dashboard form, validation and storage.

pub mod commands;
pub mod site;

use crate::command::FieldErrors;
use crate::ctx::Ctx;
use crate::eventlog::{self, NewEvent};
use crate::events::{Bus, Event};
use crate::text::normalize_on_save;
use anyhow::anyhow;
use schemars::JsonSchema;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::Arc;

pub trait SettingsGroup:
    Serialize + DeserializeOwned + JsonSchema + Default + Send + Sync + 'static
{
    const GROUP: &'static str;
    const LABEL: &'static str;
}

#[derive(Debug, thiserror::Error)]
pub enum SettingsError {
    #[error("unknown settings group")]
    UnknownGroup,
    #[error("version conflict (current {current})")]
    Conflict { current: i64 },
    #[error("invalid settings: {0:?}")]
    Invalid(FieldErrors),
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

impl From<sqlx::Error> for SettingsError {
    fn from(e: sqlx::Error) -> Self {
        SettingsError::Other(e.into())
    }
}

/// The JSON-Schema keywords the dashboard has Persian copy for; anything else is `invalid`.
fn keyword_code(keyword: &str) -> &'static str {
    const KNOWN: [&str; 9] = [
        "minLength",
        "maxLength",
        "pattern",
        "type",
        "required",
        "additionalProperties",
        "enum",
        "minimum",
        "maximum",
    ];
    KNOWN
        .iter()
        .find(|k| **k == keyword)
        .copied()
        .unwrap_or("invalid")
}

struct Entry {
    group: &'static str,
    label: &'static str,
    schema: Value,
    validator: jsonschema::Validator,
    default: Value,
    typed_check: fn(&Value) -> Result<(), serde_json::Error>,
}

#[derive(Default)]
pub struct Registry {
    entries: Vec<Entry>,
}

impl Registry {
    pub fn new() -> Registry {
        Registry::default()
    }

    pub fn register<G: SettingsGroup>(&mut self) {
        let schema = serde_json::to_value(schemars::schema_for!(G)).expect("schema serializes");
        let validator = jsonschema::validator_for(&schema).expect("generated schema is valid");
        let default = serde_json::to_value(G::default()).expect("default serializes");
        self.entries.push(Entry {
            group: G::GROUP,
            label: G::LABEL,
            schema,
            validator,
            default,
            typed_check: |v| serde_json::from_value::<G>(v.clone()).map(|_| ()),
        });
    }

    /// `{ "groups": [ { "group", "label", "schema" } ] }` in registration order.
    pub fn schemas(&self) -> Value {
        let groups: Vec<Value> = self
            .entries
            .iter()
            .map(|e| json!({ "group": e.group, "label": e.label, "schema": e.schema }))
            .collect();
        json!({ "groups": groups })
    }

    fn entry(&self, group: &str) -> Option<&Entry> {
        self.entries.iter().find(|e| e.group == group)
    }
}

#[derive(Clone)]
pub struct SettingsStore {
    pool: SqlitePool,
    registry: Arc<Registry>,
    bus: Bus,
}

impl SettingsStore {
    pub fn new(pool: SqlitePool, registry: Arc<Registry>, bus: Bus) -> SettingsStore {
        SettingsStore {
            pool,
            registry,
            bus,
        }
    }

    /// The stored value and version, or the default at version 0 if never saved.
    pub async fn get(&self, group: &str) -> Result<(Value, i64), SettingsError> {
        let entry = self
            .registry
            .entry(group)
            .ok_or(SettingsError::UnknownGroup)?;
        let row: Option<(String, i64)> =
            sqlx::query_as(r#"SELECT value, version FROM settings WHERE "group" = ?"#)
                .bind(group)
                .fetch_optional(&self.pool)
                .await?;
        match row {
            Some((value, version)) => Ok((
                serde_json::from_str(&value)
                    .map_err(|e| anyhow!("stored settings corrupt: {e}"))?,
                version,
            )),
            None => Ok((entry.default.clone(), 0)),
        }
    }

    pub async fn get_typed<G: SettingsGroup>(&self) -> anyhow::Result<G> {
        let (value, _) = self.get(G::GROUP).await?;
        Ok(serde_json::from_value(value)?)
    }

    /// Only `settings.update` calls this; `Commands` owns the permission check.
    pub(crate) async fn put(
        &self,
        ctx: &Ctx,
        group: &str,
        value: Value,
        expected_version: i64,
    ) -> Result<i64, SettingsError> {
        let entry = self
            .registry
            .entry(group)
            .ok_or(SettingsError::UnknownGroup)?;

        let value = normalize_strings(value);
        let mut errors = FieldErrors::default();
        for err in entry.validator.iter_errors(&value) {
            errors.insert(
                err.instance_path().to_string(),
                keyword_code(err.kind().keyword()).to_owned(),
                err.to_string(),
            );
        }
        if errors.is_empty()
            && let Err(e) = (entry.typed_check)(&value)
        {
            errors.insert(String::new(), "invalid".to_owned(), e.to_string());
        }
        if !errors.is_empty() {
            return Err(SettingsError::Invalid(errors));
        }

        let text = serde_json::to_string(&value).map_err(|e| anyhow!(e))?;
        let now = crate::clock::to_db(ctx.clock.now());
        let new_version = expected_version + 1;

        // IMMEDIATE takes the write lock up front: reading `before` first in a
        // deferred transaction could fail with SQLITE_BUSY_SNAPSHOT, which
        // busy_timeout does not retry.
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        let before: Option<String> =
            sqlx::query_scalar(r#"SELECT value FROM settings WHERE "group" = ?"#)
                .bind(group)
                .fetch_optional(&mut *tx)
                .await?;
        let affected = if expected_version == 0 {
            sqlx::query(
                r#"INSERT INTO settings ("group", value, version, updated_by, updated_at)
                   VALUES (?, ?, 1, ?, ?) ON CONFLICT("group") DO NOTHING"#,
            )
            .bind(group)
            .bind(&text)
            .bind(&ctx.actor.sub)
            .bind(&now)
            .execute(&mut *tx)
            .await?
            .rows_affected()
        } else {
            sqlx::query(
                r#"UPDATE settings SET value = ?, version = ?, updated_by = ?, updated_at = ?
                   WHERE "group" = ? AND version = ?"#,
            )
            .bind(&text)
            .bind(new_version)
            .bind(&ctx.actor.sub)
            .bind(&now)
            .bind(group)
            .bind(expected_version)
            .execute(&mut *tx)
            .await?
            .rows_affected()
        };
        if affected == 0 {
            let current: Option<i64> =
                sqlx::query_scalar(r#"SELECT version FROM settings WHERE "group" = ?"#)
                    .bind(group)
                    .fetch_optional(&mut *tx)
                    .await?;
            return Err(SettingsError::Conflict {
                current: current.unwrap_or(0),
            });
        }

        sqlx::query(
            "INSERT INTO revisions (id, entity, entity_id, version, value, author, at)
             VALUES (?, 'settings', ?, ?, ?, ?, ?)",
        )
        .bind(ctx.ids.new_id())
        .bind(group)
        .bind(new_version)
        .bind(&text)
        .bind(&ctx.actor.sub)
        .bind(&now)
        .execute(&mut *tx)
        .await?;
        // The settings write above already holds the write lock, so the
        // chain cannot fork between reading its tip and appending.
        let before = before
            .map(|t| serde_json::from_str::<Value>(&t))
            .transpose()
            .map_err(|e| anyhow!("stored settings corrupt: {e}"))?;
        eventlog::append(
            &mut tx,
            ctx,
            Some("settings.update"),
            NewEvent {
                entity_type: "settings",
                entity_id: group,
                event: "settings.updated",
                before,
                after: Some(value),
            },
        )
        .await?;
        tx.commit().await?;

        self.bus.emit(Event::SettingsChanged {
            group: group.to_string(),
        });
        Ok(new_version)
    }
}

/// `normalize_on_save` on every string value (object keys are left alone).
fn normalize_strings(v: Value) -> Value {
    match v {
        Value::String(s) => Value::String(normalize_on_save(&s)),
        Value::Array(a) => Value::Array(a.into_iter().map(normalize_strings).collect()),
        Value::Object(o) => Value::Object(
            o.into_iter()
                .map(|(k, v)| (k, normalize_strings(v)))
                .collect(),
        ),
        other => other,
    }
}
