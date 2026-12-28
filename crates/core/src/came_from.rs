//! Why a record came: the `cause` on the event log line that says it was
//! created, as `from:<word>`. The log can never be rewritten, so what may
//! stand there is judged here and nowhere else: a closed word, or a word with
//! the id of something sent to many. Never free text, never one person.
//!
//! The words: a new one is only ever added; the meaning of one never changes.

use sqlx::SqlitePool;

/// What a link may say when no message of ours is named.
const WORDS: [&str; 5] = ["unknown", "site", "search", "social", "message"];

/// A message is named only when it went to at least this many people, so that
/// an erased record cannot be traced back to one of a few.
pub const NAMED_FROM_RECIPIENTS: usize = 10;

/// An id of generated shape (`8-4-4-4-12` lowercase hex): nothing a person
/// typed fits it.
fn is_id(id: &str) -> bool {
    id.len() == 36
        && id.bytes().enumerate().all(|(i, b)| match i {
            8 | 13 | 18 | 23 => b == b'-',
            _ => b.is_ascii_digit() || (b'a'..=b'f').contains(&b),
        })
}

/// `raw` as a link carries it (`search`, `post.<id>`, `notice.<id>`), if it is
/// one of those.
pub fn word(raw: &str) -> Option<&str> {
    let named = raw
        .strip_prefix("post.")
        .or_else(|| raw.strip_prefix("notice."))
        .is_some_and(is_id);
    (named || WORDS.contains(&raw)).then_some(raw)
}

/// The cause of what a visitor sends, from the word their link carried.
/// Anything else, and no word at all, is `from:unknown`.
pub fn cause(raw: Option<&str>) -> String {
    let word = raw.and_then(word).unwrap_or("unknown");
    format!("from:{}", word.replacen('.', "/", 1))
}

/// The word to put in the link of a notice sent to `recipients` people.
pub fn notice_word(id: &str, recipients: usize) -> String {
    if recipients >= NAMED_FROM_RECIPIENTS && is_id(id) {
        format!("notice.{id}")
    } else {
        "message".to_owned()
    }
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
