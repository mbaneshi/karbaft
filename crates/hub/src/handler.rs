//! Per-update logic: filter, rate-limit, deterministic commands, linking and
//! the relay of one private text message to the user's site.
//!
//! The poll loop calls [`handle`] once per fresh update (already recorded as
//! `received` with the offset advanced), one at a time. Logs carry the update
//! id, the resulting state and an error kind only: never user text, link
//! codes, tokens or anything a site sent.

use crate::site::{SiteApi, SiteError};
use crate::store::{Link, State, Store};
use crate::texts;
use ground_core::capability::{CapabilityError, MessengerSender, Update};
use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;
use std::time::Duration;
use tokio::time::Instant;

/// Longest message Bale accepts, in characters.
const MAX_REPLY_CHARS: usize = 4096;
/// Longest text a site accepts for one turn, in characters.
const MAX_TEXT_CHARS: usize = 2000;
const WINDOW: Duration = Duration::from_secs(60);
/// Above this many tracked users, idle entries are pruned.
const PRUNE_ABOVE: usize = 10_000;

/// In-memory sliding 60-second window of accepted messages per Bale user.
/// Rejected messages are not counted, so a user is never locked out longer
/// than a minute.
pub struct UserLimiter {
    per_minute: usize,
    hits: Mutex<HashMap<String, VecDeque<Instant>>>,
}

impl UserLimiter {
    pub fn new(per_minute: usize) -> UserLimiter {
        UserLimiter {
            per_minute,
            hits: Mutex::new(HashMap::new()),
        }
    }

    /// Records a message from `user` now; false when over the limit.
    pub fn check(&self, user: &str) -> bool {
        self.check_at(user, Instant::now())
    }

    /// [`check`](Self::check) at an explicit instant (tests).
    pub fn check_at(&self, user: &str, now: Instant) -> bool {
        let mut hits = self.hits.lock().unwrap_or_else(|p| p.into_inner());
        if hits.len() > PRUNE_ABOVE {
            hits.retain(|_, q| q.back().is_some_and(|t| now.duration_since(*t) < WINDOW));
        }
        let q = hits.entry(user.to_owned()).or_default();
        while q.front().is_some_and(|t| now.duration_since(*t) >= WINDOW) {
            q.pop_front();
        }
        if q.len() >= self.per_minute {
            return false;
        }
        q.push_back(now);
        true
    }
}

/// Handles one fresh update. `sites` are the configured site ids (they form
/// the `<site>-<digits>` link pattern). Store errors propagate; a failed
/// reply is logged and swallowed.
pub async fn handle(
    store: &Store,
    site: &dyn SiteApi,
    out: &MessengerSender,
    limiter: &UserLimiter,
    sites: &[String],
    u: Update,
) -> anyhow::Result<()> {
    let id = u.update_id;
    // Defence in depth: only an update still `received` is acted on, so a
    // duplicate delivery or a second call can never cause a second site call.
    if store.state(id).await? != Some(State::Received) {
        tracing::debug!(update_id = id, "update not in received state, skipped");
        return Ok(());
    }
    let text = u.text.trim();
    if u.chat_type != "private" || text.is_empty() || u.from_id.is_empty() || u.from_id != u.chat_id
    {
        store.set_state(id, State::Ignored).await?;
        tracing::debug!(update_id = id, state = "ignored", "update handled");
        return Ok(());
    }
    let replies = if limiter.check(&u.from_id) {
        let cx = Cx {
            store,
            site,
            sites,
            update_id: id,
            user: &u.from_id,
        };
        cx.respond(text).await?
    } else {
        vec![texts::RATE_LIMITED_USER.to_string()]
    };
    store.set_state(id, State::Done).await?;
    tracing::debug!(update_id = id, state = "done", "update handled");
    for r in replies {
        if let Err(e) = out.send(&u.chat_id, &r).await {
            tracing::warn!(update_id = id, error = send_kind(&e), "reply not delivered");
        }
    }
    Ok(())
}

struct Cx<'a> {
    store: &'a Store,
    site: &'a dyn SiteApi,
    sites: &'a [String],
    update_id: i64,
    user: &'a str,
}

