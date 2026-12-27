//! Browse (keyset paging, sort, typed filters, search, column picker),
//! one row, reveal of one masked cell, and CSV export.
//!
//! **Keyset cursor** (W0 ruling 6): base64url (no padding) JSON
//! `[<sort value>, <key>]`, where the key is the key column's value, or an
//! array of values for a composite key. Sort values are only ever taken
//! from visible columns, so a cursor carries nothing masked.

use super::catalogue::{ColumnSpec, Source, TableSpec};
use super::types::{
    BrowsePage, BrowseQuery, Cell, ColumnKind, DEFAULT_PAGE, ExportRequest, Filter, FilterOp,
    MAX_PAGE, Mask, Row,
};
use super::value::{Bind, bind_all, ident, key_text, read};
use super::{DaftarError, record};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use karb_core::ctx::Ctx;
use serde_json::{Value, json};
use sqlx::sqlite::SqliteRow;
use sqlx::{AssertSqlSafe, SqlitePool};
use std::collections::BTreeMap;

/// Parsed browse parameters.
#[derive(Debug, Clone, Default)]
pub struct BrowseParams {
    pub after: Option<String>,
    pub limit: Option<u32>,
    pub sort: Option<String>,
    pub desc: bool,
    pub q: Option<String>,
    pub filters: Vec<Filter>,
    /// `None`: every column that is not hidden.
    pub columns: Option<Vec<String>>,
}

impl BrowseParams {
    /// From the query string: `filters` is JSON `Filter[]`, `columns` is
    /// comma-separated.
    pub fn from_query(q: &BrowseQuery) -> Result<BrowseParams, DaftarError> {
        let filters = match q.filters.as_deref().filter(|s| !s.trim().is_empty()) {
            None => Vec::new(),
            Some(text) => serde_json::from_str(text).map_err(|e| {
                DaftarError::invalid("/filters", "invalid", format!("filters: {e}"))
            })?,
        };
        let columns = q.columns.as_deref().filter(|s| !s.is_empty()).map(|s| {
            s.split(',')
                .map(|c| c.trim().to_owned())
                .filter(|c| !c.is_empty())
                .collect()
        });
        Ok(BrowseParams {
            after: q.after.clone(),
            limit: q.limit,
            sort: q.sort.clone(),
            desc: q.desc,
            q: q.q.clone(),
            filters,
            columns,
        })
    }
}

/// The columns a request returns: the picked ones (never hidden), else
/// every column that is not hidden.
fn output_columns<'a>(
    spec: &'a TableSpec,
    picked: Option<&[String]>,
) -> Result<Vec<&'a ColumnSpec>, DaftarError> {
    match picked {
        None => Ok(spec
            .columns
            .iter()
            .filter(|c| c.column.mask != Mask::Hidden)
            .collect()),
        Some(names) => names
            .iter()
            .map(|n| match spec.column(n) {
                None => Err(DaftarError::invalid(
                    "/columns",
                    "unknown_column",
                    format!("unknown column {n}"),
                )),
                Some(c) if c.column.mask == Mask::Hidden => {
                    Err(DaftarError::Forbidden(format!("column {n} is never shown")))
                }
                Some(c) => Ok(c),
            })
            .collect(),
    }
}

fn like_pattern(s: &str) -> String {
    let escaped = s
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    format!("%{escaped}%")
}

