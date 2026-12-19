//! The licences catalogue as a source: licence rows to plain `Item`s. A second
//! source (another catalogue) is a new adapter like this one, not an engine change.

use karb_core::sdk::{Read, sqlx};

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
/// there is no such licence. Text is carried unchanged.
pub async fn from_license(
    read: &mut Read,
    id: &str,
) -> Result<Option<(LicenseHeader, Vec<Item>)>, sqlx::Error> {
    let Some(l) = karb_module_licenses::items(read, id).await? else {
        return Ok(None);
    };
    let items = l
        .items
        .into_iter()
        .map(|i| Item {
            key: format!("{}:{}:{}", l.id, i.kind, i.seq),
            kind: i.kind,
            label: i.label,
            description: i.description,
            amount: i.amount,
        })
        .collect();
    let header = LicenseHeader {
        id: l.id,
        title: l.title,
        sector: l.sector,
        issuer: l.issuer,
        source_url: l.source_url,
        retrieved_at: l.retrieved_at,
    };
    Ok(Some((header, items)))
}
