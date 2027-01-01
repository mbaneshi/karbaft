//! Schema-driven settings: each group is a Rust struct whose JSON Schema (with
//! UI metadata) drives the dashboard form, validation and storage.

pub mod commands;
pub mod languages;

use crate::command::{CommandError, FieldErrors};
use crate::ctx::Ctx;
use crate::eventlog::{self, NewEvent};
use crate::events::{Bus, Event};
use crate::money::Currency;
use crate::text::Lang;
use crate::types::phone::Country;
use crate::validate::{keyword_code, normalize_strings};
use anyhow::anyhow;
use schemars::JsonSchema;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use sqlx::{SqliteConnection, SqlitePool};
use std::any::TypeId;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::{LazyLock, Mutex, PoisonError};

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
    /// Keys this group had once and drops at its next save, as
    /// [`crate::entity::Entity::RETIRED`]: named one version after the field
    /// left the type.
    const RETIRED: &'static [&'static str] = &[];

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
    /// See [`SettingsGroup::RETIRED`].
    retired: &'static [&'static str],
    /// A module's group says here whether its module is on.
    on: Option<Box<dyn Fn() -> bool + Send + Sync>>,
    /// The type whose registration takes this entry's place (`keep_place`).
    held: Option<TypeId>,
}

impl Entry {
    fn shown(&self) -> bool {
        self.on.as_ref().is_none_or(|on| on())
    }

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

    /// Takes the keys the type does not have off the stored value and off
    /// what is about to replace it, and answers those the new row keeps: as
    /// [`crate::entity::EntityDef`] does for a record.
    fn set_aside(&self, stored: &mut Value, input: &mut Value) -> serde_json::Map<String, Value> {
        let mut kept = serde_json::Map::new();
        let closed = matches!(
            self.schema.get("additionalProperties"),
            None | Some(Value::Bool(false))
        );
        let (true, Some(known), Some(stored), Some(input)) = (
            closed,
            self.schema["properties"].as_object(),
            stored.as_object_mut(),
            input.as_object_mut(),
        ) else {
            return kept;
        };
        input.retain(|key, _| !self.retired.contains(&key.as_str()));
        stored.retain(|key, value| {
            if known.contains_key(key) {
                return true;
            }
            input.remove(key);
            if !self.retired.contains(&key.as_str()) {
                kept.insert(key.clone(), value.take());
            }
            false
        });
        kept
    }
}

fn warn_left_out(group: &str, key: &str) -> bool {
    tracing::warn!(group, key, "unknown stored setting left out");
    false
}

/// The schema of a group, built once: building it costs more than
/// reading the group's row, and every public page reads one.
fn schema_of<G: SettingsGroup>() -> anyhow::Result<Arc<Value>> {
    static BUILT: LazyLock<Mutex<HashMap<TypeId, Arc<Value>>>> = LazyLock::new(Default::default);
    // A poisoned lock still holds whole entries: each is put in one call.
    let mut built = BUILT.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(schema) = built.get(&TypeId::of::<G>()) {
        return Ok(schema.clone());
    }
    let schema = Arc::new(serde_json::to_value(schemars::schema_for!(G))?);
    built.insert(TypeId::of::<G>(), schema.clone());
    Ok(schema)
}

/// A stored group as its type reads it: a key the type does not have, which
/// a save keeps for a newer version, is left out, so a type that refuses one
/// still reads.
pub fn typed_group<G: SettingsGroup>(value: Value) -> anyhow::Result<G> {
    let mut value = G::upgrade(value);
    if let Some(row) = value.as_object_mut() {
        let schema = schema_of::<G>()?;
        let known = |key: &str| schema["properties"].get(key).is_some();
        // A newer version's row still holds fields this one has. A value with
        // none of them is something else: it is read as it stands, so a group
        // that refuses unknown keys says it cannot read it instead of taking
        // its defaults for the site's choice.
        if row.keys().any(|key| known(key)) {
            row.retain(|key, _| known(key));
        }
    }
    Ok(serde_json::from_value(value)?)
}

#[derive(Default)]
pub struct Registry {
    entries: Vec<Entry>,
    /// The entry registered last: the one `owned` speaks of.
    last: usize,
    /// The config's `country`, for the groups that check a phone number.
    pub country: Country,
}

impl Registry {
    pub fn new() -> Registry {
        Registry::default()
    }

    /// Says where a program's group stands in the list: the module that declares `G`
    /// registers it into this place.
    pub fn keep_place<G: SettingsGroup>(&mut self) {
        self.register::<G>();
        self.entries[self.last].held = Some(TypeId::of::<G>());
    }

    pub fn register<G: SettingsGroup>(&mut self) {
        let at = self.entries.iter().position(|e| e.group == G::GROUP);
        let free = at.is_none_or(|i| self.entries[i].held == Some(TypeId::of::<G>()));
        assert!(free, "two settings groups named {}", G::GROUP);
        let schema = serde_json::to_value(schemars::schema_for!(G)).expect("schema serializes");
        let validator = jsonschema::validator_for(&schema).expect("generated schema is valid");
        let default = serde_json::to_value(G::default()).expect("default serializes");
        for name in G::RETIRED {
            let used = schema["properties"].get(name).is_some();
            assert!(!used, "{}: {name:?} is retired and a field", G::GROUP);
        }
        let entry = Entry {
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
            retired: G::RETIRED,
            on: None,
            held: None,
        };
        self.last = at.unwrap_or(self.entries.len());
        match at {
            Some(i) => self.entries[i] = entry,
            None => self.entries.push(entry),
        }
    }

