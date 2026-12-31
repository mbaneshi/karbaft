//! Whether a host was made for a prospect or a customer.
//!
//! Why SQL: a customer's domain is matched lowered, trimmed and without its
//! last `/` or `.`, which a `Find` can't say.
//!
//! This question keeps a customer's site from being shown to all: when it
//! can't be read, a row that is no JSON included, the answer is an error and
//! the listing is refused, never "nobody's".

use karb_core::sdk::{CommandError, Read, anyhow, sqlx};

/// A site request of the name `?1`, or a customer site of that id or of the
/// domain `?2`. The record's hook asks the same, inside its own write.
pub(crate) const PROSPECT: &str = "
SELECT EXISTS(SELECT 1 FROM fleet_fleet_site_request
               WHERE json_extract(data, '$.site') = ?1)
    OR EXISTS(SELECT 1 FROM fleet_fleet_customer_site
               WHERE lower(json_extract(data, '$.site_id')) = ?1
                  OR rtrim(lower(trim(json_extract(data, '$.domain'))), './')
                     IN (?2, 'https://' || ?2))";

/// The name a host's site would carry: its first label.
pub(crate) fn name_of(host: &str) -> &str {
    host.split('.').next().unwrap_or_default()
}

pub(crate) async fn made_for_a_prospect(read: &mut Read, host: &str) -> Result<bool, CommandError> {
    let found = sqlx::query_scalar(PROSPECT)
        .bind(name_of(host))
        .bind(host)
        .fetch_one(read.conn())
        .await
        .map_err(anyhow::Error::from)?;
    Ok(found)
}
