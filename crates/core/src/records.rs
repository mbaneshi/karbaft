//! Reads of a module's own records without SQL: [`Records`] on a [`Find`].
//! A module names a type and fields; the kernel builds the SQL from the type's
//! table and checked field names, and binds every value. It writes
//! `json_extract(data, '$.f')`, as modules do, so their indexes still serve.
//!
//! Not here: `OR`, `IN`, a free `LIKE`, a join, a sum, chosen columns, any write.

use crate::command::CommandError;
use crate::record_type::RecordType;
use anyhow::{anyhow, ensure};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, SqliteConnection};

/// The one condition that is not an operator of the database.
const PHONE_ENDS: &str = "phone ends";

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

    /// A phone number in `field` that ends with `digits`, whatever spaces and
    /// hyphens it was stored with. A narrowing: the caller still compares the
    /// number's normal form.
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
    fn condition(&self, def: &RecordType<'_>) -> anyhow::Result<String> {
        let mut sql = "1".to_owned();
        for (field, op, value) in &self.conditions {
            let plain = value.is_string() || value.is_number() || value.is_boolean();
            ensure!(plain, "find: {field}: a text, a number or yes/no");
            let column = column(def, field)?;
            if *op == PHONE_ENDS {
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

/// The SQL that reads `field` of `def`.
fn column(def: &RecordType<'_>, field: &str) -> anyhow::Result<String> {
    if ["id", "created_at", "updated_at"].contains(&field) {
        return Ok(field.to_owned());
    }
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
    own: Vec<RecordType<'a>>,
}

type Row = (String, i64, String, String, String);

impl<'a> Records<'a> {
    pub(crate) fn new(
        conn: &'a mut SqliteConnection,
        own: impl IntoIterator<Item = RecordType<'a>>,
    ) -> Records<'a> {
        let own = own.into_iter().collect();
        Records { conn, own }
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
        Ok(format!(
            "SELECT {what} FROM {} WHERE {} ORDER BY {} {way}, id {way} LIMIT {}",
            def.table,
            find.condition(&def)?,
            column(&def, find.order.unwrap_or("created_at"))?,
            find.limit.map_or(-1, i64::from),
        ))
    }

    async fn stored(&mut self, type_: &str, find: &Find) -> Result<Vec<Row>, CommandError> {
        let sql = self.select("id, version, data, created_at, updated_at", type_, find)?;
        let query = sqlx::query_as::<_, Row>(AssertSqlSafe(sql));
        Ok(bind!(query, find.conditions.iter().map(|c| &c.2))
            .fetch_all(&mut *self.conn)
            .await
            .map_err(anyhow::Error::from)?)
    }

    pub async fn find(&mut self, type_: &str, find: &Find) -> Result<Vec<Value>, CommandError> {
        let row = |(id, version, data, created_at, updated_at): Row| {
            let data: Value = serde_json::from_str(&data).unwrap_or(Value::Null);
            json!({"id": id, "version": version, "data": data,
                   "created_at": created_at, "updated_at": updated_at})
        };
        let rows = self.stored(type_, find).await?;
        Ok(rows.into_iter().map(row).collect())
    }

    /// As [`Records::find`], each row's data read once, into the module's own
    /// type: `(id, version, data)`. A row that does not fit it says why.
    pub async fn find_as<T: DeserializeOwned>(
        &mut self,
        type_: &str,
        find: &Find,
    ) -> Result<Vec<(String, i64, serde_json::Result<T>)>, CommandError> {
        let rows = self.stored(type_, find).await?;
        let row = |r: Row| (r.0, r.1, serde_json::from_str(&r.2));
        Ok(rows.into_iter().map(row).collect())
    }

    /// [`Records::find_as`], data alone: for a public page, as the driver
    /// copies every column of every row (sqlx-sqlite 0.9.1, `row.rs:31-45`).
    pub async fn find_values<T: DeserializeOwned>(
        &mut self,
        type_: &str,
        find: &Find,
    ) -> Result<Vec<serde_json::Result<T>>, CommandError> {
        let sql = self.select("data", type_, find)?;
        let query = sqlx::query_scalar::<_, String>(AssertSqlSafe(sql));
        let query = bind!(query, find.conditions.iter().map(|c| &c.2));
        let rows = query.fetch_all(&mut *self.conn).await;
        let rows = rows.map_err(anyhow::Error::from)?;
        Ok(rows.iter().map(|d| serde_json::from_str(d)).collect())
    }

    /// How many rows the conditions match; order and limit play no part.
    pub async fn count(&mut self, type_: &str, find: &Find) -> Result<i64, CommandError> {
        let def = self.def(type_)?;
        let sql = format!(
            "SELECT COUNT(*) FROM {} WHERE {}",
            def.table,
            find.condition(&def)?
        );
        let query = sqlx::query_scalar::<_, i64>(AssertSqlSafe(sql));
        Ok(bind!(query, find.conditions.iter().map(|c| &c.2))
            .fetch_one(&mut *self.conn)
            .await
            .map_err(anyhow::Error::from)?)
    }
}
