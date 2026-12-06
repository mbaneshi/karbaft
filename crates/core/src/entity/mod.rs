//! Entities: one Rust type declaration becomes a table, validated storage and
//! generated create/update/delete Commands.

pub mod commands;

pub use commands::crud_commands;

use crate::command::{CommandError, FieldErrors};
use crate::ctx::Ctx;
use crate::eventlog::{self, NewEvent};
use crate::text::search_key;
use crate::validate::{keyword_code, normalize_strings};
use anyhow::anyhow;
use jsonschema::error::ValidationErrorKind;
use schemars::JsonSchema;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, SqlitePool};

pub trait Entity: Serialize + DeserializeOwned + JsonSchema + Send + Sync + 'static {
    /// e.g. "faq_item"; the table is `<module>_<TYPE>`, built by the registry.
    const TYPE: &'static str;
    /// Persian singular.
    const LABEL: &'static str;
    /// Persian plural, used in navigation.
    const LABEL_PLURAL: &'static str;
    /// The field shown in lists and used for `search_key`.
    const TITLE_FIELD: &'static str;
}

pub struct EntityDef {
    pub module: String,
    pub type_: String,
    pub table: String,
    pub label: String,
    pub label_plural: String,
    pub title_field: String,
    pub schema: Value,
    validator: jsonschema::Validator,
    /// Round-trips through the Rust type: the canonical form that gets
    /// stored, so keys the type does not declare are dropped.
    canonical: fn(Value) -> Result<Value, serde_json::Error>,
}

/// Module and type names end up in DDL/DML as identifiers, so they are
/// restricted to `^[a-z][a-z0-9_]*$`.
fn is_identifier(s: &str) -> bool {
    let mut chars = s.chars();
    matches!(chars.next(), Some('a'..='z'))
        && chars.all(|c| matches!(c, 'a'..='z' | '0'..='9' | '_'))
}

impl EntityDef {
    /// Panics on an invalid module or type name: a wiring bug, caught at startup.
    pub fn of<E: Entity>(module: &str) -> EntityDef {
        assert!(
            is_identifier(module),
            "invalid identifier for module: {module:?}"
        );
        assert!(
            is_identifier(E::TYPE),
            "invalid identifier for type: {:?}",
            E::TYPE
        );
        let schema = serde_json::to_value(schemars::schema_for!(E)).expect("schema serializes");
        let validator = jsonschema::validator_for(&schema).expect("generated schema is valid");
        EntityDef {
            module: module.to_owned(),
            type_: E::TYPE.to_owned(),
            table: format!("{module}_{}", E::TYPE),
            label: E::LABEL.to_owned(),
            label_plural: E::LABEL_PLURAL.to_owned(),
            title_field: E::TITLE_FIELD.to_owned(),
            schema,
            validator,
            canonical: |v| serde_json::to_value(serde_json::from_value::<E>(v)?),
        }
    }

    /// Normalizes strings, validates against the schema and returns the
    /// canonical (typed round-trip) form; errors are keyed by pointer
    /// relative to the command input (`/data/...`).
    fn validate(&self, data: Value) -> Result<Value, CommandError> {
        let data = normalize_strings(data);
        let mut errors = FieldErrors::default();
        for err in self.validator.iter_errors(&data) {
            let mut pointer = err.instance_path().to_string();
            if let ValidationErrorKind::Required { property } = err.kind()
                && let Some(name) = property.as_str()
            {
                pointer = format!("{pointer}/{}", name.replace('~', "~0").replace('/', "~1"));
            }
            errors.insert(
                format!("/data{pointer}"),
                keyword_code(err.kind().keyword()).to_owned(),
                err.to_string(),
            );
        }
        if !errors.is_empty() {
            return Err(CommandError::Invalid(errors));
        }
        (self.canonical)(data).map_err(|e| {
            errors.insert("/data".to_owned(), "invalid".to_owned(), e.to_string());
            CommandError::Invalid(errors)
        })
    }

    fn key_of(&self, data: &Value) -> String {
        search_key(
            data.get(&self.title_field)
                .and_then(Value::as_str)
                .unwrap_or(""),
        )
    }
}

#[derive(Clone)]
pub struct EntityStore {
    pool: SqlitePool,
}

fn row_json(id: String, version: i64, data: String, updated_at: String) -> anyhow::Result<Value> {
    let data: Value =
        serde_json::from_str(&data).map_err(|e| anyhow!("stored entity corrupt: {e}"))?;
    Ok(json!({ "id": id, "version": version, "data": data, "updated_at": updated_at }))
}

