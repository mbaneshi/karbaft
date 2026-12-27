//! The module's own tables: the search index over the normalised text of
//! each asset, and consent, which is kept off the record so that no list,
//! event or search result can carry it.

use crate::normalise::{index_form, normalise};
use karb_core::sdk::{SqliteConnection, Value, anyhow, sqlx};

/// Latin accents are folded by the tokenizer (`remove_diacritics 2`), so a
/// Portuguese word is found with or without them.
pub const SETUP: &str = "
CREATE UNIQUE INDEX IF NOT EXISTS assets_assets_asset_object_id_uq
    ON assets_assets_asset (json_extract(data, '$.object_id'));
CREATE TABLE IF NOT EXISTS assets_search_row (
    id INTEGER PRIMARY KEY,
    asset_id TEXT NOT NULL UNIQUE,
    tags TEXT NOT NULL
);
CREATE VIRTUAL TABLE IF NOT EXISTS assets_search USING fts5(
    norm, content='', contentless_delete=1,
    tokenize='unicode61 remove_diacritics 2'
);
CREATE TRIGGER IF NOT EXISTS assets_search_row_ad AFTER DELETE ON assets_search_row BEGIN
    DELETE FROM assets_search WHERE rowid = old.id;
END;
CREATE TABLE IF NOT EXISTS assets_consent (
    asset_id TEXT PRIMARY KEY,
    status TEXT NOT NULL,
    note TEXT NOT NULL,
    hosts TEXT NOT NULL
);
";

const INDEXED: [&str; 7] = [
    "title",
    "alt",
    "caption",
    "description",
    "tags",
    "author",
    "filename",
];

/// The single tags of a comma list, as typed, without repeats.
pub fn split_tags(tags: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for t in tags.split([',', '،']).map(str::trim) {
        if !t.is_empty() && !out.iter().any(|o| normalise(o) == normalise(t)) {
            out.push(t.to_owned());
        }
    }
    out
}

/// `,tag1,tag2,`, each tag normalised.
fn tag_key(tags: &str) -> String {
    let mut out = String::from(",");
    for t in split_tags(tags) {
        out.push_str(&normalise(&t));
        out.push(',');
    }
    out
}

pub async fn reindex(conn: &mut SqliteConnection, id: &str, data: &Value) -> anyhow::Result<()> {
    drop_index(conn, id).await?;
    let text: Vec<&str> = INDEXED.iter().filter_map(|k| data[*k].as_str()).collect();
    let row = sqlx::query("INSERT INTO assets_search_row (asset_id, tags) VALUES (?1, ?2)")
        .bind(id)
        .bind(tag_key(data["tags"].as_str().unwrap_or("")))
        .execute(&mut *conn)
        .await?;
    sqlx::query("INSERT INTO assets_search (rowid, norm) VALUES (?1, ?2)")
        .bind(row.last_insert_rowid())
        .bind(index_form(&text.join(" \n ")))
        .execute(&mut *conn)
        .await?;
    Ok(())
}

async fn drop_index(conn: &mut SqliteConnection, id: &str) -> anyhow::Result<()> {
    sqlx::query("DELETE FROM assets_search_row WHERE asset_id = ?1")
        .bind(id)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

/// The asset is gone: so is what was noted about its consent.
pub async fn remove(conn: &mut SqliteConnection, id: &str) -> anyhow::Result<()> {
    drop_index(conn, id).await?;
    sqlx::query("DELETE FROM assets_consent WHERE asset_id = ?1")
        .bind(id)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

/// The asset describing `object_id`.
pub async fn asset_of(
    conn: &mut SqliteConnection,
    object_id: &str,
) -> Result<Option<(String, i64, String)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, version, data FROM assets_assets_asset
         WHERE json_extract(data, '$.object_id') = ?1",
    )
    .bind(object_id)
    .fetch_optional(conn)
    .await
}

pub async fn consent_status(conn: &mut SqliteConnection, id: &str) -> Result<String, sqlx::Error> {
    let status: Option<String> =
        sqlx::query_scalar("SELECT status FROM assets_consent WHERE asset_id = ?1")
            .bind(id)
            .fetch_optional(conn)
            .await?;
    Ok(status.unwrap_or_else(|| "not_needed".to_owned()))
}

/// The most words one search takes; the rest are left out.
const MAX_TERMS: usize = 16;

/// The FTS5 expression for what was typed: every word, matched from its
/// start, all required. Each is quoted, so operators are plain text. `None`:
/// nothing in it can be searched for.
pub fn match_expr(query: &str) -> Option<String> {
    let parts: Vec<String> = query
        .split_whitespace()
        .map(normalise)
        .filter(|p| p.chars().any(char::is_alphanumeric))
        .take(MAX_TERMS)
        .map(|p| format!("\"{}\"*", p.replace('"', "\"\"")))
        .collect();
    (!parts.is_empty()).then(|| parts.join(" "))
}
