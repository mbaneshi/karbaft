//! Reads of a module's own records without SQL: [`Records`] on a [`Find`].
//! A module names a type and fields; the kernel builds the SQL from the type's
//! table and checked field names, and binds every value. It writes
//! `json_extract(data, '$.f')`, as modules do, so their indexes still serve.
//!
//! Not here: `OR`, `IN`, `LIKE`, a join, a sum, chosen columns, any write.

use crate::command::CommandError;
use crate::entity::EntityDef;
use anyhow::{anyhow, ensure};
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, SqliteConnection};
use std::sync::Arc;

/// Conditions joined by AND, one order, at most so many rows.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Find {
    conditions: Vec<(&'static str, &'static str, Value)>,
    order: Option<&'static str>,
    descending: bool,
    limit: Option<u32>,
}

macro_rules! conditions {
    ($($name:ident $op:literal),+) => {$(
        pub fn $name(mut self, field: &'static str, value: impl Into<Value>) -> Find {
            self.conditions.push((field, $op, value.into()));
            self
        }
    )+};
}

impl Find {
    /// Every row.
    pub fn all() -> Find {
        Find::default()
    }

    // `ne` holds for a row without the field too; the four others do not.
    conditions!(eq "IS", ne "IS NOT", lt "<", le "<=", gt ">", ge ">=");

    /// Without it: `created_at`. Rows that are equal come by `id`.
    pub fn order_by(mut self, field: &'static str) -> Find {
        self.order = Some(field);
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

    /// Whether it can be asked of `def`, page by page: an order by a list or
    /// an object has no place to go on from.
    pub(crate) fn check(&self, def: &EntityDef) -> anyhow::Result<()> {
        let order = self.order.unwrap_or("created_at");
        let kind = &def.schema["properties"][order]["type"];
        ensure!(
            kind != "array" && kind != "object",
            "find: no order by {order:?}"
        );
        column(def, order)?;
        self.condition(def).map(drop)
    }

    /// The `WHERE` for `def`; its `?` take the conditions' values in order. A
    /// field the type does not have, or a value that is not a text, a number
    /// or a yes/no, is refused here and never reaches SQL.
    pub(crate) fn condition(&self, def: &EntityDef) -> anyhow::Result<String> {
        let mut sql = "1".to_owned();
        for (field, op, value) in &self.conditions {
            let plain = value.is_string() || value.is_number() || value.is_boolean();
            ensure!(plain, "find: {field}: a text, a number or yes/no");
            sql += &format!(" AND {} {op} ?", column(def, field)?);
        }
        Ok(sql)
    }
}

/// The SQL that reads `field` of `def`.
pub(crate) fn column(def: &EntityDef, field: &str) -> anyhow::Result<String> {
    if ["id", "created_at", "updated_at"].contains(&field) {
        return Ok(field.to_owned());
    }
    let plain = |c: u8| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_';
    ensure!(
        field.bytes().all(plain) && def.schema["properties"].get(field).is_some(),
        "find: {} has no field {field:?}",
        def.type_
    );
    Ok(format!("json_extract(data, '$.{field}')"))
}

/// `$query` with `$values` bound in order.
macro_rules! bind {
    ($query:expr, $values:expr) => {
        $values.fold($query, |q, v: &Value| match v {
            Value::Bool(b) => q.bind(*b),
            Value::Number(n) if n.is_i64() => q.bind(n.as_i64()),
            Value::Number(n) => q.bind(n.as_f64()),
            other => q.bind(other.as_str().map(str::to_owned)),
        })
    };
}

/// A module's own records on one open read or transaction
/// ([`crate::module_db::Tx::records`], [`crate::module_db::Read::records`]).
/// Another module's type is refused. A row is `{id, version, data,
/// created_at, updated_at}`; one whose data is not JSON has `data: null`.
pub struct Records<'a> {
    conn: &'a mut SqliteConnection,
    own: &'a [Arc<EntityDef>],
}

impl<'a> Records<'a> {
    pub(crate) fn new(conn: &'a mut SqliteConnection, own: &'a [Arc<EntityDef>]) -> Records<'a> {
        Records { conn, own }
    }

    fn def(&self, type_: &str) -> Result<&'a EntityDef, CommandError> {
        let found = self.own.iter().find(|d| d.type_ == type_);
        Ok(found.ok_or_else(|| anyhow!("{type_:?} is not a record of this module"))?)
    }

    pub async fn get(&mut self, type_: &str, id: &str) -> Result<Option<Value>, CommandError> {
        let rows = self.find(type_, &Find::all().eq("id", id)).await?;
        Ok(rows.into_iter().next())
    }

    pub async fn find(&mut self, type_: &str, find: &Find) -> Result<Vec<Value>, CommandError> {
        let limit = find.limit.map_or(-1, i64::from);
        Ok(rows(self.conn, self.def(type_)?, find, ("", &[]), limit).await?)
    }

    /// How many rows the conditions match; order and limit play no part.
    pub async fn count(&mut self, type_: &str, find: &Find) -> Result<i64, CommandError> {
        Ok(count(self.conn, self.def(type_)?, find, None).await?)
    }
}