/// Escapes LIKE wildcards; paired with `ESCAPE '\'`.
fn like_escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

impl EntityStore {
    pub fn new(pool: SqlitePool) -> EntityStore {
        EntityStore { pool }
    }

    pub async fn ensure_table(&self, def: &EntityDef) -> anyhow::Result<()> {
        let t = &def.table;
        sqlx::query(AssertSqlSafe(format!(
            "CREATE TABLE IF NOT EXISTS {t} (
                id TEXT PRIMARY KEY, data TEXT NOT NULL, version INTEGER NOT NULL,
                search_key TEXT NOT NULL, created_at TEXT NOT NULL, updated_at TEXT NOT NULL,
                created_by TEXT, updated_by TEXT)"
        )))
        .execute(&self.pool)
        .await?;
        sqlx::query(AssertSqlSafe(format!(
            "CREATE INDEX IF NOT EXISTS {t}_updated_at ON {t} (updated_at)"
        )))
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Newest first (ids are time-ordered); `next` is the cursor for the following page.
    pub async fn list(
        &self,
        def: &EntityDef,
        q: Option<&str>,
        after: Option<&str>,
        limit: u32,
    ) -> anyhow::Result<Value> {
        let limit = limit.clamp(1, 200);
        let pattern = q
            .map(search_key)
            .filter(|k| !k.is_empty())
            .map(|k| format!("%{}%", like_escape(&k)));
        let sql = format!(
            "SELECT id, version, data, updated_at FROM {} WHERE (?1 IS NULL OR search_key LIKE ?1 ESCAPE '\\')
             AND (?2 IS NULL OR id < ?2) ORDER BY id DESC LIMIT ?3",
            def.table
        );
        let mut rows: Vec<(String, i64, String, String)> = sqlx::query_as(AssertSqlSafe(sql))
            .bind(pattern)
            .bind(after)
            .bind(i64::from(limit) + 1)
            .fetch_all(&self.pool)
            .await?;
        let next = if rows.len() > limit as usize {
            rows.truncate(limit as usize);
            rows.last().map(|r| r.0.clone())
        } else {
            None
        };
        let items = rows
            .into_iter()
            .map(|(id, v, d, u)| row_json(id, v, d, u))
            .collect::<anyhow::Result<Vec<_>>>()?;
        Ok(json!({ "items": items, "next": next }))
    }

    pub async fn get(&self, def: &EntityDef, id: &str) -> anyhow::Result<Option<Value>> {
        let row: Option<(String, i64, String, String)> = sqlx::query_as(AssertSqlSafe(format!(
            "SELECT id, version, data, updated_at FROM {} WHERE id = ?",
            def.table
        )))
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        row.map(|(id, v, d, u)| row_json(id, v, d, u)).transpose()
    }

    pub(crate) async fn create(
        &self,
        ctx: &Ctx,
        def: &EntityDef,
        data: Value,
    ) -> Result<(String, i64), CommandError> {
        let data = def.validate(data)?;
        let text = serde_json::to_string(&data).map_err(|e| anyhow!(e))?;
        let id = ctx.ids.new_id();
        let now = crate::clock::to_db(ctx.clock.now());
        let mut tx = self
            .pool
            .begin_with("BEGIN IMMEDIATE")
            .await
            .map_err(anyhow::Error::from)?;
        sqlx::query(AssertSqlSafe(format!(
            "INSERT INTO {} (id, data, version, search_key, created_at, updated_at, created_by, updated_by)
             VALUES (?, ?, 1, ?, ?, ?, ?, ?)",
            def.table
        )))
        .bind(&id)
        .bind(&text)
        .bind(def.key_of(&data))
        .bind(&now)
        .bind(&now)
        .bind(&ctx.actor.sub)
        .bind(&ctx.actor.sub)
        .execute(&mut *tx)
        .await
        .map_err(anyhow::Error::from)?;
        append(
            &mut tx,
            ctx,
            def,
            "created",
            &id,
            None,
            Some(data),
            "create",
        )
        .await?;
        tx.commit().await.map_err(anyhow::Error::from)?;
        Ok((id, 1))
    }

