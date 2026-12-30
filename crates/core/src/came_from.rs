//! Why a record came: the `cause` on the event log line that says it was
//! created, as `from:<word>`. The log can never be rewritten, so what may
//! stand there is judged here and nowhere else: one of a closed set of words.
//! Never free text, never an id: nothing here can tell that an id in a link
//! was sent to many and not made to mark one person.
//!
//! The words: a new one is only ever added; the meaning of one never changes.

use sqlx::SqlitePool;

/// What a link may say.
const WORDS: [&str; 5] = ["unknown", "site", "search", "social", "message"];

/// `raw` as a link carries it, if it is one of the words.
pub fn word(raw: &str) -> Option<&str> {
    WORDS.contains(&raw).then_some(raw)
}

/// The cause of what a visitor sends, from the word their link carried.
/// Anything else, and no word at all, is `from:unknown`.
pub fn cause(raw: Option<&str>) -> String {
    let word = raw.and_then(word).unwrap_or("unknown");
    format!("from:{word}")
}

/// How many records were created, `(record type, cause, count)`: the records
/// whose cause says where they came from.
pub async fn counts(pool: &SqlitePool) -> anyhow::Result<Vec<(String, String, i64)>> {
    // `;` is the character after `:`, so the range is every `from:` cause.
    Ok(sqlx::query_as(
        "SELECT entity_type, cause, COUNT(*) FROM event_log
         WHERE cause >= 'from:' AND cause < 'from;' AND event = entity_type || '.created'
         GROUP BY entity_type, cause ORDER BY entity_type, cause",
    )
    .fetch_all(pool)
    .await?)
}
