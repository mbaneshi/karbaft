//! The catalogue: every table from `sqlite_schema` and `pragma table_info`,
//! joined with the entity registry, classified and masked.
//!
//! **Masking is safe by default (ruling 1).** A column is visible only when
//! something declares it non-personal:
//! - an entity's fields: only those in its `AUDIT_VALUES`; the row's own
//!   bookkeeping columns (`id`, `version`, times, actors) are visible, and
//!   `search_key` only when the title field is;
//! - kernel tables: the static [`RULES`] below list the visible and the
//!   hidden columns; every other column of a listed table is masked;
//! - any other table: read-only and masked entirely.
//!
//! Hidden columns (`users.password_hash`, `sessions.token_hash`, `setup_link.token_hash`,
//! `notify_link_codes.code`, `chat_link.token_hash`,
//! `chat_link.external_ref`, `chat_link_code.code_hash`, `user_code.code_hash` and the other
//! codes and tokens of [`RULES`]) are never read by browse, reveal or export, and the query box
//! reads them as NULL.

use super::types::{Column, ColumnKind, ForeignKey, Mask, Table, TableClass};
use super::value::ident;
use karb_core::entity::EntityDef;
use serde_json::Value;
use sqlx::{AssertSqlSafe, SqlitePool};
use std::sync::Arc;

/// A static rule for a table outside the entity registry.
struct Rule {
    table: &'static str,
    class: TableClass,
    owner_screen: Option<&'static str>,
    /// Declared non-personal; everything else is masked.
    visible: &'static [&'static str],
    /// Never shown, not even by reveal, export or the query box.
    hidden: &'static [&'static str],
}

const fn rule(
    table: &'static str,
    class: TableClass,
    owner_screen: Option<&'static str>,
    visible: &'static [&'static str],
    hidden: &'static [&'static str],
) -> Rule {
    Rule {
        table,
        class,
        owner_screen,
        visible,
        hidden,
    }
}

use TableClass::{Infrastructure as Infra, Personal};