    pub(crate) async fn update(
        &self,
        ctx: &Ctx,
        def: &EntityDef,
        id: &str,
        data: Value,
        expected_version: i64,
    ) -> Result<i64, CommandError> {
        let data = def.validate(data)?;
        let text = serde_json::to_string(&data).map_err(|e| anyhow!(e))?;
        let now = crate::clock::to_db(ctx.clock.now());
        let new_version = expected_version + 1;
        // IMMEDIATE: see SettingsStore::put (avoids SQLITE_BUSY_SNAPSHOT).
        let mut tx = self
            .pool
            .begin_with("BEGIN IMMEDIATE")
            .await
            .map_err(anyhow::Error::from)?;
        let before = fetch_data(&mut tx, def, id).await?;
        let affected = sqlx::query(AssertSqlSafe(format!(
            "UPDATE {} SET data = ?, version = ?, search_key = ?, updated_at = ?, updated_by = ?
             WHERE id = ? AND version = ?",
            def.table
        )))
        .bind(&text)
        .bind(new_version)
        .bind(def.key_of(&data))
        .bind(&now)
        .bind(&ctx.actor.sub)
        .bind(id)
        .bind(expected_version)
        .execute(&mut *tx)
        .await
        .map_err(anyhow::Error::from)?
        .rows_affected();
        if affected == 0 {
            return Err(conflict_or_missing(&mut tx, def, id).await);
        }
        append(
            &mut tx,
            ctx,
            def,
            "updated",
            id,
            before,
            Some(data),
            "update",
        )
        .await?;
        tx.commit().await.map_err(anyhow::Error::from)?;
        Ok(new_version)
    }

    pub(crate) async fn delete(
        &self,
        ctx: &Ctx,
        def: &EntityDef,
        id: &str,
        expected_version: i64,
    ) -> Result<(), CommandError> {
        let mut tx = self
            .pool
            .begin_with("BEGIN IMMEDIATE")
            .await
            .map_err(anyhow::Error::from)?;
        let before = fetch_data(&mut tx, def, id).await?;
        let affected = sqlx::query(AssertSqlSafe(format!(
            "DELETE FROM {} WHERE id = ? AND version = ?",
            def.table
        )))
        .bind(id)
        .bind(expected_version)
        .execute(&mut *tx)
        .await
        .map_err(anyhow::Error::from)?
        .rows_affected();
        if affected == 0 {
            return Err(conflict_or_missing(&mut tx, def, id).await);
        }
        append(&mut tx, ctx, def, "deleted", id, before, None, "delete").await?;
        tx.commit().await.map_err(anyhow::Error::from)?;
        Ok(())
    }
}

async fn fetch_data(
    tx: &mut sqlx::SqliteConnection,
    def: &EntityDef,
    id: &str,
) -> Result<Option<Value>, CommandError> {
    let text: Option<String> = sqlx::query_scalar(AssertSqlSafe(format!(
        "SELECT data FROM {} WHERE id = ?",
        def.table
    )))
    .bind(id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(anyhow::Error::from)?;
    text.map(|t| serde_json::from_str(&t))
        .transpose()
        .map_err(|e| CommandError::Other(anyhow!("stored entity corrupt: {e}")))
}

/// After a version-guarded write touched no row: the row is gone, or newer.
async fn conflict_or_missing(
    tx: &mut sqlx::SqliteConnection,
    def: &EntityDef,
    id: &str,
) -> CommandError {
    match sqlx::query_scalar::<_, i64>(AssertSqlSafe(format!(
        "SELECT version FROM {} WHERE id = ?",
        def.table
    )))
    .bind(id)
    .fetch_optional(&mut *tx)
    .await
    {
        Ok(Some(current)) => CommandError::EntityConflict { current },
        Ok(None) => CommandError::EntityNotFound,
        Err(e) => CommandError::Other(e.into()),
    }
}

#[allow(clippy::too_many_arguments)]
async fn append(
    tx: &mut sqlx::SqliteConnection,
    ctx: &Ctx,
    def: &EntityDef,
    verb: &str,
    id: &str,
    before: Option<Value>,
    after: Option<Value>,
    op: &str,
) -> Result<(), CommandError> {
    // The data write above already holds the write lock, so the chain cannot fork.
    let event = format!("{}.{verb}", def.type_);
    let command = format!("{}.{op}", def.type_);
    eventlog::append(
        tx,
        ctx,
        Some(&command),
        NewEvent {
            entity_type: &def.type_,
            entity_id: id,
            event: &event,
            before,
            after,
        },
    )
    .await?;
    Ok(())
}
