//! A licence's items as plain data, for modules that build on the catalogue
//! (journeys). Read-only; the one public seam besides the pages.

use std::collections::HashSet;

use karb_core::sdk::{Read, sqlx};

/// One catalogue item, text as stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LicenseItem {
    pub kind: String,
    pub seq: i64,
    pub label: String,
    pub description: Option<String>,
    pub amount: Option<String>,
    /// Inquiries only: the gateway that answers (v2 import).
    pub gateway: Option<String>,
    /// Inquiries only: «برخط» or «غیر برخط», as the source writes it.
    pub mode: Option<String>,
    /// Inquiries only: the authority that answers.
    pub answered_by: Option<String>,
    /// An inquiry that most licences ask for; false until `licenses.derive` ran.
    pub is_base_kit: bool,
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
    /// Who may apply, as the source writes it (v2 import).
    pub receiver_types: Option<String>,
    pub for_person: bool,
    pub for_company: bool,
    pub for_foreign: bool,
    /// Licences with exactly the same requirements, this one included; 0 when
    /// `licenses.derive` has not run or the licence has nothing to compare.
    pub family_size: i64,
    pub items: Vec<LicenseItem>,
}

type ItemRow = (
    String,
    i64,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
);
type HeadRow = (String, String, String, Option<String>, String, String);
type MetaRow = (Option<String>, bool, bool, bool, Option<String>);

/// The licence `id` with its items, or `None` when there is no such licence.
/// The v2 fields are read from the side tables: a site that never imported
/// them, or never ran `licenses.derive`, gets the raw fields and "no family,
/// no base kit", not an error.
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
    let meta: Option<MetaRow> = sqlx::query_as(
        "SELECT receiver_types, for_person, for_company, for_foreign, family_id
         FROM licenses_license_meta WHERE license_id = ?",
    )
    .bind(&id)
    .fetch_optional(read.conn())
    .await?;
    let (receiver_types, for_person, for_company, for_foreign, family_id) =
        meta.unwrap_or((None, false, false, false, None));
    let family_size: i64 = match &family_id {
        Some(f) => sqlx::query_scalar("SELECT size FROM licenses_family WHERE id = ?")
            .bind(f)
            .fetch_optional(read.conn())
            .await?
            .unwrap_or(0),
        None => 0,
    };
    // Same trimming as the derivation, so a label matches exactly as it was counted.
    let base_kit: HashSet<String> =
        sqlx::query_scalar("SELECT label FROM licenses_check WHERE is_base_kit = 1")
            .fetch_all(read.conn())
            .await?
            .into_iter()
            .collect();
    let rows: Vec<ItemRow> = sqlx::query_as(
        "SELECT i.kind, i.seq, i.label, i.description, i.amount, m.gateway, m.mode, m.answered_by
         FROM licenses_item i
         LEFT JOIN licenses_item_meta m
           ON m.license_id = i.license_id AND m.kind = i.kind AND m.seq = i.seq
         WHERE i.license_id = ? ORDER BY i.kind, i.seq",
    )
    .bind(&id)
    .fetch_all(read.conn())
    .await?;
    let items = rows
        .into_iter()
        .map(
            |(kind, seq, label, description, amount, gateway, mode, answered_by)| {
                let is_base_kit = kind == "inquiry" && base_kit.contains(label.trim());
                LicenseItem {
                    kind,
                    seq,
                    label,
                    description,
                    amount,
                    gateway,
                    mode,
                    answered_by,
                    is_base_kit,
                }
            },
        )
        .collect();
    Ok(Some(LicenseItems {
        id,
        title,
        sector,
        issuer,
        source_url,
        retrieved_at,
        receiver_types,
        for_person,
        for_company,
        for_foreign,
        family_size,
        items,
    }))
}

/// Whether the catalogue holds any licence (a plain read function, like
/// [`items`]): another module's page asks before it offers a search.
pub async fn has_licences(read: &mut Read) -> Result<bool, sqlx::Error> {
    let one: Option<i64> = sqlx::query_scalar("SELECT 1 FROM licenses_license LIMIT 1")
        .fetch_optional(read.conn())
        .await?;
    Ok(one.is_some())
}
