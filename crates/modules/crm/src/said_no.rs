//! The one do-not-contact rule: a business that said no, or where anyone
//! said no, is closed to every message to a person outside.

use crate::outreach::other;
use karb_core::sdk::{CommandError, SqliteConnection, sqlx};

/// Whether the business with this id is closed to contact.
pub(crate) async fn business_said_no(
    conn: &mut SqliteConnection,
    business: &str,
) -> Result<bool, CommandError> {
    let said: i64 = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM crm_crm_business
                       WHERE id = ?1 AND json_extract(data, '$.do_not_contact') = 1)
             OR EXISTS(SELECT 1 FROM crm_crm_contact
                       WHERE json_extract(data, '$.business') = ?1
                         AND json_extract(data, '$.do_not_contact') = 1)",
    )
    .bind(business)
    .fetch_one(conn)
    .await
    .map_err(other)?;
    Ok(said != 0)
}
