//! SQL helpers shared by browse, history, query and put: identifier
//! quoting, typed binds and reading any SQLite value as JSON.

use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use sqlx::sqlite::{SqliteArguments, SqliteRow};
use sqlx::{Row, TypeInfo, ValueRef};

/// `"name"` with inner quotes doubled. Names come from `sqlite_schema` and
/// `pragma table_info`, never from the request, but are quoted anyway.
pub(crate) fn ident(name: &str) -> String {
    if name == "rowid" {
        return "rowid".to_owned();
    }
    format!("\"{}\"", name.replace('"', "\"\""))
}

/// A value to bind, from JSON.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Bind {
    Null,
    Int(i64),
    Real(f64),
    Text(String),
}

impl Bind {
    /// Booleans bind as 0/1 (SQLite and `json_extract` store them so);
    /// arrays and objects as their JSON text.
    pub(crate) fn from_json(v: &Value) -> Bind {
        match v {
            Value::Null => Bind::Null,
            Value::Bool(b) => Bind::Int(i64::from(*b)),
            Value::Number(n) => match n.as_i64() {
                Some(i) => Bind::Int(i),
                None => Bind::Real(n.as_f64().unwrap_or(0.0)),
            },
            Value::String(s) => Bind::Text(s.clone()),
            other => Bind::Text(other.to_string()),
        }
    }
}

pub(crate) fn bind_all<'q>(
    mut q: sqlx::query::Query<'q, sqlx::Sqlite, SqliteArguments>,
    binds: &'q [Bind],
) -> sqlx::query::Query<'q, sqlx::Sqlite, SqliteArguments> {
    for b in binds {
        q = match b {
            Bind::Null => q.bind(None::<String>),
            Bind::Int(i) => q.bind(*i),
            Bind::Real(f) => q.bind(*f),
            Bind::Text(s) => q.bind(s.as_str()),
        };
    }
    q
}

/// Column `i` of `row` as JSON: integers and reals as numbers, text as a
/// string, blobs as base64 text, NULL as null.
pub(crate) fn read(row: &SqliteRow, i: usize) -> Value {
    let Ok(raw) = row.try_get_raw(i) else {
        return Value::Null;
    };
    if raw.is_null() {
        return Value::Null;
    }
    let ty = raw.type_info().name().to_owned();
    match ty.as_str() {
        "INTEGER" => row.try_get::<i64, _>(i).map_or(Value::Null, |v| json!(v)),
        "REAL" => row.try_get::<f64, _>(i).map_or(Value::Null, |v| json!(v)),
        "BLOB" => row
            .try_get::<Vec<u8>, _>(i)
            .map_or(Value::Null, |v| json!(STANDARD.encode(v))),
        _ => row
            .try_get::<String, _>(i)
            .map_or(Value::Null, Value::String),
    }
}

/// Text form of a key value: a number or the string itself.
pub(crate) fn key_text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}