    /// A group whose place is kept and that no part has declared since.
    pub(crate) fn unfilled(&self) -> Option<&'static str> {
        let held = self.entries.iter().find(|e| e.held.is_some());
        held.map(|e| e.group)
    }

    /// The last group is a module's: closed while `on` says no; its row stays.
    pub(crate) fn owned(&mut self, on: impl Fn() -> bool + Send + Sync + 'static) {
        if let Some(e) = self.entries.get_mut(self.last) {
            e.on = Some(Box::new(on));
        }
    }

    /// `{ "groups": [ { "group", "label", "schema" } ] }` in registration order.
    pub fn schemas(&self) -> Value {
        let groups: Vec<Value> = self
            .entries
            .iter()
            .filter(|e| e.listed && e.shown())
            .map(|e| json!({ "group": e.group, "label": e.label, "schema": e.schema }))
            .collect();
        json!({ "groups": groups })
    }

    /// A stored value as a copy of the site gives it: upgraded, and without
    /// the keys this build's type does not have.
    pub fn known_only(&self, group: &str, value: Value) -> Value {
        let Some(e) = self.entries.iter().find(|e| e.group == group) else {
            return value;
        };
        let mut value = (e.upgrade)(value);
        crate::record_type::known_only(&e.schema, &mut value);
        value
    }

    fn entry(&self, group: &str) -> Option<&Entry> {
        self.entries.iter().find(|e| e.group == group && e.shown())
    }
}

pub use crate::base_lang::base_lang_in;
pub use crate::site_facts::{country_in, currency_in, messages_go_out, mobile_in, zone_in};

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
    if country == Country::Ir {
        sqlx::query(r#"DELETE FROM settings WHERE "group" = 'country'"#)
            .execute(pool)
            .await?;
        return Ok(());
    }
    sqlx::query(
        r#"INSERT INTO settings ("group", value, version) VALUES ('country', ?, 1)
           ON CONFLICT("group") DO UPDATE SET value = excluded.value"#,
    )
    .bind(serde_json::json!({"code": country, "sms": sms}).to_string())
    .execute(pool)
    .await?;
    Ok(())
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

/// [`crate::site_facts::Site::ensure_rial`], reading the currency itself.
pub async fn ensure_rial(conn: &mut SqliteConnection) -> Result<(), CommandError> {
    crate::site_facts::rial_only(currency_in(conn).await?)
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
    let stored = match crate::site_facts::stored_currency(&mut conn).await? {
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

    /// The default of a registered group, as stored JSON.
    pub(crate) fn default_of(&self, group: &str) -> Option<Value> {
        self.registry.entry(group).map(|e| e.default.clone())
    }

    /// What `value` breaks of a registered group's schema, one line each.
    pub(crate) fn schema_problems(&self, group: &str, value: &Value) -> Vec<String> {
        let Some(e) = self.registry.entry(group) else {
            return Vec::new();
        };
        crate::validate::schema_errors(&e.validator, value)
            .into_iter()
            .map(|(p, _, m)| format!("{p}: {m}"))
            .collect()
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
        typed_group(value)
    }

    /// Only `settings.update` calls this; `Commands` owns the permission check.
    pub(crate) async fn put(
        &self,
        ctx: &Ctx,
        group: &str,
        value: Value,
        expected_version: i64,
    ) -> Result<i64, SettingsError> {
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
        let entry = self
            .registry
            .entry(group)
            .ok_or(SettingsError::UnknownGroup)?;
        let before: Option<String> =
            sqlx::query_scalar(r#"SELECT value FROM settings WHERE "group" = ?"#)
                .bind(group)
                .fetch_optional(&mut *tx)
                .await?;
        let mut before = before
            .map(|t| serde_json::from_str::<Value>(&t))
            .transpose()
            .map_err(|e| anyhow!("stored settings corrupt: {e}"))?;
        // Keys of the stored value that the type, after its own upgrade, does
        // not have stay on the row; history, the check and the event do not
        // see them.
        let mut value = value;
        let kept = match &before {
            Some(row) => entry.set_aside(&mut (entry.upgrade)(row.clone()), &mut value),
            None => serde_json::Map::new(),
        };
        if let Some(row) = before.as_mut().and_then(Value::as_object_mut) {
            row.retain(|key, _| !kept.contains_key(key));
        }
        let (value, audit_values) = self.validated(group, value, lang)?;
        let text = serde_json::to_string(&value).map_err(|e| anyhow!(e))?;
        let mut whole = value.clone();
        if let Some(whole) = whole.as_object_mut() {
            for (key, value) in kept {
                whole.entry(key).or_insert(value);
            }
        }
        let whole = serde_json::to_string(&whole).map_err(|e| anyhow!(e))?;
        let now = crate::clock::to_db(ctx.clock.now());
        let new_version = expected_version + 1;

        let affected = if expected_version == 0 {
            sqlx::query(
                r#"INSERT INTO settings ("group", value, version, updated_by, updated_at)
                   VALUES (?, ?, 1, ?, ?) ON CONFLICT("group") DO NOTHING"#,
            )
            .bind(group)
            .bind(&whole)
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
            .bind(&whole)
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