/// Ruling 1's per-table rules for the kernel's own tables.
const RULES: &[Rule] = &[
    rule(
        "users",
        Personal,
        Some("/account"),
        &["id", "created_at", "kind", "active"],
        &["password_hash"],
    ),
    rule(
        "sessions",
        Infra,
        Some("/account"),
        &["user_id", "created_at", "expires_at"],
        &["token_hash"],
    ),
    rule(
        "setup_link",
        Infra,
        None,
        &["user_id", "expires_at", "redeemed_at"],
        &["token_hash"],
    ),
    rule("roles", Infra, None, &["id", "name", "perms"], &[]),
    rule("user_roles", Infra, None, &["user_id", "role_id"], &[]),
    rule(
        "settings",
        Infra,
        Some("/settings"),
        &["group", "version", "updated_by", "updated_at"],
        &[],
    ),
    rule(
        "revisions",
        Infra,
        None,
        &["id", "entity", "entity_id", "version", "author", "at"],
        &[],
    ),
    rule(
        "audit",
        Infra,
        None,
        &["id", "actor", "action", "entity", "entity_id", "at"],
        &[],
    ),
    rule(
        "event_log",
        Infra,
        None,
        &[
            "seq",
            "id",
            "at",
            "actor",
            "actor_kind",
            "command",
            "entity_type",
            "entity_id",
            "event",
            "prev_hash",
            "hash",
            "cause",
            "changed",
        ],
        &[],
    ),
    rule(
        "site_modules",
        Infra,
        None,
        &["module", "enabled", "reason", "updated_at"],
        &[],
    ),
    rule(
        "outbox",
        Personal,
        Some("/outbox"),
        &[
            "id",
            "channel",
            "status",
            "attempts",
            "next_at",
            "created_at",
            "sent_at",
            "provider",
            "provider_code",
            "delivery",
            "delivery_asked_at",
        ],
        &[],
    ),
    rule(
        "notify_link_codes",
        Infra,
        None,
        &["expires_at", "used_at", "misses"],
        &["code"],
    ),
    // Chat link: the token and code hashes are credentials (a code's hash
    // falls to a 10^6 search), and `external_ref` names the person on a
    // third-party service.
    rule(
        "chat_link",
        Personal,
        Some("/account"),
        &[
            "id",
            "user_id",
            "created_at",
            "expires_at",
            "revoked_at",
            "last_used_at",
        ],
        &["token_hash", "external_ref"],
    ),
    rule(
        "user_code",
        Infra,
        None,
        &["purpose", "user_id", "sent_at", "expires_at", "attempts"],
        &["code_hash"],
    ),
    rule(
        "chat_link_code",
        Infra,
        None,
        &["user_id", "expires_at", "used_at"],
        &["code_hash"],
    ),
    // Inbound provider events: the raw body is what a person sent, so it stays hidden here; the
    // retention sweep empties it after seven days.
    rule(
        "inbound_event",
        Personal,
        None,
        &["id", "provider", "received_at", "status"],
        &["account", "event_id", "body"],
    ),
    rule(
        "changeset",
        Infra,
        Some("/agent"),
        &[
            "id",
            "status",
            "proposed_by",
            "conversation_id",
            "created_at",
            "decided_at",
            "decided_by",
        ],
        &[],
    ),
    rule(
        "agent_message",
        Personal,
        Some("/agent"),
        &["conversation_id", "owner", "seq", "role", "at"],
        &[],
    ),
    // AI telemetry: numbers and names only, never prompt or reply text.
    rule(
        "ai_invocation",
        Infra,
        Some("/usage"),
        &[
            "id",
            "at",
            "turn_ref",
            "call_index",
            "conversation_id",
            "actor_sub",
            "agent_sub",
            "provider",
            "model",
            "prompt_tokens",
            "completion_tokens",
            "cached_tokens",
            "reasoning_tokens",
            "estimated_cost_rial",
            "actual_cost_rial",
            "list_price_rial",
            "customer_charge_rial",
            "currency",
            "latency_ms",
            "status",
            "error_category",
            "tool_call_names",
            "images",
        ],
        &[],
    ),
    rule(
        "bot_turn",
        Infra,
        Some("/agent"),
        &[
            "key",
            "conversation_id",
            "state",
            "reply_seq",
            "changeset_id",
            "at",
        ],
        &[],
    ),
    rule("heartbeat", Infra, None, &["id", "at"], &[]),
    rule("record_language", Infra, None, &["target_id", "lang"], &[]),
    rule(
        "translation",
        Infra,
        None,
        &[
            "target_type",
            "target_id",
            "lang",
            "published",
            "updated_at",
        ],
        &[],
    ),
    rule(
        "wallet",
        Infra,
        Some("/wallet"),
        &["id", "balance_rial", "held_rial", "version", "created_at"],
        &[],
    ),
    rule(
        "wallet_hold",
        Infra,
        Some("/wallet"),
        &[
            "id",
            "at",
            "amount_rial",
            "capability",
            "ref",
            "state",
            "expires_at",
            "free",
            "settled_at",
        ],
        &[],
    ),
    rule(
        "ledger_entry",
        Infra,
        Some("/wallet"),
        &[
            "id",
            "at",
            "kind",
            "amount_rial",
            "capability",
            "provider",
            "unit",
            "quantity",
            "ref",
            "hold_id",
            "actor",
        ],
        &[],
    ),
    rule(
        "wallet_price_list",
        Infra,
        Some("/usage"),
        &["id", "value", "version", "updated_by", "updated_at"],
        &[],
    ),
    rule(
        "payment_intent",
        Infra,
        Some("/wallet"),
        &[
            "id",
            "at",
            "amount_rial",
            "ref",
            "provider",
            "track_id",
            "state",
            "verified_at",
            "purpose",
        ],
        &[],
    ),
    // #92: plans, purchases and entitlements. The end user's subject id and
    // the refund note stay masked.
    rule(
        "plan",
        Infra,
        Some("/plans"),
        &[
            "id",
            "slug",
            "name",
            "description",
            "price_rial",
            "duration_days",
            "quotas",
            "active",
            "position",
            "version",
            "created_at",
            "updated_at",
        ],
        &[],
    ),
    rule(
        "plan_purchase",
        Personal,
        Some("/plans"),
        &[
            "id",
            "at",
            "plan_id",
            "plan_name",
            "amount_rial",
            "duration_days",
            "quotas",
            "intent_id",
            "receipt_no",
            "paid_at",
            "ref_number",
            "refund_rial",
            "refunded_at",
            "refunded_by",
            "einvoice_ref",
        ],
        &[],
    ),
    rule(
        "entitlement",
        Personal,
        Some("/plans"),
        &[
            "id",
            "plan_id",
            "purchase_id",
            "quotas",
            "starts_at",
            "expires_at",
            "revoked_at",
        ],
        &[],
    ),
    rule(
        "pageview_daily",
        Infra,
        Some("/analytics"),
        &["day", "path", "referrer_host", "views"],
        &[],
    ),
    // Codes and tokens of tables with nothing else declared: the rest stays masked.
    rule(
        "appointments_hold_code",
        Personal,
        None,
        &[],
        &["code_hash"],
    ),
    rule("crm_offer", Personal, None, &[], &["token"]),
    rule("end_user_code", Personal, None, &[], &["code_hash"]),
    rule("end_user_session", Personal, None, &[], &["token_hash"]),
    rule("engine_run", Personal, None, &[], &["lease_token"]),
    rule("mcp_key", Personal, None, &[], &["token_hash"]),
    rule("storage_share", Personal, None, &[], &["token_hash"]),
    rule(
        "_sqlx_migrations",
        Infra,
        None,
        &[
            "version",
            "description",
            "installed_on",
            "success",
            "checksum",
            "execution_time",
        ],
        &[],
    ),
];

