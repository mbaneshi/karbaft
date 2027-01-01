//! The statements of the translations ([`crate::translation`]), moved as they
//! stood: the table `translation`, and reads of what it translates.

use sqlx::SqliteConnection;

/// `(data, published)` of one translation.
pub(crate) async fn row(
    conn: &mut SqliteConnection,
    target_type: &str,
    target_id: &str,
    lang: &str,
) -> sqlx::Result<Option<(String, i64)>> {
    sqlx::query_as(
        "SELECT data, published FROM translation WHERE target_type = ? AND target_id = ? AND lang = ?",
    )
    .bind(target_type)
    .bind(target_id)
    .bind(lang)
    .fetch_optional(conn)
    .await
}

/// Where the record a translation belongs to stands.
#[derive(Clone, Copy)]
pub(crate) enum Of {
    Page,
    Post,
    Settings,
}

/// The stored JSON of a page or post by id, or of a settings group by name.
pub(crate) async fn record(
    conn: &mut SqliteConnection,
    of: Of,
    id: &str,
) -> sqlx::Result<Option<String>> {
    let sql = match of {
        Of::Page => "SELECT data FROM site_page WHERE id = ?",
        Of::Post => "SELECT data FROM site_post WHERE id = ?",
        Of::Settings => r#"SELECT value FROM settings WHERE "group" = ?"#,
    };
    sqlx::query_scalar(sql).bind(id).fetch_optional(conn).await
}

/// The stored `languages` group.
pub(crate) async fn languages(conn: &mut SqliteConnection) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar(r#"SELECT value FROM settings WHERE "group" = 'languages'"#)
        .fetch_optional(conn)
        .await
}

pub(crate) struct Row<'a> {
    pub target_type: &'a str,
    pub target_id: &'a str,
    pub lang: &'a str,
    pub data: String,
    pub published: i64,
    pub updated_at: String,
    pub updated_by: &'a str,
}

/// Why here: a translation is not a record of a type, and the row and its event
/// share the command's transaction.
pub(crate) async fn put(tx: &mut SqliteConnection, r: Row<'_>) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO translation (target_type, target_id, lang, data, published, updated_at, updated_by)
             VALUES (?, ?, ?, ?, ?, ?, ?)
             ON CONFLICT (target_type, target_id, lang) DO UPDATE SET data = excluded.data,
                 published = excluded.published, updated_at = excluded.updated_at, updated_by = excluded.updated_by",
    )
    .bind(r.target_type)
    .bind(r.target_id)
    .bind(r.lang)
    .bind(r.data)
    .bind(r.published)
    .bind(r.updated_at)
    .bind(r.updated_by)
    .execute(tx)
    .await?;
    Ok(())
}

/// Why here: the same row, taken out with its event. Returns the rows it
/// removed.
pub(crate) async fn remove(
    tx: &mut SqliteConnection,
    target_type: &str,
    target_id: &str,
    lang: &str,
) -> sqlx::Result<u64> {
    let done =
        sqlx::query("DELETE FROM translation WHERE target_type = ? AND target_id = ? AND lang = ?")
            .bind(target_type)
            .bind(target_id)
            .bind(lang)
            .execute(tx)
            .await?;
    Ok(done.rows_affected())
}

/// `(id, slug)` of every stored page or post, oldest first; none for settings.
pub(crate) async fn slugs(
    conn: &mut SqliteConnection,
    of: Of,
) -> sqlx::Result<Vec<(String, String)>> {
    let sql = match of {
        Of::Page => {
            "SELECT id, json_extract(data, '$.slug') FROM site_page ORDER BY created_at, id"
        }
        Of::Post => {
            "SELECT id, json_extract(data, '$.slug') FROM site_post ORDER BY created_at, id"
        }
        Of::Settings => return Ok(Vec::new()),
    };
    sqlx::query_as(sql).fetch_all(conn).await
}
