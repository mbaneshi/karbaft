//! Daftar, the data dashboard: the API contract.
//!
//! Types only, frozen in W0 so the backend lane (D) and the UI lane (D2)
//! build against the same shapes. No route is mounted yet; lane D adds the
//! handlers to [`routes`] in this file. Spec:
//! `docs/superpowers/specs/2026-12-08-three-boxes-dashboard-kit-design.md`,
//! Part 4 and rulings 1–5. TypeScript mirror:
//! `web/dashboard/src/lib/api/daftar.ts`.
//!
//! Routes (signed-in, relative to `/v1`):
//!
//! | Method and path | Request | Response | Permission |
//! |---|---|---|---|
//! | `GET /daftar/tables` | | [`Catalogue`] | signed in |
//! | `GET /daftar/tables/{table}/rows` | [`BrowseQuery`] | [`BrowsePage`] | signed in |
//! | `GET /daftar/tables/{table}/rows/{key}` | | [`Row`] | signed in |
//! | `GET /daftar/tables/{table}/rows/{key}/history` | | [`RowHistory`] | signed in |
//! | `POST /daftar/reveal` | [`RevealRequest`] | [`RevealResponse`] | [`PERM_REVEAL`] |
//! | `POST /daftar/export` | [`ExportRequest`] | `text/csv` | [`PERM_EXPORT`] |
//! | `POST /daftar/query` | [`QueryRequest`] | [`QueryResponse`] | [`PERM_QUERY`] |
//!
//! Reveal, export and query hard-refuse `ActorKind::Agent` whatever its
//! permissions (ruling 2). Writes are not here: Daftar edits entities
//! through their existing commands (`POST /v1/commands/<type>.update`, …;
//! ruling 4).

use crate::app::AppState;
use axum::Router;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// No routes yet: lane D mounts the table above here.
pub fn routes() -> Router<AppState> {
    Router::new()
}

/// Show a masked value; writes a `data.revealed` event (never the value).
pub const PERM_REVEAL: &str = "data:reveal";
/// Download CSV; writes `data.exported` (ADR 0017).
pub const PERM_EXPORT: &str = "data:export";
/// The read-only query box; every query is recorded as an event.
pub const PERM_QUERY: &str = "data:query";

/// Query-box limits.
pub const QUERY_TIMEOUT_MS: u64 = 2_000;
pub const QUERY_ROW_CAP: usize = 1_000;
/// Browse page size: default and maximum.
pub const DEFAULT_PAGE: u32 = 50;
pub const MAX_PAGE: u32 = 200;

/// How a table is treated (ruling 1: unknown tables are read-only and
/// masked entirely).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TableClass {
    /// A registered `Entity`: editable through its commands.
    Entity,
    /// Engine bookkeeping (event log, outbox, settings, `visit_*`, …): read-only.
    Infrastructure,
    /// Holds personal data outside the entity registry: read-only, masked.
    Personal,
}

/// How a column is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mask {
    /// Declared non-personal (`AUDIT_VALUES` or the static table rules).
    Visible,
    /// Shown as masked; [`PERM_REVEAL`] shows it once, audited.
    Masked,
    /// Never shown, not even by reveal or export (`password_hash`, `token_hash`).
    Hidden,
}

/// A column's type as the dashboard filters and renders it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColumnKind {
    Text,
    Integer,
    Real,
    Boolean,
    /// RFC 3339 text.
    Datetime,
    Json,
    Blob,
}

/// A foreign key: the related row opens from the cell.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ForeignKey {
    pub table: String,
    pub column: String,
}

/// One column, from `pragma table_info` joined with the entity registry.
/// For entity tables, the fields inside the `data` JSON appear as columns
/// named `data.<field>`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Column {
    pub name: String,
    /// Persian label when the registry has one.
    pub label: Option<String>,
    /// The declared SQL type, verbatim (`TEXT`, `INTEGER`, …).
    pub sql_type: String,
    pub kind: ColumnKind,
    pub nullable: bool,
    pub primary_key: bool,
    pub mask: Mask,
    /// Usable as a browse sort key.
    pub sortable: bool,
    pub foreign_key: Option<ForeignKey>,
}

/// One table of the catalogue.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Table {
    pub name: String,
    pub label: Option<String>,
    pub class: TableClass,
    /// The entity type, for [`TableClass::Entity`].
    pub entity_type: Option<String>,
    /// True only for entity tables whose commands the caller may run.
    pub editable: bool,
    /// The dashboard path that owns this data (settings, wallet, …), shown
    /// as "edit it there" for read-only tables.
    pub owner_screen: Option<String>,
    /// Approximate; `None` when counting would be slow.
    pub rows: Option<i64>,
    pub columns: Vec<Column>,
}

/// `GET /daftar/tables`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Catalogue {
    pub tables: Vec<Table>,
}

