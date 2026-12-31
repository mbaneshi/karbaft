//! What another module may read of the requests, by name (the task rules make
//! a task for a new one, and it says when a drafted follow-up waits). Ids and
//! yes/no only: nothing of the person.

use karb_core::sdk::{CommandError, Find, ModuleBuilder, NamedRead, Read, Value, anyhow, json};

pub(crate) fn register(m: &mut ModuleBuilder) {
    m.named_read(
        NamedRead::new("leads.new_since")
            .rows("requests")
            .gives(&["id", "drafted", "unreadable"])
            .narrow_by(&["since"])
            .load(|read, asked| Box::pin(new_since(read, asked))),
    );
    m.named_read(
        NamedRead::new("leads.one")
            .value("request")
            .gives(&["is_new"])
            .narrow_by(&["id"])
            .load(|read, asked| Box::pin(one(read, asked))),
    );
}

/// Whether nobody has answered yet; a row without a status is new.
fn is_new(row: &Value) -> Result<bool, CommandError> {
    let data = &row["data"];
    if data.is_null() {
        return Err(anyhow::anyhow!("lead {}: its data is not JSON", row["id"]).into());
    }
    Ok(data["status"].is_null() || data["status"] == "new")
}

/// The new requests that came at `since` (as `to_db` writes it) or later, the
/// oldest first. `drafted`: a follow-up to it waits for a person's decision.
/// `unreadable`: nobody can say whether it is new; whoever asks leaves it out
/// and counts it, and has the others.
async fn new_since(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let since = asked["since"].as_str().unwrap_or_default();
    let found = Find::all().ge("created_at", since);
    let drafted = read.proposed("lead.followup.send").await?;
    let mut requests = Vec::new();
    for row in read.records().find("lead", &found).await? {
        let new = is_new(&row);
        if !matches!(new, Ok(false)) {
            let waits = drafted.iter().any(|id| row["id"] == id.as_str());
            let id = &row["id"];
            requests.push(json!({"id": id, "drafted": waits, "unreadable": new.is_err()}));
        }
    }
    Ok(json!({ "requests": requests }))
}

/// One request; `null` when it is gone.
async fn one(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let id = asked["id"].as_str().unwrap_or_default();
    let Some(row) = read.records().get("lead", id).await? else {
        return Ok(json!({ "request": null }));
    };
    Ok(json!({"request": {"is_new": is_new(&row)?}}))
}
