//! Whether booking can open: what the owner still has to fill in.
//!
//! Why SQL: rows that must exist for one another across five records, a field
//! that counts as yes when it is missing, and who made a row, which `Find`
//! can't say.
//!
//! A row that is not JSON: the database refuses to store such a service,
//! provider, link or hours rule (their indexes read into them). A broken place
//! still counts as a place, as before.

use karb_core::sdk::{CommandError, Read, anyhow, sqlx};

/// A service a visitor can find a time for: with a provider who has hours,
/// or, needing none, a resource that has hours. Each `+` lets SQLite use the
/// index of the reference beside it.
const BOOKABLE: &str = "
SELECT EXISTS(SELECT 1 FROM appointments_service s
  WHERE coalesce(json_extract(s.data, '$.active'), 1) = 1
    AND CASE WHEN coalesce(json_extract(s.data, '$.needs_provider'), 1) = 1
      THEN EXISTS(SELECT 1 FROM appointments_provider_service l
        JOIN appointments_provider p ON p.id = json_extract(l.data, '$.provider')
        WHERE json_extract(l.data, '$.service') = +s.id
          AND coalesce(json_extract(p.data, '$.active'), 1) = 1
          AND (EXISTS(SELECT 1 FROM appointments_availability_rule r
                 WHERE json_extract(r.data, '$.provider') = +p.id)
               OR EXISTS(SELECT 1 FROM appointments_availability_override o
                 WHERE json_extract(o.data, '$.kind') = 'open'
                   AND coalesce(json_extract(o.data, '$.provider'), p.id) = p.id)))
      ELSE EXISTS(SELECT 1 FROM appointments_availability_rule r
        WHERE json_extract(r.data, '$.unit') IS NOT NULL) END)";

/// In the order the owner fills them in: a place; an active service; a
/// provider, unless a service needs none; a link between the two, unless so.
const STEPS: &str = "
SELECT EXISTS(SELECT 1 FROM appointments_location),
  EXISTS(SELECT 1 FROM appointments_service s
    WHERE coalesce(json_extract(s.data, '$.active'), 1) = 1),
  EXISTS(SELECT 1 FROM appointments_service s
    WHERE coalesce(json_extract(s.data, '$.needs_provider'), 1) = 0)
    OR EXISTS(SELECT 1 FROM appointments_provider p
      WHERE coalesce(json_extract(p.data, '$.active'), 1) = 1),
  EXISTS(SELECT 1 FROM appointments_service s
    WHERE coalesce(json_extract(s.data, '$.needs_provider'), 1) = 0)
    OR EXISTS(SELECT 1 FROM appointments_provider_service)";

/// Any hours; any hours or provider still as `system`, a pack, wrote them; any
/// provider.
const SEEDED: &str = "
SELECT EXISTS(SELECT 1 FROM appointments_availability_rule),
  EXISTS(SELECT 1 FROM appointments_availability_rule
    WHERE coalesce(updated_by, created_by) = 'system')
    OR EXISTS(SELECT 1 FROM appointments_provider
      WHERE coalesce(updated_by, created_by) = 'system'),
  EXISTS(SELECT 1 FROM appointments_provider)";

/// Whether a visitor can already find a time for some service.
pub(crate) async fn bookable(read: &mut Read) -> Result<bool, CommandError> {
    Ok(sqlx::query_scalar(BOOKABLE)
        .fetch_one(read.conn())
        .await
        .map_err(anyhow::Error::from)?)
}

/// Which of the four steps are done.
pub(crate) async fn steps(read: &mut Read) -> Result<(bool, bool, bool, bool), CommandError> {
    Ok(sqlx::query_as(STEPS)
        .fetch_one(read.conn())
        .await
        .map_err(anyhow::Error::from)?)
}

/// For the owner's first-steps list: whether the site has booking hours at
/// all, whether any provider or any of those hours is still as a pack wrote
/// it (`system` made it), and whether it has a provider. A direct call from
/// the server, like [`crate::first_missing_step`]; the same whether the
/// module is on or off.
pub async fn hours_as_seeded(read: &mut Read) -> Result<(bool, bool, bool), CommandError> {
    Ok(sqlx::query_as(SEEDED)
        .fetch_one(read.conn())
        .await
        .map_err(anyhow::Error::from)?)
}
