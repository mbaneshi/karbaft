//! Whether a host was made for a prospect or a customer.
//!
//! Why SQL: a customer's domain is matched lowered, trimmed and without its
//! last `/` or `.`, which a `Find` can't say.
//!
//! This question keeps a customer's site from being shown to all: when it
//! can't be read, a row that is no JSON included, the answer is an error and
//! the listing is refused, never "nobody's".

use karb_core::sdk::{SqliteConnection, anyhow, sqlx};

/// Whether `host` is a site of the demo-request flow or a customer's: any
/// site request of that name, or any customer site of that id or domain.
pub async fn made_for_a_prospect(conn: &mut SqliteConnection, host: &str) -> anyhow::Result<bool> {
    let name = host.split('.').next().unwrap_or_default();
    let found: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM fleet_fleet_site_request
                        WHERE json_extract(data, '$.site') = ?1)
             OR EXISTS(SELECT 1 FROM fleet_fleet_customer_site
                        WHERE lower(json_extract(data, '$.site_id')) = ?1
                           OR rtrim(lower(trim(json_extract(data, '$.domain'))), './')
                              IN (?2, 'https://' || ?2))",
    )
    .bind(name)
    .bind(host)
    .fetch_one(conn)
    .await?;
    Ok(found)
}
