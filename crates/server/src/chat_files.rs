//! The files of assistant chats. A file uploaded in a chat is kept under the
//! chat person's own subject (`chat:<user id>`): that person sees it, and
//! whoever may read every chat (`data:read`). A file of the site's own that
//! is attached to a chat stays where it is; the chat only points to it.

use karb_core::storage::CHAT_SUBJECT;

pub(crate) fn subject(person: &str) -> String {
    format!("{CHAT_SUBJECT}{person}")
}