impl Cx<'_> {
    /// The messages to send back, in order.
    async fn respond(&self, text: &str) -> anyhow::Result<Vec<String>> {
        if let Some(cmd) = text.strip_prefix('/') {
            return self.command(cmd).await.map(|t| vec![t]);
        }
        if let Some((site_id, code)) = link_pattern(text) {
            return self.link(site_id, code).await.map(|t| vec![t]);
        }
        self.relay(text).await
    }

    async fn command(&self, cmd: &str) -> anyhow::Result<String> {
        let (name, arg) = match cmd.split_once(char::is_whitespace) {
            Some((n, a)) => (n, a.trim()),
            None => (cmd, ""),
        };
        let name = name
            .split('@')
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        match name.as_str() {
            "start" => match link_pattern(arg) {
                Some((site_id, code)) => self.link(site_id, code).await,
                None => Ok(texts::WELCOME.to_string()),
            },
            "sites" => {
                let links = self.store.links_of(self.user).await?;
                if links.is_empty() {
                    return Ok(texts::NOT_LINKED.to_string());
                }
                let selected = self.store.selected(self.user).await?;
                let at = selected.and_then(|s| links.iter().position(|l| l.id == s.id));
                Ok(texts::sites_list(&site_ids(&links), at))
            }
            "use" => {
                let links = self.store.links_of(self.user).await?;
                if links.is_empty() {
                    return Ok(texts::NOT_LINKED.to_string());
                }
                let pick = arg
                    .parse::<usize>()
                    .ok()
                    .and_then(|n| n.checked_sub(1))
                    .and_then(|i| links.get(i));
                match pick {
                    Some(l) => {
                        self.store.select(self.user, &l.id).await?;
                        Ok(texts::using(&l.site_id))
                    }
                    None => Ok(texts::USE_BAD_INDEX.to_string()),
                }
            }
            "unlink" => match self.current_link().await? {
                Current::One(l) => {
                    self.store.revoke_link(&l.id).await?;
                    Ok(texts::unlinked(&l.site_id))
                }
                Current::None => Ok(texts::NOT_LINKED.to_string()),
                Current::Choose(ids) => Ok(texts::choose_site(&ids)),
            },
            // "help" and anything unknown: commands never reach a site
            _ => Ok(texts::HELP.to_string()),
        }
    }

    async fn link(&self, site_id: &str, code: &str) -> anyhow::Result<String> {
        if !self.sites.iter().any(|s| s == site_id) {
            return Ok(texts::site_error(SiteError::InvalidCode));
        }
        self.store
            .set_state(self.update_id, State::Processing)
            .await?;
        let external_ref = format!("bale:{}", self.user);
        let r = match self.site.redeem(site_id, code, &external_ref).await {
            Ok(r) => r,
            Err(e) => {
                tracing::info!(update_id = self.update_id, error = %e, "redeem failed");
                return Ok(texts::site_error(e));
            }
        };
        // An answer that is already expired is as useless as a malformed one.
        let valid = !r.token.is_empty()
            && chrono::DateTime::parse_from_rfc3339(&r.expires_at)
                .is_ok_and(|t| t > chrono::Utc::now());
        if !valid {
            tracing::warn!(
                update_id = self.update_id,
                error = "malformed redeem answer",
                "redeem failed"
            );
            return Ok(texts::site_error(SiteError::Other));
        }
        let link = self
            .store
            .upsert_link(self.user, site_id, &r.token, &r.expires_at)
            .await?;
        self.store.select(self.user, &link.id).await?;
        Ok(texts::linked(site_id))
    }

    async fn relay(&self, text: &str) -> anyhow::Result<Vec<String>> {
        let link = match self.current_link().await? {
            Current::One(l) => l,
            Current::None => return Ok(vec![texts::NOT_LINKED.to_string()]),
            Current::Choose(ids) => return Ok(vec![texts::choose_site(&ids)]),
        };
        let turn_ref = format!("bale:{}", self.update_id);
        self.store
            .set_processing(self.update_id, &link.site_id, &turn_ref)
            .await?;
        let conversation = self.store.conversation(&link.id).await?;
        let capped: String = text.chars().take(MAX_TEXT_CHARS).collect();
        let result = self
            .site
            .chat(
                &link.site_id,
                &link.token,
                &turn_ref,
                conversation.as_deref(),
                &capped,
            )
            .await;
        let chat = match result {
            Ok(c) => c,
            Err(e) => {
                tracing::info!(update_id = self.update_id, error = %e, "chat failed");
                match e {
                    SiteError::LinkRevoked => self.store.revoke_link(&link.id).await?,
                    SiteError::ConversationNotFound => {
                        self.store.clear_conversation(&link.id).await?
                    }
                    _ => {}
                }
                return Ok(vec![texts::site_error(e)]);
            }
        };
        if !chat.conversation_id.is_empty() {
            self.store
                .set_conversation(&link.id, &chat.conversation_id)
                .await?;
        }
        let mut replies: Vec<String> = split(&chat.reply, MAX_REPLY_CHARS)
            .into_iter()
            .filter(|c| !c.trim().is_empty())
            .map(str::to_owned)
            .collect();
        if chat.changeset_id.is_some() {
            let url = chat.review_url.as_deref().filter(|u| safe_url(u));
            replies.push(texts::changeset_proposed(url));
        }
        if replies.is_empty() {
            replies.push(texts::site_error(SiteError::Other));
        }
        Ok(replies)
    }

    /// The link a message goes to: the only one, else the selected one.
    async fn current_link(&self) -> anyhow::Result<Current> {
        let mut links = self.store.links_of(self.user).await?;
        if links.len() <= 1 {
            return Ok(links.pop().map_or(Current::None, Current::One));
        }
        // `selected` is only ever set from this user's own `links_of`; the
        // membership check keeps it that way regardless.
        if let Some(s) = self.store.selected(self.user).await?
            && let Some(l) = links.iter().find(|l| l.id == s.id)
        {
            return Ok(Current::One(l.clone()));
        }
        Ok(Current::Choose(site_ids(&links)))
    }
}