/// One cell of a row. Masked and hidden cells never carry the value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Cell {
    Value { value: Value },
    Masked,
    Hidden,
}

/// A row: its stable key and its cells by column name.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Row {
    /// The primary key as text (`id`, or `rowid` for tables without one).
    pub key: String,
    /// For entity rows, the optimistic-concurrency version for commands.
    pub version: Option<i64>,
    pub cells: BTreeMap<String, Cell>,
}

/// A filter operator; which apply depends on [`ColumnKind`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FilterOp {
    Eq,
    Ne,
    Lt,
    Lte,
    Gt,
    Gte,
    Contains,
    IsNull,
    NotNull,
}

/// One column filter. Masked columns accept only `is_null` / `not_null`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Filter {
    pub column: String,
    pub op: FilterOp,
    #[serde(default)]
    pub value: Option<Value>,
}

/// `GET /daftar/tables/{table}/rows` query parameters.
///
/// **Keyset cursor:** `after` is the opaque `next` of the previous page, a
/// base64url (no padding) JSON array `[<sort value>, <key>]`. A cursor is
/// valid only with the same `sort`, `desc`, `q` and `filters`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrowseQuery {
    #[serde(default)]
    pub after: Option<String>,
    /// 1..=[`MAX_PAGE`]; default [`DEFAULT_PAGE`].
    #[serde(default)]
    pub limit: Option<u32>,
    /// A sortable column; default the key.
    #[serde(default)]
    pub sort: Option<String>,
    #[serde(default)]
    pub desc: bool,
    /// Text search over visible text columns.
    #[serde(default)]
    pub q: Option<String>,
    /// JSON-encoded `Filter[]`, URL-escaped.
    #[serde(default)]
    pub filters: Option<String>,
    /// Columns to return; default all.
    #[serde(default)]
    pub columns: Option<String>,
}

/// `GET /daftar/tables/{table}/rows`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BrowsePage {
    pub columns: Vec<String>,
    pub rows: Vec<Row>,
    /// The cursor for the next page; `None` at the end.
    pub next: Option<String>,
}

/// One version of a row, from the `revisions` table (ruling 5), masked by
/// the same rules as browse.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub version: i64,
    /// RFC 3339.
    pub at: String,
    /// The actor's display name, or `system` / `agent:<name>`.
    pub actor: String,
    /// `created`, `updated` or `deleted`.
    pub event: String,
    /// The event log entry this change was recorded as.
    pub event_seq: Option<i64>,
    /// Field values after the change.
    pub cells: BTreeMap<String, Cell>,
}

/// `GET /daftar/tables/{table}/rows/{key}/history`, newest first.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RowHistory {
    pub items: Vec<HistoryEntry>,
}

/// `POST /daftar/reveal`: one masked cell.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RevealRequest {
    pub table: String,
    pub key: String,
    pub column: String,
}

/// The value, once; the `data.revealed` event holds table, key and column only.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RevealResponse {
    pub value: Value,
}

/// `POST /daftar/export`: CSV of the rows the same browse would show,
/// personal columns unmasked (hidden ones never), recorded as `data.exported`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExportRequest {
    pub table: String,
    /// Default: all non-hidden columns.
    #[serde(default)]
    pub columns: Option<Vec<String>>,
    #[serde(default)]
    pub filters: Vec<Filter>,
    #[serde(default)]
    pub q: Option<String>,
}

/// `POST /daftar/query`: one `SELECT`, `WITH` or `EXPLAIN` statement, run
/// on a read-only connection with `PRAGMA query_only`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueryRequest {
    pub sql: String,
}

/// Results, unmasked (owner-only, audited). The event stores the SQL with
/// literals replaced by `?` and a SHA-256 of the full text (ruling 3).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QueryResponse {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Value>>,
    /// More than [`QUERY_ROW_CAP`] rows existed.
    pub truncated: bool,
    pub elapsed_ms: u64,
    /// The `data.queried` event's sequence number.
    pub event_seq: i64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// The wire shape the TypeScript mirror assumes.
    #[test]
    fn shapes_match_the_typescript_mirror() {
        assert_eq!(
            serde_json::to_value(Cell::Masked).unwrap(),
            json!({"state": "masked"})
        );
        assert_eq!(
            serde_json::to_value(Cell::Value { value: json!(3) }).unwrap(),
            json!({"state": "value", "value": 3})
        );
        assert_eq!(
            serde_json::to_value(TableClass::Infrastructure).unwrap(),
            json!("infrastructure")
        );
        let q: BrowseQuery = serde_json::from_value(json!({})).unwrap();
        assert!(!q.desc && q.after.is_none());
        let f: Filter = serde_json::from_value(json!({"column": "a", "op": "is_null"})).unwrap();
        assert_eq!(f.op, FilterOp::IsNull);
    }
}