/// Bazdid's tables (ruling 8) are infrastructure; their columns are not
/// declared here yet, so they stay masked until they are.
const INFRA_PREFIXES: &[&str] = &["visit_"];

/// Entity bookkeeping columns, visible on every entity table.
const ENTITY_VISIBLE: &[&str] = &[
    "id",
    "version",
    "created_at",
    "updated_at",
    "created_by",
    "updated_by",
];

/// `(table, column)` pairs that are never shown anywhere, for the query
/// box's authorizer.
/// Masked everywhere else (revealed with its trace, exported by the right),
/// and NULL in the query box.
const NOT_IN_QUERY: &[(&str, &str)] = &[("outbox", "body")];

/// What the query box reads as NULL: the hidden columns and [`NOT_IN_QUERY`].
pub fn not_in_query() -> impl Iterator<Item = (&'static str, &'static str)> {
    hidden_pairs().chain(NOT_IN_QUERY.iter().copied())
}

pub(crate) fn hidden_pairs() -> impl Iterator<Item = (&'static str, &'static str)> {
    RULES
        .iter()
        .flat_map(|r| r.hidden.iter().map(move |c| (r.table, *c)))
}

/// Where a column's value comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// A real column.
    Physical(String),
    /// A top-level field of an entity's `data` JSON.
    DataField(String),
}

/// One column, with how to read it.
#[derive(Debug, Clone)]
pub struct ColumnSpec {
    pub column: Column,
    pub source: Source,
}

impl ColumnSpec {
    /// The SQL expression for sort and filter; `None` when the field name
    /// is not a plain identifier (never put in a JSON path).
    pub(crate) fn expr(&self) -> Option<String> {
        match &self.source {
            Source::Physical(c) => Some(ident(c)),
            Source::DataField(f) => is_plain(f).then(|| format!("json_extract(\"data\", '$.{f}')")),
        }
    }
}