enum Current {
    None,
    One(Link),
    Choose(Vec<String>),
}

fn site_ids(links: &[Link]) -> Vec<String> {
    links.iter().map(|l| l.site_id.clone()).collect()
}

/// `<site>-<6 digits>` as a whole message (already trimmed), split on the
/// last `-`. The site part must look like a site id; whether it is configured
/// is checked by the caller.
fn link_pattern(text: &str) -> Option<(&str, &str)> {
    let (site, code) = text.rsplit_once('-')?;
    let site_ok = (1..=32).contains(&site.len())
        && site
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    let code_ok = code.len() == 6 && code.bytes().all(|b| b.is_ascii_digit());
    (site_ok && code_ok).then_some((site, code))
}

/// Chunks of at most `max` characters on char boundaries, preferring to cut
/// just after a newline in the second half of the window.
fn split(s: &str, max: usize) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = s;
    while let Some((cut, _)) = rest.char_indices().nth(max) {
        let at = match rest[..cut].rfind('\n') {
            Some(i) if i >= cut / 2 => i + 1,
            _ => cut,
        };
        out.push(&rest[..at]);
        rest = &rest[at..];
    }
    if !rest.is_empty() {
        out.push(rest);
    }
    out
}

/// Only plain http(s) URLs without credentials are shown to the user.
fn safe_url(u: &str) -> bool {
    url::Url::parse(u).is_ok_and(|p| {
        matches!(p.scheme(), "http" | "https")
            && p.username().is_empty()
            && p.password().is_none()
            && p.host().is_some()
    })
}

/// A send failure's kind; `Other`/`Unavailable` may carry provider text, so
/// their payload is never logged.
pub(crate) fn send_kind(e: &CapabilityError) -> &'static str {
    match e {
        CapabilityError::InvalidRecipient => "invalid_recipient",
        CapabilityError::Unavailable(_) => "unavailable",
        CapabilityError::Quota => "quota",
        CapabilityError::Auth => "auth",
        CapabilityError::Other(_) => "other",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn link_pattern_shapes() {
        assert_eq!(link_pattern("main-123456"), Some(("main", "123456")));
        assert_eq!(link_pattern("my-site-123456"), Some(("my-site", "123456")));
        assert_eq!(link_pattern("main-12345"), None);
        assert_eq!(link_pattern("main-1234567"), None);
        assert_eq!(link_pattern("Main-123456"), None);
        assert_eq!(link_pattern("-123456"), None);
        assert_eq!(link_pattern("main-۱۲۳۴۵۶"), None);
        assert_eq!(link_pattern("hello world-123456"), None);
    }

    #[test]
    fn split_keeps_every_char() {
        assert!(split("", 4).is_empty());
        assert_eq!(split("abcd", 4), vec!["abcd"]);
        assert_eq!(split("abcdefghij", 4), vec!["abcd", "efgh", "ij"]);
        assert_eq!(split("ab\ncdefg", 4), vec!["ab\n", "cdef", "g"]);
        assert_eq!(split("ببببب", 2), vec!["بب", "بب", "ب"]);
    }
}
