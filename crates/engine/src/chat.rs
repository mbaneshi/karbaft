//! A chat's own part of the assistant, without its routes: whose files a
//! chat may take, the line a turn's context adds, and the history's list.
//! An uploaded file of a chat is kept under the chat person's own subject
//! (`chat:<user id>`): that person sees it, and whoever may read every chat
//! (`data:read`). A file of the site's own that is attached to a chat stays
//! where it is; the chat only points to it.

use crate::agent::{self, AgentError};
use crate::store;
use crate::{MAX_DOCUMENT_CHARS, TurnDocument};
use karb_core::{
    auth::Actor,
    capability::{AiGate, Message, Picture, Role},
    policy::{Decision, Policy},
};
use karb_docs::{Limits, Note, Refusal, sandbox::Sandbox};
use karb_files::{CHAT_SUBJECT, SITE_SUBJECT, Scope, Storage, StorageError};
use serde_json::{Value, json};
use sqlx::SqlitePool;

/// Why a file was not taken into a turn. The caller says it in its own words.
#[derive(Debug)]
pub enum AttachError {
    Forbidden,
    TooMany,
    DocumentsOff,
    Storage(StorageError),
    Refused(Refusal),
    Agent(AgentError),
    Internal(anyhow::Error),
}

impl From<StorageError> for AttachError {
    fn from(e: StorageError) -> Self {
        Self::Storage(e)
    }
}

pub fn subject(person: &str) -> String {
    format!("{CHAT_SUBJECT}{person}")
}

fn may(policy: &dyn Policy, user: &Actor, perm: &str) -> bool {
    matches!(policy.check(user, perm), Decision::Allow)
}

/// Whether `user` may attach a file of `owner`: one of the site's own, of
/// their own chat, or of a chat whose files they see; never a visitor's or a
/// member's.
pub fn attachable(policy: &dyn Policy, user: &Actor, owner: &str) -> bool {
    owner == SITE_SUBJECT
        || owner == subject(&user.sub)
        || (owner.starts_with(CHAT_SUBJECT) && may(policy, user, "data:read"))
}

const MAX_ATTACHMENTS: usize = 2;

/// The attached pictures as a model may be shown them. The switch is asked
/// first, so a refused turn reads no file; then the person must be allowed
/// to read files, and only what [`attachable`] allows is taken.
pub async fn pictures(
    policy: &dyn Policy,
    gate: &AiGate,
    storage: &Storage,
    user: &Actor,
    mut ids: Vec<String>,
) -> Result<Vec<Picture>, AttachError> {
    ids.dedup();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    if ids.len() > MAX_ATTACHMENTS {
        return Err(AttachError::TooMany);
    }
    if !may(policy, user, "storage:read") {
        return Err(AttachError::Forbidden);
    }
    gate.check_pictures()
        .await
        .map_err(|e| AttachError::Agent(AgentError::from(e)))?;
    let mut pictures = Vec::new();
    for id in &ids {
        let kept = storage.get(id, Scope::All).await?;
        if !attachable(policy, user, &kept.subject_id) {
            return Err(StorageError::NotFound.into());
        }
        let picture = storage
            .picture(id, Scope::Subject(&kept.subject_id))
            .await?;
        pictures.push(picture);
    }
    Ok(pictures)
}

/// The text of the stored file `id`, for a person with `storage:read`: one of
/// the site's own, or of a chat whose files they see; never a visitor's or a
/// member's file. `on` is the site's switch. It and the right are asked
/// first, so a refused turn reads no file.
pub async fn document(
    on: bool,
    policy: &dyn Policy,
    storage: &Storage,
    readers: &'static Sandbox,
    user: &Actor,
    id: &str,
) -> Result<(TurnDocument, Vec<Note>), AttachError> {
    if !on {
        return Err(AttachError::DocumentsOff);
    }
    if !may(policy, user, "storage:read") {
        return Err(AttachError::Forbidden);
    }
    let limits = Limits {
        max_output_chars: MAX_DOCUMENT_CHARS,
        ..Limits::default()
    };
    // The reading place comes before the file: no more files are held in
    // memory than are being read.
    let place = readers.place().map_err(AttachError::Refused)?;
    let most = limits.max_input_bytes.min(place.max_input_bytes()) as u64;
    let kept = storage.get(id, Scope::All).await?;
    if !attachable(policy, user, &kept.subject_id) {
        return Err(StorageError::NotFound.into());
    }
    if kept.size_bytes.is_some_and(|n| n > most) {
        return Err(AttachError::Refused(Refusal::TooLarge));
    }
    let (file, bytes) = storage
        .read(id, Scope::Subject(&kept.subject_id), most)
        .await?;
    let name = file.filename.clone();
    let read = tokio::task::spawn_blocking(move || place.read(&bytes, &name, &limits))
        .await
        .map_err(|e| AttachError::Internal(e.into()))?
        .map_err(AttachError::Refused)?;
    let document = TurnDocument::new(
        &file.id,
        &file.filename,
        &read.text,
        read.truncated,
        read.pages.map(|p| (p.read, p.total)),
    )
    .with_notes(read.notes.iter().map(ToString::to_string).collect());
    Ok((document, read.notes))
}

