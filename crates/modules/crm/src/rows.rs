//! The module's own records, read through the kernel's `Records` instead of
//! SQL. A function here takes `&mut Records`, which a `Read` (a preview, a
//! page) and a `Tx` (the decision that is then written) both open.
//!
//! The forms that take a bare connection (`outreach::fetch`) stay beside these
//! until their last caller has moved; the last set of this module deletes them.

use karb_core::sdk::{CommandError, Records, Value, anyhow};

/// A stored row that is not JSON is an error, never an empty record. The
/// message says nothing of what is in it.
fn unreadable() -> CommandError {
    CommandError::Other(anyhow::anyhow!("a stored crm row is not JSON"))
}

/// The data of a row as `Records::find` gives it.
fn data(row: &mut Value) -> Result<Value, CommandError> {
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
