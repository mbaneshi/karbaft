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
use karb_core::capability::{CapabilityError, MessengerSender, Update};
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

/// What the limiter decided for one message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Under the limit: handle the message.
    Allow,
    /// Over the limit, first rejection since the last accepted message: drop
    /// it and tell the user once.
    Notify,
    /// Over the limit and already told: drop it silently.
    Silent,
}

#[derive(Default)]
struct Hits {
    accepted: VecDeque<Instant>,
    notified: bool,
}

/// In-memory sliding 60-second window of accepted messages per Bale user.
/// Rejected messages are not counted, so a user is never locked out longer
/// than a minute; the limit notice goes out once per limited stretch, so a
/// flood never turns into a flood of notices.
pub struct UserLimiter {
    per_minute: usize,
    hits: Mutex<HashMap<String, Hits>>,
}

impl UserLimiter {
    pub fn new(per_minute: usize) -> UserLimiter {
        UserLimiter {
            per_minute,
            hits: Mutex::new(HashMap::new()),
        }
    }

    /// Records a message from `user` now.
    pub fn check(&self, user: &str) -> Verdict {
        self.check_at(user, Instant::now())
    }

    /// [`check`](Self::check) at an explicit instant (tests).
    pub fn check_at(&self, user: &str, now: Instant) -> Verdict {
        let mut hits = self.hits.lock().unwrap_or_else(|p| p.into_inner());
        if hits.len() > PRUNE_ABOVE {
            hits.retain(|_, h| {
                h.accepted
                    .back()
                    .is_some_and(|t| now.duration_since(*t) < WINDOW)
            });
        }
        let h = hits.entry(user.to_owned()).or_default();
        while h
            .accepted
            .front()
            .is_some_and(|t| now.duration_since(*t) >= WINDOW)
        {
            h.accepted.pop_front();
        }
        if h.accepted.len() >= self.per_minute {
            if h.notified {
                return Verdict::Silent;
            }
            h.notified = true;
            return Verdict::Notify;
        }
        h.accepted.push_back(now);
        h.notified = false;
        Verdict::Allow
    }
}

/// True when `user` may use the hub: `allowed` is empty (everyone) or names
/// them.
pub fn is_allowed(allowed: &[String], user: &str) -> bool {
    allowed.is_empty() || allowed.iter().any(|a| a == user)
}