/// One filter as SQL plus binds; typed by the column's kind.
fn filter_sql(spec: &TableSpec, f: &Filter) -> Result<(String, Vec<Bind>), DaftarError> {
    let bad = |code: &str, msg: String| DaftarError::invalid("/filters", code, msg);
    let col = spec
        .column(&f.column)
        .ok_or_else(|| bad("unknown_column", format!("unknown column {}", f.column)))?;
    if col.column.mask == Mask::Hidden {
        return Err(DaftarError::Forbidden(format!(
            "column {} is never shown",
            f.column
        )));
    }
    let expr = col
        .expr()
        .ok_or_else(|| bad("not_filterable", format!("{} cannot be filtered", f.column)))?;
    match f.op {
        FilterOp::IsNull => return Ok((format!("{expr} IS NULL"), vec![])),
        FilterOp::NotNull => return Ok((format!("{expr} IS NOT NULL"), vec![])),
        _ => {}
    }
    // A comparison on a masked column would leak its values one probe at a time.
    if col.column.mask == Mask::Masked {
        return Err(bad(
            "masked",
            format!("{} is masked: only is_null and not_null apply", f.column),
        ));
    }
    let value = f
        .value
        .as_ref()
        .filter(|v| !v.is_null())
        .ok_or_else(|| bad("value_required", format!("{:?} needs a value", f.op)))?;
    let kind = col.column.kind;
    if f.op == FilterOp::Contains {
        let Some(s) = value.as_str() else {
            return Err(bad("type", "contains needs text".to_owned()));
        };
        if !matches!(
            kind,
            ColumnKind::Text | ColumnKind::Json | ColumnKind::Datetime
        ) {
            return Err(bad("op", format!("contains does not apply to {kind:?}")));
        }
        return Ok((
            format!("{expr} LIKE ? ESCAPE '\\'"),
            vec![Bind::Text(like_pattern(s))],
        ));
    }
    let typed = match kind {
        ColumnKind::Integer | ColumnKind::Real => value.is_number(),
        ColumnKind::Boolean => value.is_boolean(),
        ColumnKind::Text | ColumnKind::Datetime => value.is_string(),
        ColumnKind::Json | ColumnKind::Blob => false,
    };
    if !typed {
        return Err(bad(
            "type",
            format!("{:?} on {} needs a {kind:?} value", f.op, f.column),
        ));
    }
    if kind == ColumnKind::Boolean && !matches!(f.op, FilterOp::Eq | FilterOp::Ne) {
        return Err(bad("op", "booleans take eq or ne".to_owned()));
    }
    let op = match f.op {
        FilterOp::Eq => "=",
        FilterOp::Ne => "IS NOT",
        FilterOp::Lt => "<",
        FilterOp::Lte => "<=",
        FilterOp::Gt => ">",
        FilterOp::Gte => ">=",
        FilterOp::Contains | FilterOp::IsNull | FilterOp::NotNull => unreachable!(),
    };
    Ok((format!("{expr} {op} ?"), vec![Bind::from_json(value)]))
}

fn encode_cursor(sort: &Value, key: &Value) -> String {
    URL_SAFE_NO_PAD.encode(json!([sort, key]).to_string())
}

fn decode_cursor(c: &str) -> Result<(Value, Value), DaftarError> {
    let bad = || DaftarError::invalid("/after", "cursor", "invalid cursor");
    let bytes = URL_SAFE_NO_PAD.decode(c).map_err(|_| bad())?;
    let v: Value = serde_json::from_slice(&bytes).map_err(|_| bad())?;
    match v {
        Value::Array(mut a) if a.len() == 2 => {
            let key = a.pop().unwrap_or(Value::Null);
            let sort = a.pop().unwrap_or(Value::Null);
            Ok((sort, key))
        }
        _ => Err(bad()),
    }
}

/// Key text (as in [`Row::key`]) to binds; `None` when it cannot be a key
/// of this table.
fn key_binds(spec: &TableSpec, key: &str) -> Option<Vec<Bind>> {
    if spec.key.len() == 1 {
        return Some(vec![if spec.key_is_integer(0) {
            Bind::Int(key.parse().ok()?)
        } else {
            Bind::Text(key.to_owned())
        }]);
    }
    let parts: Vec<Value> = serde_json::from_str(key).ok()?;
    (parts.len() == spec.key.len() && !spec.key.is_empty())
        .then(|| parts.iter().map(Bind::from_json).collect())
}

/// The key as JSON (cursor form) and as text (`Row::key`).
fn key_of(row: &SqliteRow, n: usize) -> (Value, String) {
    if n == 1 {
        let v = read(row, 0);
        let t = key_text(&v);
        (v, t)
    } else {
        let v = Value::Array((0..n).map(|i| read(row, i)).collect());
        let t = v.to_string();
        (v, t)
    }
}

fn key_tuple(spec: &TableSpec) -> String {
    let cols: Vec<String> = spec.key.iter().map(|k| ident(k)).collect();
    format!("({})", cols.join(", "))
}

fn placeholders(n: usize) -> String {
    format!("({})", vec!["?"; n].join(", "))
}

/// A selected statement and where each value lands in its rows.
struct Select {
    sql: String,
    binds: Vec<Bind>,
    /// Index of the sort expression, when sorting by a column.
    sort_at: Option<usize>,
    version_at: Option<usize>,
    data_at: Option<usize>,
    /// Physical column name -> index.
    phys_at: BTreeMap<String, usize>,
}

