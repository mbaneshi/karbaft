//! `Find`: the filter, order and page of a read of records, in the shape of
//! `docs/module-db/READ-SHAPE.md`. The kernel builds the SQL from the type's
//! table and checked field names, and binds every value.

use crate::entity::{EntityDef, EntityStore};
use crate::text::search_key;
use anyhow::anyhow;
use serde_json::{Value, json};
use sqlx::AssertSqlSafe;

/// The columns every record has beside its fields.
const COLUMNS: [&str; 3] = ["id", "created_at", "updated_at"];
const MAX_PAGE: u32 = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

/// Conditions joined by AND, one order, one page size.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Find {
    conditions: Vec<(String, Op, Value)>,
    order: Option<String>,
    descending: bool,
    limit: Option<u32>,
}

macro_rules! conditions {
    ($($name:ident $op:ident),+) => {$(
        pub fn $name(mut self, field: &str, value: impl Into<Value>) -> Find {
            self.conditions.push((field.to_owned(), Op::$op, value.into()));
            self
        }
    )+};
}

impl Find {
    /// Every row.
    pub fn all() -> Find {
        Find::default()
    }

    conditions!(eq Eq, ne Ne, lt Lt, le Le, gt Gt, ge Ge);

    /// Without it: `created_at`, then `id`.
    pub fn order_by(mut self, field: &str) -> Find {
        self.order = Some(field.to_owned());
        self
    }

    pub fn descending(mut self) -> Find {
        self.descending = true;
        self
    }

    pub fn limit(mut self, n: u32) -> Find {
        self.limit = Some(n);
        self
    }

    /// Every field it names is one the type has, every value a text, a
    /// number or a yes/no. A wrong name never reaches SQL.
    pub(crate) fn check(&self, def: &EntityDef) -> anyhow::Result<()> {
        let fields = self.conditions.iter().map(|c| &c.0).chain(&self.order);
        for f in fields {
            column(def, f)?;
        }
        for (f, _, v) in &self.conditions {
            let plain = matches!(v, Value::String(_) | Value::Number(_) | Value::Bool(_));
            anyhow::ensure!(plain, "find: {f}: a text, a number or yes/no");
        }
        Ok(())
    }
}

/// The SQL that reads `field`; refused when the type has no such field.
pub(crate) fn column(def: &EntityDef, field: &str) -> anyhow::Result<String> {
    if COLUMNS.contains(&field) {
        return Ok(field.to_owned());
    }
    let ident = !field.is_empty()
        && field
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_');
    anyhow::ensure!(
        ident && def.schema["properties"].get(field).is_some(),
        "find: {} has no field {field:?}",
        def.type_
    );
    Ok(format!("json_extract(data, '$.{field}')"))
}

/// The `WHERE` of a find and the values its `?` take, in order.
fn condition(
    def: &EntityDef,
    find: &Find,
    q: Option<&str>,
) -> anyhow::Result<(String, Vec<Value>)> {
    find.check(def)?;
    let mut sql = vec!["1".to_owned()];
    let mut values = Vec::new();
    for (field, op, value) in &find.conditions {
        let op = match op {
            Op::Eq => "IS",
            Op::Ne => "IS NOT",
            Op::Lt => "<",
            Op::Le => "<=",
            Op::Gt => ">",
            Op::Ge => ">=",
        };
        sql.push(format!("{} {op} ?", column(def, field)?));
        values.push(value.clone());
    }
    let key = q.map(search_key).filter(|k| !k.is_empty());
    if let Some(k) = key {
        let escaped = k
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_");
        sql.push("search_key LIKE ? ESCAPE '\\'".to_owned());
        values.push(Value::String(format!("%{escaped}%")));
    }
    Ok((sql.join(" AND "), values))
}

macro_rules! bind {
    ($query:expr, $values:expr) => {{
        let mut query = $query;
        for v in $values {
            query = match v {
                Value::Bool(b) => query.bind(*b),
                Value::Number(n) if n.is_i64() => query.bind(n.as_i64()),
                Value::Number(n) => query.bind(n.as_f64()),
                Value::String(s) => query.bind(s.clone()),
                _ => query.bind(Option::<String>::None),
            };
        }
        query
    }};
}

impl EntityStore {
    /// How many rows a find's conditions (and `q`) match; its order and
    /// limit play no part. The caller checks who asks.
    pub async fn count_records(
        &self,
        def: &EntityDef,
        find: &Find,
        q: Option<&str>,
    ) -> anyhow::Result<i64> {
        let (cond, values) = condition(def, find, q)?;
        let sql = format!("SELECT COUNT(*) FROM {} WHERE {cond}", def.table);
        let query = bind!(sqlx::query_scalar::<_, i64>(AssertSqlSafe(sql)), &values);
        Ok(query.fetch_one(self.pool()).await?)
    }

    /// One page of a find: `{items, next}`, each item `{id, version, data,
    /// created_at, updated_at}`. `after` is the `next` of the page before; a
    /// malformed one starts again at the first page. The caller checks who
    /// asks.
    pub async fn find_records(
        &self,
        def: &EntityDef,
        find: &Find,
        q: Option<&str>,
        after: Option<&str>,
    ) -> anyhow::Result<Value> {
        let (mut cond, mut values) = condition(def, find, q)?;
        let by = column(def, find.order.as_deref().unwrap_or("created_at"))?;
        let (way, past) = if find.descending {
            ("DESC", "<")
        } else {
            ("ASC", ">")
        };
        if let Some((last, id)) =
            after.and_then(|a| serde_json::from_str::<(Value, String)>(a).ok())
        {
            // SQLite sorts an absent value first ascending, last descending.
            let beyond = match (&last, find.descending) {
                (Value::Null, false) => format!("{by} IS NOT NULL"),
                (Value::Null, true) => "0".to_owned(),
                (_, false) => format!("{by} > ?"),
                (_, true) => format!("({by} < ? OR {by} IS NULL)"),
            };
            cond = format!("{cond} AND ({beyond} OR ({by} IS ? AND id {past} ?))");
            if !last.is_null() {
                values.push(last.clone());
            }
            values.push(last);
            values.push(Value::String(id));
        }
        let limit = find.limit.unwrap_or(50).clamp(1, MAX_PAGE) as usize;
        let sql = format!(
            "SELECT id, version, data, created_at, updated_at, json_quote({by}) FROM {} \
             WHERE {cond} ORDER BY {by} {way}, id {way} LIMIT {}",
            def.table,
            limit + 1
        );
        type Row = (String, i64, String, String, String, String);
        let query = bind!(sqlx::query_as::<_, Row>(AssertSqlSafe(sql)), &values);
        let mut rows: Vec<Row> = query.fetch_all(self.pool()).await?;
        let more = rows.len() > limit;
        rows.truncate(limit);
        let next = match rows.last().filter(|_| more) {
            Some(r) => {
                let last: Value = serde_json::from_str(&r.5).map_err(|e| anyhow!(e))?;
                Some(serde_json::to_string(&(last, &r.0))?)
            }
            None => None,
        };
        let items: Vec<Value> = rows
            .into_iter()
            .map(|(id, version, data, created_at, updated_at, _)| {
                // A row whose data is not JSON comes back with `data: null`.
                let data: Value = serde_json::from_str(&data).unwrap_or(Value::Null);
                json!({"id": id, "version": version, "data": data,
                       "created_at": created_at, "updated_at": updated_at})
            })
            .collect();
        Ok(json!({"items": items, "next": next}))
    }
}