fn is_plain(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// One table with everything browse needs.
#[derive(Clone)]
pub struct TableSpec {
    pub name: String,
    pub label: Option<String>,
    pub class: TableClass,
    pub entity: Option<Arc<EntityDef>>,
    pub owner_screen: Option<String>,
    /// The key columns: one visible primary-key column, else `rowid`, or a
    /// visible composite key for a `WITHOUT ROWID` table. Empty when no
    /// key can be shown (such a table lists no rows).
    pub key: Vec<String>,
    /// For a composite key (more than one column), the key text is a JSON
    /// array; otherwise the value itself.
    pub columns: Vec<ColumnSpec>,
    pub rows: Option<i64>,
}

impl TableSpec {
    pub fn column(&self, name: &str) -> Option<&ColumnSpec> {
        self.columns.iter().find(|c| c.column.name == name)
    }

    /// The contract form; `editable` is decided by the caller (it knows
    /// the actor's permissions).
    pub fn to_table(&self, editable: bool) -> Table {
        Table {
            name: self.name.clone(),
            label: self.label.clone(),
            class: self.class,
            entity_type: self.entity.as_ref().map(|d| d.type_.clone()),
            text: self.entity.as_ref().and_then(|d| {
                d.schema
                    .get("x-description")
                    .and_then(serde_json::Value::as_str)
                    .map(str::to_owned)
            }),
            editable: editable && self.class == TableClass::Entity,
            owner_screen: self.owner_screen.clone(),
            rows: self.rows,
            columns: self.columns.iter().map(|c| c.column.clone()).collect(),
        }
    }

    /// Whether the key columns' values are integers (`rowid` or an
    /// `INTEGER` column), so a key text is bound as a number.
    pub(crate) fn key_is_integer(&self, i: usize) -> bool {
        let k = &self.key[i];
        k == "rowid"
            || self
                .column(k)
                .is_some_and(|c| c.column.kind == ColumnKind::Integer)
    }
}

fn kind_of_sql(sql_type: &str, name: &str) -> ColumnKind {
    let t = sql_type.to_ascii_uppercase();
    if t.contains("INT") {
        ColumnKind::Integer
    } else if t.contains("REAL") || t.contains("FLOA") || t.contains("DOUB") {
        ColumnKind::Real
    } else if t.contains("BLOB") {
        ColumnKind::Blob
    } else if name == "at" || name.ends_with("_at") || name == "installed_on" {
        ColumnKind::Datetime
    } else {
        ColumnKind::Text
    }
}

/// The kind of an entity field from its JSON Schema (looking through
/// `Option`'s `anyOf`/`type: [.., "null"]`).
fn kind_of_schema(prop: &Value) -> ColumnKind {
    let mut types: Vec<&str> = Vec::new();
    match prop.get("type") {
        Some(Value::String(s)) => types.push(s),
        Some(Value::Array(a)) => types.extend(a.iter().filter_map(Value::as_str)),
        _ => {}
    }
    for k in ["anyOf", "oneOf"] {
        if let Some(alts) = prop.get(k).and_then(Value::as_array) {
            for a in alts {
                if let Some(t) = a.get("type").and_then(Value::as_str) {
                    types.push(t);
                } else if a.get("$ref").is_some() {
                    types.push("object");
                }
            }
        }
    }
    if prop.get("$ref").is_some() {
        types.push("object");
    }
    let format = prop.get("format").and_then(Value::as_str);
    match types.into_iter().find(|t| *t != "null") {
        Some("integer") => ColumnKind::Integer,
        Some("number") => ColumnKind::Real,
        Some("boolean") => ColumnKind::Boolean,
        Some("object") | Some("array") => ColumnKind::Json,
        Some("string") if matches!(format, Some("date-time")) => ColumnKind::Datetime,
        _ => ColumnKind::Text,
    }
}

fn nullable_in_schema(schema: &Value, field: &str) -> bool {
    !schema
        .get("required")
        .and_then(Value::as_array)
        .is_some_and(|r| r.iter().any(|v| v.as_str() == Some(field)))
}

struct PhysColumn {
    name: String,
    sql_type: String,
    notnull: bool,
    pk: i64,
}

async fn table_names(pool: &SqlitePool) -> anyhow::Result<Vec<(String, bool)>> {
    // `pragma_table_list.wr` marks WITHOUT ROWID tables (SQLite 3.37+).
    let rows: Vec<(String, i64)> = sqlx::query_as(
        "SELECT s.name, COALESCE(t.wr, 0) FROM sqlite_schema s
         LEFT JOIN pragma_table_list t ON t.name = s.name AND t.schema = 'main'
         WHERE s.type = 'table' AND s.name NOT LIKE 'sqlite\\_%' ESCAPE '\\'
         ORDER BY s.name",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|(n, wr)| (n, wr != 0)).collect())
}

async fn physical_columns(pool: &SqlitePool, table: &str) -> anyhow::Result<Vec<PhysColumn>> {
    let rows: Vec<(String, String, i64, i64)> =
        sqlx::query_as("SELECT name, type, \"notnull\", pk FROM pragma_table_info(?) ORDER BY cid")
            .bind(table)
            .fetch_all(pool)
            .await?;
    Ok(rows
        .into_iter()
        .map(|(name, sql_type, notnull, pk)| PhysColumn {
            name,
            sql_type,
            notnull: notnull != 0,
            pk,
        })
        .collect())
}

async fn foreign_keys(pool: &SqlitePool, table: &str) -> anyhow::Result<Vec<(String, ForeignKey)>> {
    let rows: Vec<(String, String, Option<String>)> =
        sqlx::query_as("SELECT \"from\", \"table\", \"to\" FROM pragma_foreign_key_list(?)")
            .bind(table)
            .fetch_all(pool)
            .await?;
    Ok(rows
        .into_iter()
        .map(|(from, t, to)| {
            (
                from,
                ForeignKey {
                    table: t,
                    // `REFERENCES t` without a column means its primary key.
                    column: to.unwrap_or_else(|| "id".to_owned()),
                },
            )
        })
        .collect())
}

/// Builds the whole catalogue. `entities` is the registry's entity list.
pub async fn catalogue(
    pool: &SqlitePool,
    entities: &[Arc<EntityDef>],
) -> anyhow::Result<Vec<TableSpec>> {
    let mut out = Vec::new();
    for (name, without_rowid) in table_names(pool).await? {
        out.push(spec_of(pool, entities, &name, without_rowid).await?);
    }
    Ok(out)
}

/// One table by name; `None` when it does not exist.
pub async fn table(
    pool: &SqlitePool,
    entities: &[Arc<EntityDef>],
    name: &str,
) -> anyhow::Result<Option<TableSpec>> {
    for (n, without_rowid) in table_names(pool).await? {
        if n == name {
            return Ok(Some(spec_of(pool, entities, &n, without_rowid).await?));
        }
    }
    Ok(None)
}

async fn spec_of(
    pool: &SqlitePool,
    entities: &[Arc<EntityDef>],
    name: &str,
    without_rowid: bool,
) -> anyhow::Result<TableSpec> {
    let phys = physical_columns(pool, name).await?;
    let fks = foreign_keys(pool, name).await?;
    let entity = entities.iter().find(|d| d.table == name).cloned();
    let rule = RULES.iter().find(|r| r.table == name);
    let (class, owner_screen) = match (&entity, rule) {
        (Some(_), _) => (TableClass::Entity, None),
        (None, Some(r)) => (r.class, r.owner_screen.map(str::to_owned)),
        (None, None) if INFRA_PREFIXES.iter().any(|p| name.starts_with(p)) => (Infra, None),
        (None, None) => (Personal, None),
    };
    let mask_of = |col: &str| -> Mask {
        if let Some(def) = &entity {
            if ENTITY_VISIBLE.contains(&col)
                || (col == "search_key" && def.audit_values.contains(&def.title_field))
            {
                Mask::Visible
            } else {
                Mask::Masked
            }
        } else if let Some(r) = rule {
            if r.hidden.contains(&col) {
                Mask::Hidden
            } else if r.visible.contains(&col) {
                Mask::Visible
            } else {
                Mask::Masked
            }
        } else {
            Mask::Masked
        }
    };
    let mut columns = Vec::new();
    for p in &phys {
        if entity.is_some() && p.name == "data" {
            // Expanded below into one column per declared field.
            if let Some(def) = &entity {
                columns.extend(data_columns(def));
            }
            continue;
        }
        let mask = mask_of(&p.name);
        let kind = kind_of_sql(&p.sql_type, &p.name);
        columns.push(ColumnSpec {
            column: Column {
                name: p.name.clone(),
                label: None,
                sql_type: p.sql_type.clone(),
                kind,
                nullable: !p.notnull && p.pk == 0,
                primary_key: p.pk > 0,
                mask,
                sortable: mask == Mask::Visible && kind != ColumnKind::Blob,
                foreign_key: fks
                    .iter()
                    .find(|(from, _)| *from == p.name)
                    .map(|(_, fk)| fk.clone()),
            },
            source: Source::Physical(p.name.clone()),
        });
    }
    let mut pk: Vec<&PhysColumn> = phys.iter().filter(|p| p.pk > 0).collect();
    pk.sort_by_key(|p| p.pk);
    let pk_visible = !pk.is_empty() && pk.iter().all(|p| mask_of(&p.name) == Mask::Visible);
    let key = if pk.len() == 1 && pk_visible {
        vec![pk[0].name.clone()]
    } else if !without_rowid {
        vec!["rowid".to_owned()]
    } else if pk_visible {
        pk.iter().map(|p| p.name.clone()).collect()
    } else {
        Vec::new()
    };
    let rows: Option<i64> = sqlx::query_scalar(AssertSqlSafe(format!(
        "SELECT COUNT(*) FROM {}",
        ident(name)
    )))
    .fetch_one(pool)
    .await
    .ok();
    Ok(TableSpec {
        name: name.to_owned(),
        label: entity.as_ref().map(|d| d.label_plural.clone()),
        class,
        entity,
        owner_screen,
        key,
        columns,
        rows,
    })
}

/// `data.<field>` columns from the entity's schema, in schema order.
fn data_columns(def: &EntityDef) -> Vec<ColumnSpec> {
    let Some(props) = def.schema.get("properties").and_then(Value::as_object) else {
        return Vec::new();
    };
    props
        .iter()
        .map(|(field, prop)| {
            let visible = def.audit_values.iter().any(|a| a == field);
            let mask = if visible { Mask::Visible } else { Mask::Masked };
            let kind = kind_of_schema(prop);
            ColumnSpec {
                column: Column {
                    name: format!("data.{field}"),
                    label: prop
                        .get("x-label")
                        .or_else(|| prop.get("title"))
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                    sql_type: "JSON".to_owned(),
                    kind,
                    nullable: nullable_in_schema(&def.schema, field),
                    primary_key: false,
                    mask,
                    sortable: visible && is_plain(field) && kind != ColumnKind::Json,
                    foreign_key: None,
                },
                source: Source::DataField(field.clone()),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn schema_kinds() {
        assert_eq!(
            kind_of_schema(&json!({"type": "integer"})),
            ColumnKind::Integer
        );
        assert_eq!(
            kind_of_schema(&json!({"type": ["string", "null"]})),
            ColumnKind::Text
        );
        assert_eq!(
            kind_of_schema(&json!({"anyOf": [{"type": "boolean"}, {"type": "null"}]})),
            ColumnKind::Boolean
        );
        assert_eq!(
            kind_of_schema(&json!({"type": "string", "format": "date-time"})),
            ColumnKind::Datetime
        );
        assert_eq!(
            kind_of_schema(&json!({"$ref": "#/$defs/X"})),
            ColumnKind::Json
        );
    }

    #[test]
    fn rules_hide_the_secrets() {
        let hidden: Vec<_> = hidden_pairs().collect();
        assert!(hidden.contains(&("users", "password_hash")));
        assert!(hidden.contains(&("sessions", "token_hash")));
        assert!(hidden.contains(&("setup_link", "token_hash")));
        assert!(hidden.contains(&("chat_link", "token_hash")));
        assert!(hidden.contains(&("chat_link", "external_ref")));
        assert!(hidden.contains(&("chat_link_code", "code_hash")));
        // users.username is personal: masked, never declared visible.
        let users = RULES.iter().find(|r| r.table == "users").unwrap();
        assert!(!users.visible.contains(&"username"));
        let log = RULES.iter().find(|r| r.table == "event_log").unwrap();
        assert!(!log.visible.contains(&"before") && !log.visible.contains(&"after"));
        let outbox = RULES.iter().find(|r| r.table == "outbox").unwrap();
        assert!(!outbox.visible.contains(&"body"));
    }

    #[test]
    fn record_language_is_plain_infrastructure() {
        // Ids and language codes only (ADR 0028): nothing personal to mask.
        let r = RULES
            .iter()
            .find(|r| r.table == "record_language")
            .expect("record_language has a rule");
        assert!(matches!(r.class, TableClass::Infrastructure));
        assert_eq!(r.visible, ["target_id", "lang"]);
        assert!(r.hidden.is_empty());
    }
}
