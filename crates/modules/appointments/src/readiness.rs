//! What the owner still has to fill in before booking opens to visitors: the
//! first missing step, as the dashboard screen it is filled on.
//!
//! This is a **direct call from the server** (`karb-server`'s `readiness.rs`
//! calls it when the `appointments` feature is built), not a command: the
//! question is asked while the module is switched off too, and a command is
//! refused while its module is off. A hook the module declares and the
//! registry answers for any module (so the server need not name booking at
//! all) would replace this call; until then this is the one place the booking
//! tables are read for readiness. It reads only this module's tables and
//! changes nothing.

use karb_core::sdk::{SqliteConnection, sqlx};

macro_rules! active {
    ($row:literal) => {
        concat!("coalesce(json_extract(", $row, ".data, '$.active'), 1) = 1")
    };
}

/// A service a visitor can find a time for: with a provider who has hours,
/// or, needing none, a resource that has hours.
const BOOKABLE: &str = concat!(
    "SELECT EXISTS(SELECT 1 FROM appointments_service s WHERE ",
    active!("s"),
    " AND CASE WHEN coalesce(json_extract(s.data, '$.needs_provider'), 1) = 1
       THEN EXISTS(SELECT 1 FROM appointments_provider_service l
         JOIN appointments_provider p ON p.id = json_extract(l.data, '$.provider')
         WHERE json_extract(l.data, '$.service') = s.id AND ",
    active!("p"),
    " AND (EXISTS(SELECT 1 FROM appointments_availability_rule r
             WHERE json_extract(r.data, '$.provider') = p.id)
           OR EXISTS(SELECT 1 FROM appointments_availability_override o
             WHERE json_extract(o.data, '$.kind') = 'open'
               AND coalesce(json_extract(o.data, '$.provider'), p.id) = p.id)))
       ELSE EXISTS(SELECT 1 FROM appointments_availability_rule r
         WHERE json_extract(r.data, '$.unit') IS NOT NULL) END)"
);

/// Each step's test, in the order the owner fills them.
const STEPS: [(&str, &str); 4] = [
    (
        "SELECT EXISTS(SELECT 1 FROM appointments_location)",
        "/e/location",
    ),
    (
        concat!(
            "SELECT EXISTS(SELECT 1 FROM appointments_service s WHERE ",
            active!("s"),
            ")"
        ),
        "/e/service",
    ),
    (
        concat!(
            "SELECT EXISTS(SELECT 1 FROM appointments_service s
             WHERE coalesce(json_extract(s.data, '$.needs_provider'), 1) = 0)
             OR EXISTS(SELECT 1 FROM appointments_provider p WHERE ",
            active!("p"),
            ")"
        ),
        "/e/provider",
    ),
    (
        "SELECT EXISTS(SELECT 1 FROM appointments_service s
         WHERE coalesce(json_extract(s.data, '$.needs_provider'), 1) = 0)
         OR EXISTS(SELECT 1 FROM appointments_provider_service)",
        "/e/provider_service",
    ),
];

/// The dashboard screen of the first missing step, or `None` when a visitor
/// can already find a time. When every step holds but nothing is bookable,
/// the answer is the booking settings screen. Answers the same whether the
/// module is on or off.
pub async fn first_missing_step(conn: &mut SqliteConnection) -> sqlx::Result<Option<&'static str>> {
    if holds(conn, BOOKABLE).await? {
        return Ok(None);
    }
    for (sql, path) in STEPS {
        if !holds(conn, sql).await? {
            return Ok(Some(path));
        }
    }
    Ok(Some("/appointments/settings"))
}

async fn holds(conn: &mut SqliteConnection, sql: &'static str) -> sqlx::Result<bool> {
    sqlx::query_scalar(sql).fetch_one(&mut *conn).await
}

/// For the owner's first-steps list: whether the site has booking hours at
/// all, whether any provider or any of those hours is still as a pack wrote
/// it (`system` made it), and whether it has a provider. A direct call from
/// the server, like [`first_missing_step`]; reads only, answers the same
/// whether the module is on or off.
pub async fn hours_as_seeded(conn: &mut SqliteConnection) -> sqlx::Result<(bool, bool, bool)> {
    sqlx::query_as(
        "SELECT EXISTS (SELECT 1 FROM appointments_availability_rule), \
           EXISTS (SELECT 1 FROM appointments_availability_rule \
             WHERE COALESCE(updated_by, created_by) = 'system') \
           OR EXISTS (SELECT 1 FROM appointments_provider \
             WHERE COALESCE(updated_by, created_by) = 'system'), \
           EXISTS (SELECT 1 FROM appointments_provider)",
    )
    .fetch_one(&mut *conn)
    .await
}
