//! The three writes of the week plan's table (`content_plan`), for the
//! server's plan commands. **Direct calls from the server**
//! (`karb-server`'s `content_plan.rs`, built with the `content` feature), on the caller's connection and
//! transaction: the server keeps the permission, the site's time zone, the
//! audit entry and the commit. The table is this module's.

use karb_core::sdk::sqlx::{self, SqliteConnection};

/// Puts a post on a channel on a day (the caller has checked it is not there).
pub async fn plan_add(
    conn: &mut SqliteConnection,
    id: &str,
    post_id: &str,
    channel: &str,
    day: &str,
    created_by: &str,
    created_at: &str,
) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO content_plan (id, post_id, channel, day, created_by, created_at) \
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(post_id)
    .bind(channel)
    .bind(day)
    .bind(created_by)
    .bind(created_at)
    .execute(conn)
    .await?;
    Ok(())
}

/// Moves a planned post to another day.
pub async fn plan_set_day(conn: &mut SqliteConnection, id: &str, day: &str) -> sqlx::Result<()> {
    sqlx::query("UPDATE content_plan SET day = ? WHERE id = ?")
        .bind(day)
        .bind(id)
        .execute(conn)
        .await?;
    Ok(())
}

/// Takes a post out of the plan.
pub async fn plan_remove(conn: &mut SqliteConnection, id: &str) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM content_plan WHERE id = ?")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(())
}