/// Starts the one line put before the person's text when a turn has a
/// context. History hides it ([`shown_content`]); the model sees it.
const CONTEXT_MARK: &str = "[context] ";

/// The context line of a turn asked while editing a page.
pub fn page_context_line(id: &str, slug: &str, title: &str) -> String {
    let title = title.replace(['\n', '\r'], " ");
    format!(
        "{CONTEXT_MARK}The owner is editing the page with id \"{id}\" \
         (address /{slug}, title \"{title}\"). Unless they name another page, \
         \"this page\" means this one."
    )
}

/// A stored user message without the context line the server added.
fn shown_content(content: &str) -> &str {
    match content.strip_prefix(CONTEXT_MARK) {
        Some(rest) => rest.split_once('\n').map_or("", |(_, text)| text),
        None => content,
    }
}

const LISTED: i64 = 20;
const MAX_TITLE: usize = 60;

/// The start of the typed words of a stored user message, on one line; empty
/// when nothing was typed. A row that cannot be read has no title either:
/// the error would quote it into the log.
fn title(stored: Option<&str>) -> String {
    let message = stored.and_then(|c| serde_json::from_str::<Message>(c).ok());
    let typed = message.as_ref().map_or("", |m| shown_content(&m.content));
    let line = typed.split_whitespace().collect::<Vec<_>>().join(" ");
    line.chars().take(MAX_TITLE).collect()
}

/// `[{id, title, updated_at}]`: `owner`'s own newest [`LISTED`], by the last
/// message. A conversation is theirs as [`messages`] has it: every message is.
pub async fn conversations(pool: &SqlitePool, owner: &str) -> anyhow::Result<Vec<Value>> {
    let rows = store::chat::newest(pool, owner, LISTED).await?;
    Ok(rows
        .into_iter()
        .map(|(id, updated_at, first)| {
            json!({"id": id, "title": title(first.as_deref()), "updated_at": updated_at})
        })
        .collect())
}

/// `[{role, content, pictures?, view?}]`, oldest first, without tool
/// messages; `view` only on a reply that carries one and still passes the
/// check. `None` unless the conversation is `owner`'s.
pub async fn messages(
    pool: &SqlitePool,
    owner: &str,
    id: &str,
) -> anyhow::Result<Option<Vec<Value>>> {
    let Some(messages) = agent::conversation_with_views(pool, owner, id).await? else {
        return Ok(None);
    };
    let shown = messages
        .into_iter()
        .filter(|(m, _)| m.role != Role::Tool)
        .map(|(m, view)| {
            let content = if m.role == Role::User {
                shown_content(&m.content)
            } else {
                &m.content
            };
            let mut message = json!({"role": m.role, "content": content});
            if !m.pictures.is_empty() {
                message["pictures"] = m.pictures.iter().map(|p| p.file.as_str()).collect();
            }
            if let Some(view) = view {
                message["view"] = view;
            }
            message
        })
        .collect();
    Ok(Some(shown))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_shows_the_typed_words_without_the_context_line() {
        let sent = format!(
            "{}\nchange   the\ttitle",
            page_context_line("p1", "a", "x\ny")
        );
        assert_eq!(shown_content(&sent), "change   the\ttitle");
        let stored = serde_json::to_string(&Message::user(&sent)).unwrap();
        assert_eq!(title(Some(&stored)), "change the title");
        assert_eq!(title(Some("not a message")), "");
    }
}
