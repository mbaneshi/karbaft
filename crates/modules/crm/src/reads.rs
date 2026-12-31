//! What another module may read of the contacts, by name.

use karb_core::sdk::{CommandError, ModuleBuilder, NamedRead, Read, Value, json};

pub(crate) fn register(m: &mut ModuleBuilder) {
    m.named_read(
        NamedRead::new("crm.contact")
            .value("contact")
            .gives(&["contact_name"])
            .narrow_by(&["id"])
            .load(|read, asked| Box::pin(contact(read, asked))),
    );
}

/// The contact's name for another module's list: `null` for the contact when
/// it is gone, for the name when it has none.
async fn contact(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let id = asked["id"].as_str().unwrap_or_default();
    let row = read.records().get("crm_contact", id).await?;
    let data = row.map_or(Value::Null, |mut r| r["data"].take());
    if data.is_null() {
        return Ok(json!({ "contact": null }));
    }
    // A name stored as a number is read as text.
    let name = match &data["name"] {
        Value::Null => Value::Null,
        Value::String(s) => json!(s),
        other => json!(other.to_string()),
    };
    Ok(json!({"contact": {"contact_name": name}}))
}
