//! The files of assistant chats. A file attached to a chat is kept under the
//! chat person's own subject (`chat:<user id>`): that person sees it, and
//! whoever may read every chat (`data:read`).

use karb_core::{
    auth::Actor,
    clock::Clock,
    ctx::Ctx,
    ids::IdGen,
    storage::{CHAT_SUBJECT, move_from_site},
};
use sqlx::SqlitePool;
use std::sync::Arc;

pub(crate) fn subject(person: &str) -> String {
    format!("{CHAT_SUBJECT}{person}")
}

/// At boot: every file a chat turn was asked with goes under its person,
/// whoever stored it.
pub(crate) async fn keep_attached(
    pool: &SqlitePool,
    clock: &Arc<dyn Clock>,
    ids: &Arc<dyn IdGen>,
) -> anyhow::Result<()> {
    let attached: Vec<(String, String)> = sqlx::query_as(
        "SELECT o.id, r.owner_sub FROM engine_run r
         JOIN storage_object o ON o.id = json_extract(r.input, '$.document')
         WHERE r.kind = 'chat' AND r.owner_sub IS NOT NULL
           AND o.subject_id = 'site' AND o.kind = 'file' AND o.state != 'deleted'
         ORDER BY r.created_at",
    )
    .fetch_all(pool)
    .await?;
    let ctx = Ctx {
        lang: None,
        actor: Actor::job(&[]),
        clock: clock.clone(),
        ids: ids.clone(),
        cause: Some("chat_files".to_owned()),
    };
    for (id, person) in attached {
        move_from_site(pool, &ctx, &id, &subject(&person)).await?;
    }
    Ok(())
}
