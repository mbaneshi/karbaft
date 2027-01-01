//! Reads of a module's own records without SQL: [`Records`] on a [`Find`].
//! A module names a type and fields; the kernel builds the SQL from the type's
//! table and checked field names, and binds every value. It writes
//! `json_extract(data, '$.f')`, as modules do, so their indexes still serve.
//!
//! Not here: `OR`, `IN`, a free `LIKE`, a join, a sum, chosen columns, any write.

use crate::by_creation::by_creation;
use crate::command::CommandError;
use crate::record_type::known_only;
use crate::record_type::{RecordType, Sees};
use anyhow::{anyhow, ensure};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, SqliteConnection};

/// The one condition that is not an operator of the database.
const PHONE_ENDS: &str = "phone ends";
const EMPTY: &str = "IS NULL";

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

    /// `field` holds nothing: null, or not there at all. An empty text is
    /// something.
    pub fn empty(mut self, field: &'static str) -> Find {
        self.conditions.push((field, EMPTY, Value::Null));
        self
    }

    /// A phone number in `field` that ends with `digits`, whatever spaces and
    /// hyphens it was stored with. A narrowing: the caller still compares the
    /// number's normal form. A record whose data is no JSON is not among them.
    pub fn phone_ends(mut self, field: &'static str, digits: impl Into<String>) -> Find {
        self.conditions
            .push((field, PHONE_ENDS, Value::from(digits.into())));
        self
    }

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

    /// The `WHERE` for `def`; its `?` take the conditions' values in order. A
    /// field the type does not have, or a value that is not a text, a number
    /// or a yes/no, is refused here and never reaches SQL.
    pub(crate) fn condition(
        &self,
        of: impl Fn(&str) -> anyhow::Result<String>,
    ) -> anyhow::Result<String> {
        let mut sql = "1".to_owned();
        for (field, op, value) in &self.conditions {
            let plain = value.is_string() || value.is_number() || value.is_boolean();
            ensure!(
                plain || *op == EMPTY,
                "find: {field}: a text, a number or yes/no"
            );
            let column = of(field)?;
            if *op == EMPTY {
                sql += &format!(" AND {column} IS NULL");
            } else if *op == PHONE_ENDS {
                let digits = |s: &str| !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit());
                ensure!(value.as_str().is_some_and(digits), "find: {field}: digits");
                sql += &format!(
                    " AND replace(replace(coalesce({column}, ''), ' ', ''), '-', '') LIKE '%' || ?"
                );
            } else {
                sql += &format!(" AND {column} {op} ?");
            }
        }
        Ok(sql)
    }
}

impl Find {
    /// At least one condition, and neither order nor limit: what a write of
    /// many rows may take.
    pub(crate) fn narrows(&self) -> bool {
        !self.conditions.is_empty()
            && self.order.is_none()
            && !self.descending
            && self.limit.is_none()
    }

    /// `ORDER BY` and `LIMIT` over a table with the key columns `keys`.
    pub(crate) fn tail(&self, keys: &[&str], has: impl Fn(&str) -> bool) -> anyhow::Result<String> {
        let way = if self.descending { "DESC" } else { "ASC" };
        ensure!(
            self.order.is_none_or(has),
            "find: no such column to order by"
        );
        let by = self.order.iter().chain(keys);
        let by: Vec<String> = by.map(|k| format!("{k} {way}")).collect();
        let limit = self.limit.map_or(-1, i64::from);
        Ok(format!("ORDER BY {} LIMIT {limit}", by.join(", ")))
    }

    /// The values the `?` of [`Find::condition`] take, in order.
    pub(crate) fn values(&self) -> impl Iterator<Item = &Value> {
        let taken = self.conditions.iter().filter(|c| c.1 != EMPTY);
        taken.map(|c| &c.2)
    }
}

/// The SQL that reads `field` of `def`.
fn column(def: &RecordType<'_>, field: &str) -> anyhow::Result<String> {
    if ["id", "created_at", "updated_at"].contains(&field) {
        return Ok(field.to_owned());
    }
    // The rows of one shape would drop out of the answer, the count and the
    // order, and nothing would say so.
    ensure!(
        !crate::shape_change::keys(def.changes).any(|k| k == field),
        "find: {}: {field:?} is changing its shape",
        def.name
    );
    let plain = |c: u8| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_';
    ensure!(
        field.bytes().all(plain) && def.schema["properties"].get(field).is_some(),
        "find: {} has no field {field:?}",
        def.name
    );
    Ok(format!("json_extract(data, '$.{field}')"))
}

/// `$query` with `$values` bound in order.
macro_rules! bind {
    ($query:expr, $values:expr) => {
        $values.fold($query, |q, v: &serde_json::Value| match v {
            serde_json::Value::Bool(b) => q.bind(*b),
            serde_json::Value::Number(n) if n.is_i64() => q.bind(n.as_i64()),
            serde_json::Value::Number(n) => q.bind(n.as_f64()),
            other => q.bind(other.as_str().map(str::to_owned)),
        })
    };
}
pub(crate) use bind;

/// A module's own records on one open read or transaction
/// ([`crate::module_db::Tx::records`], [`crate::module_db::Read::records`]).
/// Another module's type is refused. A row is `{id, version, data,
/// created_at, updated_at}`; one whose data is not JSON has `data: null`.
pub struct Records<'a> {
    conn: &'a mut SqliteConnection,
    own: Vec<RecordType<'a>>,
    sees: Sees,
}