/// SQL after the conditions, and the values its `?` take.
type More<'a> = (&'a str, &'a [Value]);

async fn rows(
    conn: &mut SqliteConnection,
    def: &EntityDef,
    find: &Find,
    more: More<'_>,
    limit: i64,
) -> anyhow::Result<Vec<Value>> {
    let way = if find.descending { "DESC" } else { "ASC" };
    let sql = format!(
        "SELECT id, version, data, created_at, updated_at FROM {} WHERE {}{} \
         ORDER BY {} {way}, id {way} LIMIT {limit}",
        def.table,
        find.condition(def)?,
        more.0,
        column(def, find.order.unwrap_or("created_at"))?,
    );
    type Row = (String, i64, String, String, String);
    let query = sqlx::query_as::<_, Row>(AssertSqlSafe(sql));
    let values = find.conditions.iter().map(|c| &c.2).chain(more.1);
    let rows = bind!(query, values).fetch_all(&mut *conn).await?;
    let row = |(id, version, data, created_at, updated_at): Row| {
        let data: Value = serde_json::from_str(&data).unwrap_or(Value::Null);
        json!({"id": id, "version": version, "data": data,
               "created_at": created_at, "updated_at": updated_at})
    };
    Ok(rows.into_iter().map(row).collect())
}

/// The condition of a search by title, as `/v1/entities` searches.
fn searched(q: Option<&str>) -> (&'static str, Vec<Value>) {
    match q.map(crate::text::search_key).filter(|k| !k.is_empty()) {
        None => ("", vec![]),
        Some(k) => {
            let plain = k.replace('\\', "\\\\").replace('%', "\\%");
            let like = format!("%{}%", plain.replace('_', "\\_"));
            (" AND search_key LIKE ? ESCAPE '\\'", vec![like.into()])
        }
    }
}

/// How many rows match `find` and the search `q`. The caller checks who asks.
pub async fn count(
    conn: &mut SqliteConnection,
    def: &EntityDef,
    find: &Find,
    q: Option<&str>,
) -> anyhow::Result<i64> {
    let (more, found) = searched(q);
    let cond = find.condition(def)?;
    let sql = format!("SELECT COUNT(*) FROM {} WHERE {cond}{more}", def.table);
    let query = sqlx::query_scalar::<_, i64>(AssertSqlSafe(sql));
    let values = find.conditions.iter().map(|c| &c.2).chain(&found);
    Ok(bind!(query, values).fetch_one(&mut *conn).await?)
}

const PAGE: u32 = 50;
const LONGEST_PAGE: u32 = 200;

/// One page of `find` and the search `q`: `{items, next}`. `after` is the
/// `next` of the page before; one that is malformed starts at the first page.
/// The caller checks who asks.
pub async fn page(
    conn: &mut SqliteConnection,
    def: &EntityDef,
    find: &Find,
    q: Option<&str>,
    after: Option<&str>,
) -> anyhow::Result<Value> {
    let (more, mut values) = searched(q);
    let mut more = more.to_owned();
    let order = find.order.unwrap_or("created_at");
    let by = column(def, order)?;
    if let Some((last, id)) = after.and_then(|a| serde_json::from_str::<(Value, String)>(a).ok()) {
        // Numbered, both: beside a numbered `?` sqlx counts the plain ones anew.
        let n = find.conditions.len() + values.len() + 1;
        // An absent value comes first going up and last going down.
        let (beyond, past) = match (last.is_null(), find.descending) {
            (true, false) => (format!("{by} IS NOT NULL"), ">"),
            (true, true) => ("0".to_owned(), "<"),
            (false, false) => (format!("{by} > ?{n}"), ">"),
            (false, true) => (format!("{by} < ?{n} OR {by} IS NULL"), "<"),
        };
        let tie = format!("{by} IS ?{n} AND id {past} ?{}", n + 1);
        more += &format!(" AND ({beyond} OR ({tie}))");
        values.extend([last, id.into()]);
    }
    let limit = find.limit.unwrap_or(PAGE).clamp(1, LONGEST_PAGE) as usize;
    let mut items = rows(conn, def, find, (&more, &values), limit as i64 + 1).await?;
    let next = (items.len() > limit).then(|| {
        items.truncate(limit);
        let last = &items[limit - 1];
        let value = last.get(order).unwrap_or(&last["data"][order]);
        json!([value, last["id"]]).to_string()
    });
    Ok(json!({"items": items, "next": next}))
}