/// `SELECT key…, [sort], [version], columns…, [data] FROM t`.
fn select_head(spec: &TableSpec, out: &[&ColumnSpec], sort: Option<&str>) -> Select {
    let mut exprs: Vec<String> = spec.key.iter().map(|k| ident(k)).collect();
    let mut sort_at = None;
    if let Some(s) = sort {
        sort_at = Some(exprs.len());
        exprs.push(s.to_owned());
    }
    let mut version_at = None;
    if spec.entity.is_some() {
        version_at = Some(exprs.len());
        exprs.push("\"version\"".to_owned());
    }
    let mut phys_at = BTreeMap::new();
    let mut data_at = None;
    for c in out {
        match &c.source {
            Source::Physical(p) => {
                phys_at.insert(p.clone(), exprs.len());
                exprs.push(ident(p));
            }
            Source::DataField(_) if data_at.is_none() => {
                data_at = Some(exprs.len());
                exprs.push("\"data\"".to_owned());
            }
            Source::DataField(_) => {}
        }
    }
    Select {
        sql: format!("SELECT {} FROM {}", exprs.join(", "), ident(&spec.name)),
        binds: Vec::new(),
        sort_at,
        version_at,
        data_at,
        phys_at,
    }
}

/// Builds a row's cells. Masked cells stay masked unless `unmask`;
/// hidden ones are never read at all.
fn build_row(
    spec: &TableSpec,
    sel: &Select,
    out: &[&ColumnSpec],
    row: &SqliteRow,
    unmask: bool,
) -> Result<Row, DaftarError> {
    let (_, key) = key_of(row, spec.key.len());
    let data: Option<Value> = match sel.data_at {
        Some(i) => match read(row, i) {
            Value::String(t) => Some(
                serde_json::from_str(&t)
                    .map_err(|e| anyhow::anyhow!("stored entity corrupt: {e}"))?,
            ),
            _ => None,
        },
        None => None,
    };
    let mut cells = BTreeMap::new();
    for c in out {
        let cell = match c.column.mask {
            Mask::Hidden => Cell::Hidden,
            Mask::Masked if !unmask => Cell::Masked,
            Mask::Visible | Mask::Masked => Cell::Value {
                value: match &c.source {
                    Source::Physical(p) => {
                        sel.phys_at.get(p).map_or(Value::Null, |i| read(row, *i))
                    }
                    Source::DataField(f) => data
                        .as_ref()
                        .and_then(|d| d.get(f))
                        .cloned()
                        .unwrap_or(Value::Null),
                },
            },
        };
        cells.insert(c.column.name.clone(), cell);
    }
    Ok(Row {
        key,
        version: sel.version_at.and_then(|i| read(row, i).as_i64()),
        cells,
    })
}