impl<'a> Records<'a> {
    pub(crate) fn new(
        conn: &'a mut SqliteConnection,
        own: impl IntoIterator<Item = RecordType<'a>>,
        sees: Sees,
    ) -> Records<'a> {
        let own = own.into_iter().collect();
        Records { conn, own, sees }
    }

    /// `find`, narrowed to the rows of `type_` this reader may see.
    fn narrowed(&self, type_: &str, find: &Find) -> Result<Find, CommandError> {
        let find = find.clone();
        let Some(owner) = self.def(type_)?.owner else {
            return Ok(find);
        };
        match &self.sees {
            Sees::All => Ok(find),
            Sees::Own(id) => Ok(find.eq(owner, id.as_str())),
            // No row has an empty id.
            Sees::Nothing => Ok(find.eq("id", "")),
            Sees::Unsaid => Err(Sees::unsaid(type_).into()),
        }
    }

    fn def(&self, type_: &str) -> Result<RecordType<'a>, CommandError> {
        let found = self.own.iter().find(|d| d.name == type_).copied();
        Ok(found.ok_or_else(|| anyhow!("{type_:?} is not a record of this module"))?)
    }

    pub async fn get(&mut self, type_: &str, id: &str) -> Result<Option<Value>, CommandError> {
        let rows = self.find(type_, &Find::all().eq("id", id)).await?;
        Ok(rows.into_iter().next())
    }

    fn select(&self, what: &str, type_: &str, find: &Find) -> Result<String, CommandError> {
        let def = self.def(type_)?;
        let way = if find.descending { "DESC" } else { "ASC" };
        let mut wanted = find.condition(|f| column(&def, f))?;
        // A number is looked for in every row, and SQLite fails the whole
        // search on one whose data is no JSON. `CASE` reads no such row.
        if find.conditions.iter().any(|c| c.1 == PHONE_ENDS) {
            wanted = format!("CASE WHEN json_valid(data) THEN ({wanted}) ELSE 0 END");
        }
        Ok(format!(
            "SELECT {what} FROM {} WHERE {wanted} ORDER BY {} {way}, id {way} LIMIT {}",
            def.table,
            match find.order {
                Some(field) => column(&def, field)?,
                None => by_creation(find.conditions.iter().all(|c| c.0 == "created_at")).to_owned(),
            },
            find.limit.map_or(-1, i64::from),
        ))
    }

    /// Whole rows: id, version, data and times. For a write, or when you must
    /// know which row it is.
    pub async fn find(&mut self, type_: &str, find: &Find) -> Result<Vec<Value>, CommandError> {
        type Row = (String, i64, String, String, String);
        let RecordType {
            schema, changes, ..
        } = self.def(type_)?;
        // `null`, as for a row that is not JSON, when this program cannot read it.
        let row = |(id, version, data, created_at, updated_at): Row| {
            let data = serde_json::from_str(&data).ok();
            let data = data.and_then(|d| crate::shape_change::read(changes, d).ok());
            let mut data: Value = data.unwrap_or(Value::Null);
            known_only(schema, &mut data);
            json!({"id": id, "version": version, "data": data,
                   "created_at": created_at, "updated_at": updated_at})
        };
        let find = &self.narrowed(type_, find)?;
        let sql = self.select("id, version, data, created_at, updated_at", type_, find)?;
        let query = sqlx::query_as::<_, Row>(AssertSqlSafe(sql));
        let rows = bind!(query, find.values())
            .fetch_all(&mut *self.conn)
            .await
            .map_err(anyhow::Error::from)?;
        Ok(rows.into_iter().map(row).collect())
    }

    /// Only the data, read straight into your own type: for anything a visitor
    /// waits for. The driver copies every column of every row (sqlx-sqlite
    /// 0.9.1, `row.rs:31-45`). A row that does not fit says why.
    pub async fn find_as<T: DeserializeOwned>(
        &mut self,
        type_: &str,
        find: &Find,
    ) -> Result<Vec<serde_json::Result<T>>, CommandError> {
        let find = &self.narrowed(type_, find)?;
        let sql = self.select("data", type_, find)?;
        let query = sqlx::query_scalar::<_, String>(AssertSqlSafe(sql));
        let query = bind!(query, find.values());
        let rows = query.fetch_all(&mut *self.conn).await;
        let rows = rows.map_err(anyhow::Error::from)?;
        let changes = self.def(type_)?.changes;
        let one = |d: &String| {
            if changes.is_empty() {
                return serde_json::from_str(d);
            }
            let data = serde_json::from_str(d)?;
            let data = crate::shape_change::read(changes, data)
                .map_err(|why| serde::de::Error::custom(format!("{why:?}")))?;
            serde_json::from_value(data)
        };
        Ok(rows.iter().map(one).collect())
    }

    /// How many rows the conditions match; order and limit play no part.
    pub async fn count(&mut self, type_: &str, find: &Find) -> Result<i64, CommandError> {
        let find = &self.narrowed(type_, find)?;
        let def = self.def(type_)?;
        let sql = format!(
            "SELECT COUNT(*) FROM {} WHERE {}",
            def.table,
            find.condition(|f| column(&def, f))?
        );
        let query = sqlx::query_scalar::<_, i64>(AssertSqlSafe(sql));
        Ok(bind!(query, find.values())
            .fetch_one(&mut *self.conn)
            .await
            .map_err(anyhow::Error::from)?)
    }
}
