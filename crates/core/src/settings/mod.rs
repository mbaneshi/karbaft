//! Schema-driven settings: each group is a Rust struct whose JSON Schema (with
//! UI metadata) drives the dashboard form, validation and storage.

pub mod commands;
pub mod languages;
pub mod layout;
pub mod site;

use crate::command::{CommandError, FieldErrors};
use crate::ctx::Ctx;
use crate::eventlog::{self, NewEvent};
use crate::events::{Bus, Event};
use crate::money::Currency;
use crate::text::Lang;
use crate::types::phone::{Country, local_mobile};
use crate::validate::{keyword_code, normalize_strings};
use anyhow::anyhow;
use schemars::JsonSchema;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use sqlx::{SqliteConnection, SqlitePool};
use std::sync::Arc;

pub trait SettingsGroup:
    Serialize + DeserializeOwned + JsonSchema + Default + Send + Sync + 'static
{
    const GROUP: &'static str;
    const LABEL: &'static str;
    /// Fields whose values may enter the event log; safe by default (see
    /// [`crate::entity::Entity::AUDIT_VALUES`]).
    const AUDIT_VALUES: &'static [&'static str] = &[];
    /// Whether `/v1/schema` offers the group to the dashboard; a group with
    /// no editable field says `false` and is still saved through the API.
    const LISTED: bool = true;
    /// Leave a stored key this program does not know out on read, with a
    /// warning, and read the rest; writing stays strict. A group that a
    /// later release will give a new key says `true` one release earlier.
    const TOLERANT_READ: bool = false;

    /// Brings a value stored or sent in an older shape of this group to the
    /// current one (identity by default). Applied on read and before
    /// validation, so old rows, packs and clients keep working.
    fn upgrade(value: Value) -> Value {
        value
    }

    /// Rules the JSON Schema cannot state, run after it passes (none by
    /// default). Errors are keyed by JSON pointer like schema errors.
    fn check(&self) -> Result<(), FieldErrors> {
        Ok(())
    }

    /// [`SettingsGroup::check`] under the site's country: only a group that
    /// holds a phone number reads it.
    fn check_in(&self, _country: Country) -> Result<(), FieldErrors> {
        self.check()
    }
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

/// One saved settings value for the dashboard's older-history view. The
/// pre-document event log keeps the compatibility history; the document store
/// owns only the post-versioning history and does not replace it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SettingsRevision {
    pub at: String,
    pub actor: String,
    pub actor_kind: Option<String>,
    pub actor_name: Option<String>,
    pub event: String,
    pub version: i64,
    pub data: Value,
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
    audit_values: &'static [&'static str],
    listed: bool,
    typed_check: fn(&Value, Country) -> Result<(), FieldErrors>,
    upgrade: fn(Value) -> Value,
    tolerant_read: bool,
}

impl Entry {
    /// A stored value as read here: when the group is tolerant, the top-level
    /// keys the schema does not know are left out (and named in the log);
    /// the rest is kept.
    fn known(&self, mut v: Value) -> Value {
        let known = self.schema["properties"].as_object();
        if let (true, Value::Object(o), Some(known)) = (self.tolerant_read, &mut v, known) {
            o.retain(|k, _| known.contains_key(k) || warn_left_out(self.group, k));
        }
        v
    }
}

fn warn_left_out(group: &str, key: &str) -> bool {
    tracing::warn!(group, key, "unknown stored setting left out");
    false
}

#[derive(Default)]
pub struct Registry {
    entries: Vec<Entry>,
    /// The config's `country`, for the groups that check a phone number.
    pub country: Country,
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
            audit_values: G::AUDIT_VALUES,
            listed: G::LISTED,
            typed_check: |v, c| match serde_json::from_value::<G>(v.clone()) {
                Ok(g) => g.check_in(c),
                Err(e) => Err(FieldErrors::root("invalid", e.to_string())),
            },
            upgrade: G::upgrade,
            tolerant_read: G::TOLERANT_READ,
        });
    }

    /// `{ "groups": [ { "group", "label", "schema" } ] }` in registration order.
    pub fn schemas(&self) -> Value {
        let groups: Vec<Value> = self
            .entries
            .iter()
            .filter(|e| e.listed)
            .map(|e| json!({ "group": e.group, "label": e.label, "schema": e.schema }))
            .collect();
        json!({ "groups": groups })
    }

    fn entry(&self, group: &str) -> Option<&Entry> {
        self.entries.iter().find(|e| e.group == group)
    }
}

