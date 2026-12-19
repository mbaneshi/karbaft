//! A licence's items as plain data, for modules that build on the catalogue
//! (journeys). Read-only; the one public seam besides the pages.

use karb_core::sdk::{Read, sqlx};

/// One catalogue item, text as stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LicenseItem {
    pub kind: String,
    pub seq: i64,
    pub label: String,
    pub description: Option<String>,
    pub amount: Option<String>,
}

/// A licence's header facts and its items in `(kind, seq)` order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LicenseItems {
    pub id: String,
    pub title: String,
    pub sector: String,
    pub issuer: Option<String>,
    pub source_url: String,
    pub retrieved_at: String,
    pub items: Vec<LicenseItem>,
}

type ItemRow = (String, i64, String, Option<String>, Option<String>);
type HeadRow = (String, String, String, Option<String>, String, String);

/// The licence `id` with its items, or `None` when there is no such licence.
pub async fn items(read: &mut Read, id: &str) -> Result<Option<LicenseItems>, sqlx::Error> {
    let head: Option<HeadRow> = sqlx::query_as(
        "SELECT id, title, sector, issuer, source_url, retrieved_at
         FROM licenses_license WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(read.conn())
    .await?;
    let Some((id, title, sector, issuer, source_url, retrieved_at)) = head else {
        return Ok(None);
    };
    let rows: Vec<ItemRow> = sqlx::query_as(
        "SELECT kind, seq, label, description, amount FROM licenses_item
         WHERE license_id = ? ORDER BY kind, seq",
    )
    .bind(&id)
    .fetch_all(read.conn())
    .await?;
    let items = rows
        .into_iter()
        .map(|(kind, seq, label, description, amount)| LicenseItem {
            kind,
            seq,
            label,
            description,
            amount,
        })
        .collect();
    Ok(Some(LicenseItems {
        id,
        title,
        sector,
        issuer,
        source_url,
        retrieved_at,
        items,
    }))
}
