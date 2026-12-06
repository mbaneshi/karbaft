//! Schema-driven settings: each group is a Rust struct whose JSON Schema (with
//! UI metadata) drives the dashboard form, validation and storage.

pub mod site;

use crate::events::{Bus, Event};
use crate::{auth::User, clock, ids};
use anyhow::anyhow;
use schemars::JsonSchema;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::collections::BTreeMap;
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
    #[error("forbidden")]
    Forbidden,
    #[error("version conflict (current {current})")]
    Conflict { current: i64 },
    /// JSON pointer (`""` for the root) to message.
    #[error("invalid settings: {0:?}")]
    Invalid(BTreeMap<String, String>),
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

impl From<sqlx::Error> for SettingsError {
    fn from(e: sqlx::Error) -> Self {
        SettingsError::Other(e.into())
    }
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

    pub async fn put(
        &self,
        actor: &User,
        group: &str,
        value: Value,
        expected_version: i64,
    ) -> Result<i64, SettingsError> {
        if !actor.can("settings:write") {
            return Err(SettingsError::Forbidden);
        }
        let entry = self
            .registry
            .entry(group)
            .ok_or(SettingsError::UnknownGroup)?;

        let mut errors = BTreeMap::new();
        for err in entry.validator.iter_errors(&value) {
            errors
                .entry(err.instance_path().to_string())
                .or_insert_with(|| err.to_string());
        }
        if errors.is_empty()
            && let Err(e) = (entry.typed_check)(&value)
        {
            errors.insert(String::new(), e.to_string());
        }
        if !errors.is_empty() {
            return Err(SettingsError::Invalid(errors));
        }

        let text = serde_json::to_string(&value).map_err(|e| anyhow!(e))?;
        let now = clock::to_db(clock::now_utc());
        let new_version = expected_version + 1;

        let mut tx = self.pool.begin().await?;
        let affected = if expected_version == 0 {
            sqlx::query(
                r#"INSERT INTO settings ("group", value, version, updated_by, updated_at)
                   VALUES (?, ?, 1, ?, ?) ON CONFLICT("group") DO NOTHING"#,
            )
            .bind(group)
            .bind(&text)
            .bind(&actor.sub)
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
            .bind(&actor.sub)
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
        .bind(ids::new_id())
        .bind(group)
        .bind(new_version)
        .bind(&text)
        .bind(&actor.sub)
        .bind(&now)
        .execute(&mut *tx)
        .await?;
        sqlx::query(
            "INSERT INTO audit (id, actor, action, entity, entity_id, at)
             VALUES (?, ?, 'settings.update', 'settings', ?, ?)",
        )
        .bind(ids::new_id())
        .bind(&actor.sub)
        .bind(group)
        .bind(&now)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;

        self.bus.emit(Event::SettingsChanged {
            group: group.to_string(),
        });
        Ok(new_version)
    }
}