pub use crate::base_lang::base_lang_in;

/// Whether the page builder is on (the `layout` group, UI primitives stage
/// 5b-2): false without a row or when it cannot be read.
pub async fn layout_on_in(conn: &mut SqliteConnection) -> anyhow::Result<bool> {
    let row: Option<String> =
        sqlx::query_scalar(r#"SELECT value FROM settings WHERE "group" = 'layout'"#)
            .fetch_optional(&mut *conn)
            .await?;
    Ok(row
        .and_then(|v| serde_json::from_str::<Value>(&v).ok())
        .and_then(|v| v.get("enabled")?.as_bool())
        .unwrap_or(false))
}

/// Whether the site has a second language switched on: phone fields then
/// also take an international number (ADR 0028, slice 2c).
pub async fn foreign_phones_in(conn: &mut SqliteConnection) -> anyhow::Result<bool> {
    let row: Option<String> =
        sqlx::query_scalar(r#"SELECT value FROM settings WHERE "group" = 'languages'"#)
            .fetch_optional(&mut *conn)
            .await?;
    Ok(row
        .and_then(|v| serde_json::from_str::<Value>(&v).ok())
        .and_then(|v| v.get("enabled")?.as_array().map(|a| !a.is_empty()))
        .unwrap_or(false))
}

/// The config's `country`, copied into the database at start so that
/// commands and modules can read it. The config owns it: no row means Iran.
/// Not a settings group: nobody edits it on a screen.
pub async fn store_country(pool: &SqlitePool, country: Country, sms: bool) -> anyhow::Result<()> {
    // No catch-all: a country added to the type has to say here what it stores.
    let code = match country {
        Country::Ir => {
            sqlx::query(r#"DELETE FROM settings WHERE "group" = 'country'"#)
                .execute(pool)
                .await?;
            return Ok(());
        }
        Country::Pt => "PT",
    };
    sqlx::query(
        r#"INSERT INTO settings ("group", value, version) VALUES ('country', ?, 1)
           ON CONFLICT("group") DO UPDATE SET value = excluded.value"#,
    )
    .bind(serde_json::json!({"code": code, "sms": sms}).to_string())
    .execute(pool)
    .await?;
    Ok(())
}

async fn country_row(conn: &mut SqliteConnection) -> anyhow::Result<Option<Value>> {
    let row: Option<String> =
        sqlx::query_scalar(r#"SELECT value FROM settings WHERE "group" = 'country'"#)
            .fetch_optional(&mut *conn)
            .await?;
    Ok(row.map(|v| serde_json::from_str(&v)).transpose()?)
}

/// No row is Iran. A row must name a country this program knows.
pub async fn country_in(conn: &mut SqliteConnection) -> anyhow::Result<Country> {
    let Some(v) = country_row(conn).await? else {
        return Ok(Country::Ir);
    };
    serde_json::from_value(v["code"].clone())
        .map_err(|e| anyhow::anyhow!("the stored country of this site cannot be read: {e}"))
}

/// The config's `timezone`, copied into the database at start like the
/// country. No row means Tehran, the config's own default.
pub async fn store_zone(pool: &SqlitePool, zone: chrono_tz::Tz) -> anyhow::Result<()> {
    if zone == chrono_tz::Asia::Tehran {
        sqlx::query(r#"DELETE FROM settings WHERE "group" = 'timezone'"#)
            .execute(pool)
            .await?;
        return Ok(());
    }
    sqlx::query(
        r#"INSERT INTO settings ("group", value, version) VALUES ('timezone', ?, 1)
           ON CONFLICT("group") DO UPDATE SET value = excluded.value"#,
    )
    .bind(serde_json::json!({"name": zone.name()}).to_string())
    .execute(pool)
    .await?;
    Ok(())
}

/// The site's time zone: what a record that names none of its own is read in.
pub async fn zone_in(conn: &mut SqliteConnection) -> anyhow::Result<chrono_tz::Tz> {
    let row: Option<String> = sqlx::query_scalar(
        r#"SELECT json_extract(value, '$.name') FROM settings WHERE "group" = 'timezone'"#,
    )
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row
        .and_then(|z| z.parse().ok())
        .unwrap_or(chrono_tz::Asia::Tehran))
}

/// What [`store_currency`] did, for the caller to log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CurrencyNote {
    /// Nothing to write or to say: the key agrees with the stored currency, or
    /// there is no key and the site is rial.
    Unchanged,
    /// The row was written, once, when the site was made.
    Written(Currency),
    /// The stored currency won over the config: `wanted` is the config's key
    /// (`None`: the key is missing on a site that is not rial). The site runs
    /// on `stored`; the caller reports it loudly.
    KeptStored {
        stored: Currency,
        wanted: Option<Currency>,
    },
}

async fn stored_currency(conn: &mut SqliteConnection) -> anyhow::Result<Option<Currency>> {
    let row: Option<String> =
        sqlx::query_scalar(r#"SELECT value FROM settings WHERE "group" = 'currency'"#)
            .fetch_optional(&mut *conn)
            .await?;
    Ok(row
        .and_then(|v| serde_json::from_str::<Value>(&v).ok())
        .and_then(|v| v["code"].as_str()?.parse().ok()))
}

/// The site's currency: the stored one, rial while there is no row.
pub async fn currency_in(conn: &mut SqliteConnection) -> anyhow::Result<Currency> {
    Ok(stored_currency(conn).await?.unwrap_or(Currency::IRR))
}

/// The operator's own billing (the wallet, plans, module purchases) and the
/// building ledger count whole rials only (ADR 0609): on a site whose
/// currency is not rial they are closed, not converted. The currency rule
/// answers before any provider is asked.
pub async fn ensure_rial(conn: &mut SqliteConnection) -> Result<(), CommandError> {
    if currency_in(conn).await? == Currency::IRR {
        return Ok(());
    }
    Err(CommandError::Invalid(FieldErrors::root(
        "currency_closed",
        "this is open only on a site that counts in rial: the wallet, plans, \
         module purchases and building charges are closed on any other currency"
            .to_owned(),
    )))
}

/// [`ensure_rial`] on a pool.
pub async fn ensure_rial_site(pool: &SqlitePool) -> Result<(), CommandError> {
    let mut conn = pool
        .acquire()
        .await
        .map_err(|e| CommandError::Other(e.into()))?;
    ensure_rial(&mut conn).await
}

/// A database nobody has used: no event, no user.
async fn database_is_new(conn: &mut SqliteConnection) -> anyhow::Result<bool> {
    let used: i64 =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM event_log) OR EXISTS(SELECT 1 FROM users)")
            .fetch_one(&mut *conn)
            .await?;
    Ok(used == 0)
}

/// The site's currency is fixed when the site is made: the first command that
/// runs with a config on a new database writes the row, rial included. After
/// that the stored row always wins; a missing key or a different key changes
/// nothing, and the row is never deleted. A database that is not new and has
/// no row (a site from before this row) runs on rial and gets no row: an
/// upgrade adds nothing the older program does not know. A wrong currency on a
/// fresh site is put right by making the site again. Not a settings group.
pub async fn store_currency(
    pool: &SqlitePool,
    wanted: Option<Currency>,
) -> anyhow::Result<CurrencyNote> {
    let mut conn = pool.acquire().await?;
    let stored = match stored_currency(&mut conn).await? {
        Some(stored) => stored,
        None if database_is_new(&mut conn).await? => {
            let value = wanted.unwrap_or(Currency::IRR);
            sqlx::query(
                r#"INSERT INTO settings ("group", value, version) VALUES ('currency', ?, 1)
                   ON CONFLICT("group") DO NOTHING"#,
            )
            .bind(json!({"code": value.code()}).to_string())
            .execute(&mut *conn)
            .await?;
            return Ok(CurrencyNote::Written(value));
        }
        None => Currency::IRR,
    };
    Ok(match wanted {
        Some(w) if w != stored => CurrencyNote::KeptStored {
            stored,
            wanted: Some(w),
        },
        None if stored != Currency::IRR => CurrencyNote::KeptStored {
            stored,
            wanted: None,
        },
        _ => CurrencyNote::Unchanged,
    })
}

/// [`local_mobile`] under the site's country.
pub async fn mobile_in(conn: &mut SqliteConnection, s: &str) -> anyhow::Result<Option<String>> {
    Ok(local_mobile(s, country_in(conn).await?))
}

/// Whether a confirmation or reminder is worth queueing. An Iranian site
/// queues with or without a provider, as it always has; elsewhere a site
/// without one queues nothing.
pub async fn messages_go_out(conn: &mut SqliteConnection) -> anyhow::Result<bool> {
    Ok(country_row(conn).await?.is_none_or(|v| v["sms"] == true))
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

    /// [`base_lang_in`] on a pooled connection.
    pub async fn base_lang(&self) -> anyhow::Result<Lang> {
        base_lang_in(&mut *self.pool.acquire().await?).await
    }

    pub(crate) fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    /// The stored value and version, or the default at version 0 if never saved.
    pub async fn get(&self, group: &str) -> Result<(Value, i64), SettingsError> {
        let mut conn = self.pool.acquire().await?;
        self.get_in_tx(&mut conn, group).await
    }

    /// The pre-document history of a settings group, newest first. The
    /// event log remains the compatibility owner for older changes; rows
    /// written after document versioning began belong only to `document`.
    pub async fn revisions(&self, group: &str) -> Result<Vec<SettingsRevision>, SettingsError> {
        let entry = self
            .registry
            .entry(group)
            .ok_or(SettingsError::UnknownGroup)?;
        type Row = (
            i64,
            String,
            Option<String>,
            Option<String>,
            Option<String>,
            String,
            Option<String>,
        );
        // The boot backfill marks the boundary between the old event-log
        // history and document versions. The timestamp fallback handles a
        // database upgraded by an intermediate build that backfilled before
        // this marker was added.
        let boundary: Option<i64> = sqlx::query_scalar(
            "SELECT MIN(seq) FROM event_log
             WHERE entity_type = 'document' AND entity_id = ? AND event = 'document.backfilled'",
        )
        .bind(format!("settings:{group}"))
        .fetch_one(&self.pool)
        .await?;
        let first_document_at: Option<String> =
            sqlx::query_scalar("SELECT MIN(at) FROM document_version WHERE kind = ? AND id = ?")
                .bind(format!("settings:{group}"))
                .bind(group)
                .fetch_one(&self.pool)
                .await?;
        let rows: Vec<Row> = sqlx::query_as(
            r#"SELECT e.seq, e.at, e.actor, e.actor_kind, u.username, e.event, e.after
               FROM event_log e
               LEFT JOIN users u ON u.id = CASE WHEN e.actor LIKE 'agent:%'
                   THEN substr(e.actor, 7) ELSE e.actor END
               WHERE e.entity_type = 'settings' AND e.entity_id = ?
               ORDER BY e.seq"#,
        )
        .bind(group)
        .fetch_all(&self.pool)
        .await?;

        let mut version = 0_i64;
        let mut out = Vec::new();
        for (seq, at, author, stored_kind, actor_name, event, text) in rows {
            let before_documents = match boundary {
                Some(cutoff) => seq < cutoff,
                None => first_document_at
                    .as_ref()
                    .is_none_or(|first| at.as_str() < first.as_str()),
            };
            if !before_documents {
                continue;
            }
            let Some(verb) = event.strip_prefix("settings.") else {
                continue;
            };
            if !matches!(verb, "created" | "updated") {
                continue;
            }
            let Some(text) = text else {
                continue;
            };
            version += 1;
            let actor = author.unwrap_or_else(|| "system".to_owned());
            let data = serde_json::from_str(&text)
                .map(|value| entry.known((entry.upgrade)(value)))
                .map_err(|e| anyhow!("stored settings event corrupt: {e}"))?;
            let actor_kind = stored_kind.or_else(|| {
                Some(
                    match actor.as_str() {
                        "system" => "system",
                        "visitor" => "visitor",
                        s if s.starts_with("agent:") => "agent",
                        _ => "human",
                    }
                    .to_owned(),
                )
            });
            out.push(SettingsRevision {
                at,
                actor,
                actor_kind,
                actor_name,
                event: verb.to_owned(),
                version,
                data,
            });
        }
        out.reverse();
        Ok(out)
    }

    /// [`SettingsStore::get`] on the caller's connection or transaction.
    pub async fn get_in_tx(
        &self,
        conn: &mut SqliteConnection,
        group: &str,
    ) -> Result<(Value, i64), SettingsError> {
        let entry = self
            .registry
            .entry(group)
            .ok_or(SettingsError::UnknownGroup)?;
        let row: Option<(String, i64)> =
            sqlx::query_as(r#"SELECT value, version FROM settings WHERE "group" = ?"#)
                .bind(group)
                .fetch_optional(&mut *conn)
                .await?;
        match row {
            Some((value, version)) => Ok((
                entry.known((entry.upgrade)(
                    serde_json::from_str(&value)
                        .map_err(|e| anyhow!("stored settings corrupt: {e}"))?,
                )),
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
        // Validate before taking the write lock.
        let lang = self.base_lang().await?;
        self.validated(group, value.clone(), lang)?;
        // IMMEDIATE takes the write lock up front: reading `before` first in a
        // deferred transaction could fail with SQLITE_BUSY_SNAPSHOT, which
        // busy_timeout does not retry.
        let mut tx = crate::db::begin_write_in(&self.pool).await?;
        let new_version = self
            .put_in_tx(
                &mut tx,
                ctx,
                Some("settings.update"),
                group,
                value,
                expected_version,
            )
            .await?;
        tx.commit().await?;
        self.changed(group);
        Ok(new_version)
    }

    /// The write half of [`SettingsStore::put`] on the caller's transaction,
    /// so a kernel path (e.g. `notify::link`) can change a group and enqueue
    /// an outbox message atomically (AUDIT S3). Same validation, optimistic
    /// lock, revision and `settings.updated` event; `command` is recorded on
    /// the event. The caller must hold the write lock (a write earlier in
    /// `tx`, or `BEGIN IMMEDIATE`), commit, and then call
    /// [`SettingsStore::changed`].
    pub async fn put_in_tx(
        &self,
        tx: &mut SqliteConnection,
        ctx: &Ctx,
        command: Option<&str>,
        group: &str,
        value: Value,
        expected_version: i64,
    ) -> Result<i64, SettingsError> {
        let lang = base_lang_in(&mut *tx).await?;
        let (value, audit_values) = self.validated(group, value, lang)?;
        let text = serde_json::to_string(&value).map_err(|e| anyhow!(e))?;
        let now = crate::clock::to_db(ctx.clock.now());
        let new_version = expected_version + 1;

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
        if let Some(kind) = crate::document::settings_kind(group) {
            let w = crate::document::DocWrite {
                kind,
                id: group,
                version: new_version,
                body: &value,
                ops: None,
            };
            crate::document::record_in(tx, ctx, w).await?;
        }
        // The settings write above already holds the write lock, so the
        // chain cannot fork between reading its tip and appending.
        let before = before
            .map(|t| serde_json::from_str::<Value>(&t))
            .transpose()
            .map_err(|e| anyhow!("stored settings corrupt: {e}"))?;
        eventlog::append(tx, ctx, command, {
            let (before, after, changed) =
                eventlog::safe_payload(audit_values, before, Some(value));
            NewEvent {
                entity_type: "settings",
                entity_id: group,
                event: "settings.updated",
                before,
                after,
                changed,
            }
        })
        .await?;
        Ok(new_version)
    }

    /// The stored version of `group` as seen by `tx` (0 if never saved).
    pub async fn version_in_tx(
        &self,
        tx: &mut SqliteConnection,
        group: &str,
    ) -> Result<i64, SettingsError> {
        let v: Option<i64> =
            sqlx::query_scalar(r#"SELECT version FROM settings WHERE "group" = ?"#)
                .bind(group)
                .fetch_optional(&mut *tx)
                .await?;
        Ok(v.unwrap_or(0))
    }

    /// Announces a committed change of `group` (after `put_in_tx`'s commit).
    pub fn changed(&self, group: &str) {
        self.bus.emit(Event::SettingsChanged {
            group: group.to_string(),
        });
    }

    /// Validates `value` for `group` exactly as a save would and returns the
    /// value a save would store. Writes nothing (changeset simulation).
    pub fn check(&self, group: &str, value: Value, lang: Lang) -> Result<Value, SettingsError> {
        self.validated(group, value, lang).map(|(v, _)| v)
    }

    /// Normalises and validates `value` for `group`: the JSON Schema, then
    /// the typed struct. Returns the normalised value and the group's audit
    /// allowlist.
    fn validated(
        &self,
        group: &str,
        value: Value,
        lang: Lang,
    ) -> Result<(Value, &'static [&'static str]), SettingsError> {
        let entry = self
            .registry
            .entry(group)
            .ok_or(SettingsError::UnknownGroup)?;
        let value = normalize_strings((entry.upgrade)(value), lang);
        let mut errors = FieldErrors::default();
        for err in entry.validator.iter_errors(&value) {
            errors.insert(
                err.instance_path().to_string(),
                keyword_code(err.kind().keyword()).to_owned(),
                err.to_string(),
            );
        }
        if errors.is_empty()
            && let Err(e) = (entry.typed_check)(&value, self.registry.country)
        {
            errors = e;
        }
        if !errors.is_empty() {
            return Err(SettingsError::Invalid(errors));
        }
        Ok((value, entry.audit_values))
    }
}
