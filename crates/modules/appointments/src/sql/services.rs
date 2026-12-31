//! The services a page section lists.
//!
//! Why SQL: a page's source is handed a read that carries no module's records,
//! and `Find` refuses every type on it.
//!
//! A row that is not JSON: the database refuses to store such a service (its
//! index reads into it). One that can't be read as a service is an error of
//! the section, as before.

use crate::model::Service;
use karb_core::sdk::{CommandError, Read, anyhow, sqlx};

/// Every service, the oldest first.
const SERVICES: &str = "SELECT data FROM appointments_service ORDER BY created_at, id";

/// Every service of the site, the oldest first.
pub(crate) async fn services(read: &mut Read) -> Result<Vec<Service>, CommandError> {
    let rows: Vec<String> = sqlx::query_scalar(SERVICES)
        .fetch_all(read.conn())
        .await
        .map_err(anyhow::Error::from)?;
    let typed = |data: &String| serde_json::from_str(data);
    let services: Result<_, _> = rows.iter().map(typed).collect();
    Ok(services.map_err(anyhow::Error::from)?)
}
