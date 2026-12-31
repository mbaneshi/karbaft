//! The licences catalogue as a source: licence rows to plain `Item`s. A second
//! source (another catalogue) is a new adapter like this one, not an engine change.

use karb_core::sdk::{CommandError, Read, Value, json};

use crate::model::Item;

/// What a page shows above the roadmap.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LicenseHeader {
    pub id: String,
    pub title: String,
    pub sector: String,
    pub issuer: Option<String>,
    pub source_url: String,
    pub retrieved_at: String,
}

/// The licence `id` as a header and items in `(kind, seq)` order; `None` when
/// there is no such licence, or nobody to ask for one. Text is carried
/// unchanged.
pub async fn from_license(
    read: &mut Read,
    id: &str,
) -> Result<Option<(LicenseHeader, Vec<Item>)>, CommandError> {
    let found = read.ask("licenses.one", json!({"id": id})).await?;
    let Some(l) = found.filter(|l| !l["licence"].is_null()) else {
        return Ok(None);
    };
    let text = |v: &Value| v.as_str().map(str::to_owned);
    let must = |v: &Value| text(v).unwrap_or_default();
    let head = &l["licence"];
    let id = must(&head["id"]);
    let items = l["items"].as_array().into_iter().flatten();
    let items = items
        .map(|i| Item {
            key: format!("{id}:{}:{}", must(&i["kind"]), i["seq"]),
            kind: must(&i["kind"]),
            label: must(&i["label"]),
            description: text(&i["description"]),
            amount: text(&i["amount"]),
        })
        .collect();
    let header = LicenseHeader {
        title: must(&head["title"]),
        sector: must(&head["sector"]),
        issuer: text(&head["issuer"]),
        source_url: must(&head["source_url"]),
        retrieved_at: must(&head["retrieved_at"]),
        id,
    };
    Ok(Some((header, items)))
}