/// One page. `unmask` is for export only (masked values out, hidden never).
async fn page(
    pool: &SqlitePool,
    spec: &TableSpec,
    p: &BrowseParams,
    unmask: bool,
) -> Result<BrowsePage, DaftarError> {
    let out = output_columns(spec, p.columns.as_deref())?;
    let names: Vec<String> = out.iter().map(|c| c.column.name.clone()).collect();
    if spec.key.is_empty() {
        return Ok(BrowsePage {
            columns: names,
            rows: Vec::new(),
            next: None,
        });
    }
    let limit = p.limit.unwrap_or(DEFAULT_PAGE).clamp(1, MAX_PAGE);
    let sort_expr = match &p.sort {
        None => None,
        Some(s) if spec.key.len() == 1 && *s == spec.key[0] => None,
        Some(s) => {
            let col = spec.column(s).ok_or_else(|| {
                DaftarError::invalid("/sort", "unknown_column", format!("unknown column {s}"))
            })?;
            if !col.column.sortable {
                return Err(DaftarError::invalid(
                    "/sort",
                    "not_sortable",
                    format!("{s} cannot be sorted"),
                ));
            }
            Some(col.expr().ok_or_else(|| {
                DaftarError::invalid("/sort", "not_sortable", format!("{s} cannot be sorted"))
            })?)
        }
    };
    let mut sel = select_head(spec, &out, sort_expr.as_deref());
    let mut wheres: Vec<String> = Vec::new();
    for f in &p.filters {
        let (w, b) = filter_sql(spec, f)?;
        wheres.push(w);
        sel.binds.extend(b);
    }
    if let Some(q) = p.q.as_deref().map(str::trim).filter(|q| !q.is_empty()) {
        let searchable: Vec<String> = spec
            .columns
            .iter()
            .filter(|c| {
                c.column.mask == Mask::Visible
                    && matches!(c.column.kind, ColumnKind::Text | ColumnKind::Json)
                    // On entity tables, the fields, not the bookkeeping ids.
                    && (spec.entity.is_none() || matches!(c.source, Source::DataField(_)))
            })
            .filter_map(ColumnSpec::expr)
            .collect();
        if searchable.is_empty() {
            wheres.push("0".to_owned());
        } else {
            let pattern = like_pattern(q);
            wheres.push(format!(
                "({})",
                searchable
                    .iter()
                    .map(|e| format!("{e} LIKE ? ESCAPE '\\'"))
                    .collect::<Vec<_>>()
                    .join(" OR ")
            ));
            sel.binds
                .extend(searchable.iter().map(|_| Bind::Text(pattern.clone())));
        }
    }
    let n = spec.key.len();
    let (gt, dir) = if p.desc { ("<", " DESC") } else { (">", "") };
    if let Some(after) = &p.after {
        let (sort_v, key_v) = decode_cursor(after)?;
        let key_b: Vec<Bind> = match (&key_v, n) {
            (Value::Array(a), m) if m > 1 && a.len() == m => {
                a.iter().map(Bind::from_json).collect()
            }
            (v, 1) if !v.is_array() => vec![Bind::from_json(v)],
            _ => return Err(DaftarError::invalid("/after", "cursor", "invalid cursor")),
        };
        let k = key_tuple(spec);
        let ph = placeholders(n);
        match &sort_expr {
            None => {
                wheres.push(format!("{k} {gt} {ph}"));
                sel.binds.extend(key_b);
            }
            // ASC puts NULLs first, DESC puts them last (SQLite).
            Some(s) if sort_v.is_null() => {
                if p.desc {
                    wheres.push(format!("({s} IS NULL AND {k} < {ph})"));
                } else {
                    wheres.push(format!("(({s} IS NULL AND {k} > {ph}) OR {s} IS NOT NULL)"));
                }
                sel.binds.extend(key_b);
            }
            Some(s) => {
                let tail = if p.desc {
                    format!(" OR {s} IS NULL")
                } else {
                    String::new()
                };
                wheres.push(format!("({s} {gt} ? OR ({s} = ? AND {k} {gt} {ph}){tail})"));
                let sb = Bind::from_json(&sort_v);
                sel.binds.push(sb.clone());
                sel.binds.push(sb);
                sel.binds.extend(key_b);
            }
        }
    }
    if !wheres.is_empty() {
        sel.sql.push_str(" WHERE ");
        sel.sql.push_str(&wheres.join(" AND "));
    }
    let mut order: Vec<String> = Vec::new();
    if let Some(s) = &sort_expr {
        order.push(format!("{s}{dir}"));
    }
    order.extend(spec.key.iter().map(|k| format!("{}{dir}", ident(k))));
    sel.sql.push_str(&format!(
        " ORDER BY {} LIMIT {}",
        order.join(", "),
        limit + 1
    ));
    let rows = bind_all(sqlx::query(AssertSqlSafe(sel.sql.clone())), &sel.binds)
        .fetch_all(pool)
        .await?;
    let more = rows.len() > limit as usize;
    let rows = &rows[..rows.len().min(limit as usize)];
    let next = match rows.last() {
        Some(last) if more => {
            let (kv, _) = key_of(last, n);
            let sv = sel.sort_at.map_or_else(|| kv.clone(), |i| read(last, i));
            Some(encode_cursor(&sv, &kv))
        }
        _ => None,
    };
    let rows = rows
        .iter()
        .map(|r| build_row(spec, &sel, &out, r, unmask))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(BrowsePage {
        columns: names,
        rows,
        next,
    })
}

/// One page of rows, masked.
pub async fn browse(
    pool: &SqlitePool,
    spec: &TableSpec,
    p: &BrowseParams,
) -> Result<BrowsePage, DaftarError> {
    page(pool, spec, p, false).await
}

async fn fetch_one(
    pool: &SqlitePool,
    spec: &TableSpec,
    key: &str,
    out: &[&ColumnSpec],
    unmask: bool,
) -> Result<Row, DaftarError> {
    let binds = key_binds(spec, key).ok_or(DaftarError::RowNotFound)?;
    let mut sel = select_head(spec, out, None);
    sel.sql.push_str(&format!(
        " WHERE {} = {}",
        key_tuple(spec),
        placeholders(spec.key.len())
    ));
    let row = bind_all(sqlx::query(AssertSqlSafe(sel.sql.clone())), &binds)
        .fetch_optional(pool)
        .await?
        .ok_or(DaftarError::RowNotFound)?;
    build_row(spec, &sel, out, &row, unmask)
}

/// One row by key, masked.
pub async fn row(pool: &SqlitePool, spec: &TableSpec, key: &str) -> Result<Row, DaftarError> {
    let out = output_columns(spec, None)?;
    fetch_one(pool, spec, key, &out, false).await
}

