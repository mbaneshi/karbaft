//! The person a proposal was asked by, in the words a card shows.
//!
//! **Guarantee.** A card gets the person's name as the dashboard shows names
//! and nothing else about them.

use crate::settings::base_lang_in;
use crate::text::Lang;
use sqlx::SqlitePool;

/// What stands for a person who is no longer on file, in the site's language.
fn left(lang: Lang) -> &'static str {
    match lang {
        Lang::Fa => "کسی که دیگر اینجا نیست",
        Lang::Ar => "شخص لم يعد هنا",
        Lang::En => "someone who has left",
        Lang::Pt => "alguém que já não está aqui",
    }
}

/// The name behind `proposed_by` of a proposal of `origin`; `None` when no
/// person asked (the engine's roles and the kernel's own actors).
pub(super) async fn asked_by(
    pool: &SqlitePool,
    origin: &str,
    proposed_by: &str,
) -> anyhow::Result<Option<String>> {
    let id = proposed_by.strip_prefix("agent:").unwrap_or(proposed_by);
    // "assistant": filed by the role before it named the person.
    if origin == "engine" || matches!(id, "system" | "visitor" | "assistant") {
        return Ok(None);
    }
    let name: Option<String> = sqlx::query_scalar("SELECT username FROM users WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?;
    Ok(Some(match name {
        Some(name) => name,
        None => left(base_lang_in(&mut *pool.acquire().await?).await?).to_owned(),
    }))
}
