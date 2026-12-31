//! `engine_run`, as the retention sweep asks it.

use sqlx::SqliteConnection;

/// The runs that finished before `cutoff` and may go, at most `limit` of them
/// (-1: all). With `unreadable` the others that are due: chat runs whose input
/// is no JSON, of which nobody can say whether they had a document. The input
/// is read in a CASE: SQLite promises no order for AND.
pub(crate) async fn due(
    tx: &mut SqliteConnection,
    cutoff: &str,
    limit: i64,
    unreadable: bool,
) -> sqlx::Result<Vec<String>> {
    sqlx::query_scalar(
        "SELECT r.id FROM engine_run r
         WHERE r.status IN ('done', 'failed', 'cancelled', 'over_budget')
           AND r.updated_at < ?1
           AND NOT EXISTS (SELECT 1 FROM proposal p
                           WHERE p.origin = 'engine' AND p.status = 'pending'
                             AND substr(p.key, 1, length(r.id) + 1) = r.id || ':')
           AND NOT EXISTS (SELECT 1 FROM engine_approval a
                           WHERE a.run_id = r.id AND a.status = 'pending')
           AND CASE WHEN r.kind != 'chat' THEN NOT ?3
                    WHEN NOT json_valid(r.input) THEN ?3
                    ELSE NOT ?3 AND NOT (
                        (json_extract(r.input, '$.document') IS NOT NULL
                         OR json_extract(r.input, '$.after_document') = 1)
                        AND (EXISTS (SELECT 1 FROM agent_message m
                                     WHERE m.conversation_id
                                         = json_extract(r.input, '$.conversation_id'))
                             OR EXISTS (SELECT 1 FROM changeset c
                                        WHERE c.status = 'proposed'
                                          AND c.conversation_id
                                              = json_extract(r.input, '$.conversation_id'))))
               END
         LIMIT ?2",
    )
    .bind(cutoff)
    .bind(limit)
    .bind(unreadable)
    .fetch_all(tx)
    .await
}
