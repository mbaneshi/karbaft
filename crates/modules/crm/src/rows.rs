//! The module's own records, read through the kernel's `Records` instead of
//! SQL. A function here takes `&mut Records`, which a `Read` (a preview, a
//! page) and a `Tx` (the decision that is then written) both open.
//!
//! The forms that take a bare connection (`outreach::fetch`) stay beside these
//! until their last caller has moved; the last set of this module deletes them.

use karb_core::sdk::{CommandError, Find, Records, Value, anyhow};
use serde::de::DeserializeOwned;

/// A stored row that is not JSON is an error, never an empty record. The
/// message says nothing of what is in it.
fn unreadable() -> CommandError {
    CommandError::Other(anyhow::anyhow!("a stored crm row is not JSON"))
}

/// The data of a row as `Records::find` gives it.
pub(crate) fn data(row: &mut Value) -> Result<Value, CommandError> {
    match row["data"].take() {
        Value::Null => Err(unreadable()),
        data => Ok(data),
    }
}

/// One row's `(data, version)` by id.
pub(crate) async fn record(
    records: &mut Records<'_>,
    type_: &str,
    id: &str,
) -> Result<Option<(Value, i64)>, CommandError> {
    let Some(mut row) = records.get(type_, id).await? else {
        return Ok(None);
    };
    let version = row["version"].as_i64().unwrap_or_default();
    Ok(Some((data(&mut row)?, version)))
}

/// A row that an `x-ref` guarantees; its absence is an internal error.
pub(crate) async fn record_ref(
    records: &mut Records<'_>,
    type_: &str,
    id: &str,
) -> Result<(Value, i64), CommandError> {
    let found = record(records, type_, id).await?;
    found.ok_or_else(|| CommandError::Other(anyhow::anyhow!("a referenced crm row is missing")))
}

/// The data of each row as `T`, whose fields all have a default. A row that
/// is JSON but no record names nothing (`T::default()`), as `json_extract`
/// has it; one that is not JSON is an error.
pub(crate) async fn typed<T: DeserializeOwned + Default>(
    records: &mut Records<'_>,
    type_: &str,
    find: &Find,
) -> Result<Vec<T>, CommandError> {
    let read = |row: serde_json::Result<T>| match row {
        Ok(row) => Ok(row),
        Err(e) if e.is_data() => Ok(T::default()),
        Err(_) => Err(unreadable()),
    };
    let found = records.find_as(type_, find).await?;
    found.into_iter().map(read).collect()
}

/// A stored text, `default` where there is none (`COALESCE`). Any other kind
/// of value is an error: no schema of this module lets one in.
pub(crate) fn text_or<'v>(v: &'v Value, default: &'v str) -> Result<&'v str, CommandError> {
    match v {
        Value::Null => Ok(default),
        Value::String(s) => Ok(s),
        _ => Err(CommandError::Other(anyhow::anyhow!(
            "a stored crm row holds no text where one belongs"
        ))),
    }
}