/// One cell's value. A masked cell writes `data.revealed` (table, key and
/// column; never the value); a visible one is returned as browse would;
/// a hidden one is refused. The caller checks `data:reveal` and
/// [`super::owner_only`] runs here too.
pub async fn reveal(
    pool: &SqlitePool,
    ctx: &Ctx,
    spec: &TableSpec,
    key: &str,
    column: &str,
) -> Result<Value, DaftarError> {
    super::owner_only(&ctx.actor)?;
    let col = spec.column(column).ok_or_else(|| {
        DaftarError::invalid(
            "/column",
            "unknown_column",
            format!("unknown column {column}"),
        )
    })?;
    if col.column.mask == Mask::Hidden {
        return Err(DaftarError::Forbidden(format!(
            "column {column} is never shown"
        )));
    }
    let row = fetch_one(pool, spec, key, &[col], true).await?;
    let value = match row.cells.get(column) {
        Some(Cell::Value { value }) => value.clone(),
        _ => Value::Null,
    };
    if col.column.mask == Mask::Masked {
        record(
            pool,
            ctx,
            "data.reveal",
            &spec.name,
            "data.revealed",
            json!({"table": spec.name, "key": row.key, "column": column}),
        )
        .await?;
    }
    Ok(value)
}

/// One CSV field: quoted when needed, and a leading `= + - @` defused so
/// a spreadsheet does not run it as a formula.
fn csv_field(v: &Value) -> String {
    let mut s = match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    };
    if s.starts_with(['=', '+', '-', '@']) && !matches!(v, Value::Number(_)) {
        s.insert(0, '\'');
    }
    if s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s
    }
}

/// The rows browse would show with these filters and search, as CSV
/// (UTF-8 with a BOM, CRLF lines), masked columns unmasked and hidden
/// ones never (ADR 0017: secrets are not exported). Writes
/// `data.exported` with the table, column names, row count and the
/// filters' columns and operators, never their values.
pub async fn export_csv(
    pool: &SqlitePool,
    ctx: &Ctx,
    spec: &TableSpec,
    req: &ExportRequest,
) -> Result<String, DaftarError> {
    super::owner_only(&ctx.actor)?;
    let mut p = BrowseParams {
        limit: Some(MAX_PAGE),
        q: req.q.clone(),
        filters: req.filters.clone(),
        columns: req.columns.clone(),
        ..Default::default()
    };
    let mut csv = String::from("\u{feff}");
    let mut count = 0usize;
    let mut columns = Vec::new();
    loop {
        let pg = page(pool, spec, &p, true).await?;
        if columns.is_empty() {
            columns = pg.columns.clone();
            let header: Vec<String> = columns
                .iter()
                .map(|c| csv_field(&Value::String(c.clone())))
                .collect();
            csv.push_str(&header.join(","));
            csv.push_str("\r\n");
        }
        for r in &pg.rows {
            let line: Vec<String> = columns
                .iter()
                .map(|c| match r.cells.get(c) {
                    Some(Cell::Value { value }) => csv_field(value),
                    _ => String::new(),
                })
                .collect();
            csv.push_str(&line.join(","));
            csv.push_str("\r\n");
            count += 1;
        }
        match pg.next {
            Some(n) => p.after = Some(n),
            None => break,
        }
    }
    let filters: Vec<Value> = req
        .filters
        .iter()
        .map(|f| json!({"column": f.column, "op": f.op}))
        .collect();
    record(
        pool,
        ctx,
        "data.export",
        &spec.name,
        "data.exported",
        json!({
            "table": spec.name,
            "columns": columns,
            "rows": count,
            "filters": filters,
            "search": req.q.as_deref().is_some_and(|q| !q.trim().is_empty()),
        }),
    )
    .await?;
    Ok(csv)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cursor_round_trips() {
        let c = encode_cursor(&json!("b"), &json!(["2026-01-01", "/"]));
        assert!(!c.contains('='));
        assert_eq!(
            decode_cursor(&c).unwrap(),
            (json!("b"), json!(["2026-01-01", "/"]))
        );
        assert!(decode_cursor("!!").is_err());
    }

    #[test]
    fn csv_quotes_and_defuses_formulas() {
        assert_eq!(csv_field(&json!("a,b")), "\"a,b\"");
        assert_eq!(csv_field(&json!("say \"hi\"")), "\"say \"\"hi\"\"\"");
        assert_eq!(csv_field(&json!("=1+1")), "'=1+1");
        assert_eq!(csv_field(&json!(-3)), "-3");
        assert_eq!(csv_field(&Value::Null), "");
    }
}