/// Handles one fresh update. `sites` are the configured site ids (they form
/// the `<site>-<digits>` link pattern); `allowed` is the config's
/// `allowed_users` (empty: everyone). Store errors propagate; a failed reply
/// is logged and swallowed.
pub async fn handle(
    store: &Store,
    site: &dyn SiteApi,
    out: &MessengerSender,
    limiter: &UserLimiter,
    sites: &[String],
    allowed: &[String],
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
    // A stranger still goes through the limiter, so a flood gets at most one
    // limit notice per limited stretch; neither their id nor their text is
    // logged, and nothing of theirs reaches a site or the link store.
    let stranger = !is_allowed(allowed, &u.from_id);
    let replies = match limiter.check(&u.from_id) {
        Verdict::Allow if stranger => {
            tracing::debug!(update_id = id, "sender not allowed, private notice");
            vec![texts::PRIVATE_BOT.to_string()]
        }
        Verdict::Allow => {
            let cx = Cx {
                store,
                site,
                sites,
                update_id: id,
                user: &u.from_id,
            };
            cx.respond(text).await?
        }
        Verdict::Notify => vec![texts::RATE_LIMITED_USER.to_string()],
        Verdict::Silent => Vec::new(),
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
    /// The messages to send back, in order. Commands and link codes are
    /// detected on a normalised copy; a relayed message is the user's
    /// original text.
    async fn respond(&self, text: &str) -> anyhow::Result<Vec<String>> {
        let norm = normalize(text);
        if let Some(cmd) = norm.strip_prefix('/') {
            return self.command(cmd).await.map(|t| vec![t]);
        }
        if let Some((site_id, code)) = link_pattern(&norm) {
            return self.link(&site_id, &code).await.map(|t| vec![t]);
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
                Some((site_id, code)) => self.link(&site_id, &code).await,
                None => Ok(texts::WELCOME.to_string()),
            },
            "sites" => {
                let links = self.links().await?;
                if links.is_empty() {
                    return Ok(texts::NOT_LINKED.to_string());
                }
                let selected = self.store.selected(self.user).await?;
                let at = selected.and_then(|s| links.iter().position(|l| l.id == s.id));
                Ok(texts::sites_list(&site_ids(&links), at))
            }
            "use" => {
                let links = self.links().await?;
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
        // The site stores the whole code (`<prefix>-<digits>`), never the
        // digits alone; send the normalised form (ASCII digits, no controls).
        let full = format!("{site_id}-{code}");
        let r = match self.site.redeem(site_id, &full, &external_ref).await {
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
                    // keeps a selection of it: the next message asks to choose
                    SiteError::LinkRevoked => self.store.mark_revoked(&link.id).await?,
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
        // Bale shows a message as sent: no Markdown marks go out (#172).
        let reply = crate::plain::plain(&chat.reply);
        let mut replies: Vec<String> = split(&reply, MAX_REPLY_CHARS)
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

    /// The user's active links to configured sites, in `/use N` order. A link
    /// whose site is no longer configured is treated as absent.
    async fn links(&self) -> anyhow::Result<Vec<Link>> {
        let mut links = self.store.links_of(self.user).await?;
        links.retain(|l| self.sites.contains(&l.site_id));
        Ok(links)
    }

    /// The link a message goes to. With a selection row: the selected link if
    /// it is still one of `links()`, otherwise the user must choose again
    /// (a lost selection never falls through to another site). Without one:
    /// the only link, else choose.
    async fn current_link(&self) -> anyhow::Result<Current> {
        let mut links = self.links().await?;
        if links.is_empty() {
            return Ok(Current::None);
        }
        match self.store.selection_of(self.user).await? {
            Some(sel) => match links.iter().find(|l| l.id == sel) {
                Some(l) => Ok(Current::One(l.clone())),
                None => Ok(Current::Choose(site_ids(&links))),
            },
            None if links.len() == 1 => Ok(links.pop().map_or(Current::None, Current::One)),
            None => Ok(Current::Choose(site_ids(&links))),
        }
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

/// The copy of a message used only to detect commands and link codes:
/// Persian (U+06F0..) and Arabic-Indic (U+0660..) digits become ASCII, bidi
/// and format controls (LRM/RLM, embeddings, isolates, ALM, ZWNJ/ZWJ) are
/// dropped, and the result is trimmed. Phone keyboards and copy-paste from an
/// RTL page insert all of these around a code.
fn normalize(text: &str) -> String {
    text.chars()
        .filter(|c| {
            !matches!(
                c,
                '\u{200C}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{061C}'
            )
        })
        .map(|c| match c {
            '\u{06F0}'..='\u{06F9}' => char::from(b'0' + (c as u32 - 0x06F0) as u8),
            '\u{0660}'..='\u{0669}' => char::from(b'0' + (c as u32 - 0x0660) as u8),
            c => c,
        })
        .collect::<String>()
        .trim()
        .to_string()
}

/// `<site>-<6 digits>` as a whole message, after [`normalize`]. The site
/// part must look like a site id (`^[a-z0-9]{1,32}$`, the site's code
/// prefix); whether it is configured is checked by the caller.
fn link_pattern(text: &str) -> Option<(String, String)> {
    let norm = normalize(text);
    let (site, code) = norm.rsplit_once('-')?;
    let site_ok = (1..=32).contains(&site.len())
        && site
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit());
    let code_ok = code.len() == 6 && code.bytes().all(|b| b.is_ascii_digit());
    (site_ok && code_ok).then(|| (site.to_string(), code.to_string()))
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

/// Only plain http(s) URLs without credentials are shown to the user, and
/// never one pointing at the site's own machine (loopback, unspecified or
/// `localhost`): the site sits behind the hub on loopback, and such a link is
/// useless on the user's phone. Private LAN addresses stay allowed: an
/// on-prem dashboard is legitimately reached on one.
fn safe_url(u: &str) -> bool {
    url::Url::parse(u).is_ok_and(|p| {
        matches!(p.scheme(), "http" | "https")
            && p.username().is_empty()
            && p.password().is_none()
            && p.host().is_some_and(|h| !local_host(&h))
    })
}

fn local_host(h: &url::Host<&str>) -> bool {
    use std::net::IpAddr;
    let ip = match h {
        url::Host::Domain(d) => {
            let d = d.trim_end_matches('.').to_ascii_lowercase();
            return d == "localhost" || d.ends_with(".localhost");
        }
        url::Host::Ipv4(v4) => IpAddr::V4(*v4),
        url::Host::Ipv6(v6) => v6.to_ipv4_mapped().map_or(IpAddr::V6(*v6), IpAddr::V4),
    };
    ip.is_loopback() || ip.is_unspecified()
}

/// A send failure's kind; `Other`/`Unavailable` may carry provider text, so
/// their payload is never logged.
pub(crate) fn send_kind(e: &CapabilityError) -> &'static str {
    match e {
        CapabilityError::InvalidRecipient => "invalid_recipient",
        CapabilityError::Unavailable(_) => "unavailable",
        CapabilityError::Unknown(_) => "no_answer",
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
        let some = |a: &str, b: &str| Some((a.to_string(), b.to_string()));
        assert_eq!(link_pattern("main-123456"), some("main", "123456"));
        assert_eq!(link_pattern("shop2-123456"), some("shop2", "123456"));
        assert_eq!(link_pattern("my-site-123456"), None);
        assert_eq!(link_pattern("main-12345"), None);
        assert_eq!(link_pattern("main-1234567"), None);
        assert_eq!(link_pattern("Main-123456"), None);
        assert_eq!(link_pattern("-123456"), None);
        assert_eq!(link_pattern("main-۱۲۳۴۵۶"), some("main", "123456"));
        assert_eq!(link_pattern("main-٦٥٤٣٢١"), some("main", "654321"));
        assert_eq!(
            link_pattern("\u{200F}main-123456\u{200E}"),
            some("main", "123456")
        );
        assert_eq!(
            link_pattern("\u{2067}main-۱۲۳\u{200C}۴۵۶\u{2069}"),
            some("main", "123456")
        );
        assert_eq!(link_pattern("main-۱۲۳۴۵"), None);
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
