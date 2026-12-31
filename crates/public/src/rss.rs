//! `/rss.xml`.

use crate::address_of;
use crate::hidden::{hidden, marked};
use crate::xml::escape;
use chrono::{DateTime, FixedOffset, NaiveDate, NaiveDateTime, NaiveTime, Utc};
use karb_core::sdk::{Address, Answer, CommandError, Refuse, Request, Who, async_trait, json};
use std::fmt::Write;

/// How long a reader keeps the feed, in seconds.
const KEEP: u32 = 300;
/// The name a site shows while its owner has written none.
const UNWRITTEN_NAME: &str = "سایت من";

pub(crate) struct Rss;

#[async_trait]
impl Address for Rss {
    fn path(&self) -> &'static str {
        "/rss.xml"
    }
    fn who(&self) -> Who {
        Who::Anyone
    }
    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let mut read = req.read().await?;
        let site = read.site().await?;
        // A sample site offers nothing to index: no feed.
        if site.sample {
            return Err(Refuse::NotFound);
        }
        let (today, tomorrow) = day_bounds(req.now(), site.zone().map_err(CommandError::from)?);
        // Room for every hidden post, so the feed still fills up.
        let limit = RSS_ITEMS as i64 + marked(&mut read).await?;
        let narrow = json!({"today": today, "tomorrow": tomorrow, "limit": limit});
        let rows = read.ask("site.posts", narrow).await?.unwrap_or_default();
        let text = |v: &karb_core::sdk::Value| v.as_str().map(str::to_owned);
        let rows = rows["posts"].as_array().into_iter().flatten();
        let mut posts: Vec<FeedItem> = rows
            .map(|p| FeedItem {
                excerpt: p["first_line"].as_str().and_then(excerpt_of),
                slug: text(&p["slug"]).unwrap_or_default(),
                title: text(&p["title"]).unwrap_or_default(),
                published_at: text(&p["published_at"]),
            })
            .collect();
        let path = |p: &FeedItem| format!("/blog/{}", p.slug);
        let paths: Vec<String> = posts.iter().map(path).collect();
        let hidden = hidden(&mut read, &paths).await?;
        posts.retain(|p| !hidden.contains(&path(p)));
        let name = site.name.as_deref().unwrap_or(UNWRITTEN_NAME);
        Ok(Answer::Text {
            content_type: "application/rss+xml",
            body: rss_xml(&address_of(&site)?, name, &posts),
            keep: Some(KEEP),
        })
    }
}

/// The summary a post's first line may carry, as the storefront theme reads it.
pub fn excerpt_of(body: &str) -> Option<String> {
    let first = body.lines().next()?.trim();
    let inner = first.strip_prefix("<!--excerpt:")?;
    let text = inner.strip_suffix("-->").unwrap_or(inner).trim();
    (!text.is_empty()).then(|| text.to_owned())
}

/// Today in the site's timezone (`YYYY-MM-DD`) and the UTC instant at which
/// tomorrow starts there.
fn day_bounds(now: DateTime<Utc>, tz: chrono_tz::Tz) -> (String, String) {
    let today = now.with_timezone(&tz).date_naive();
    let midnight = today.succ_opt().unwrap_or(today).and_time(NaiveTime::MIN);
    let cutoff = midnight
        .and_local_timezone(tz)
        .earliest()
        .map_or_else(|| midnight.and_utc(), |t| t.with_timezone(&Utc));
    (today.to_string(), cutoff.to_rfc3339())
}

/// The feed holds at most this many posts.
const RSS_ITEMS: usize = 50;
/// The longest item description, in characters; a longer one is cut and
/// ends with an ellipsis.
const RSS_DESCRIPTION_CHARS: usize = 500;

/// A stored publish time as an instant. Without a zone it is UTC, and a bare
/// day is its first minute.
fn feed_date(at: &str) -> Option<DateTime<FixedOffset>> {
    DateTime::parse_from_rfc3339(at).ok().or_else(|| {
        let at = at.replacen(' ', "T", 1);
        NaiveDateTime::parse_from_str(&at, "%Y-%m-%dT%H:%M:%S%.f")
            .or_else(|_| NaiveDateTime::parse_from_str(&at, "%Y-%m-%dT%H:%M"))
            .or_else(|_| {
                NaiveDate::parse_from_str(&at, "%Y-%m-%d").map(|d| d.and_time(NaiveTime::MIN))
            })
            .ok()
            .map(|t| t.and_utc().fixed_offset())
    })
}

fn capped(text: &str) -> String {
    match text.char_indices().nth(RSS_DESCRIPTION_CHARS) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text.to_owned(),
    }
}

/// What the feed says about one post.
struct FeedItem {
    slug: String,
    title: String,
    published_at: Option<String>,
    excerpt: Option<String>,
}

/// `/rss.xml`: the published posts, newest first, at most 50, as RSS 2.0. An item's text is
/// the post's excerpt line if it has one, never the body. Left out by who gives `posts`: a
/// post marked `noindex` (as in the sitemap), dated after today, or written in a second
/// language. One feed, in the base language: there is none under a language prefix.
fn rss_xml(base: &str, title: &str, posts: &[FeedItem]) -> String {
    let base = base.trim_end_matches('/');
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<rss version=\"2.0\"><channel>\n",
    );
    let _ = writeln!(xml, "<title>{}</title>", escape(title));
    let _ = writeln!(xml, "<link>{}/blog</link>", escape(base));
    let _ = writeln!(xml, "<description>{}</description>", escape(title));
    for post in posts.iter().take(RSS_ITEMS) {
        let link = format!("{base}/blog/{}", post.slug);
        let _ = write!(
            xml,
            "<item><title>{}</title><link>{}</link><guid isPermaLink=\"true\">{}</guid>",
            escape(&post.title),
            escape(&link),
            escape(&link)
        );
        if let Some(date) = post.published_at.as_deref().and_then(feed_date) {
            let _ = write!(xml, "<pubDate>{}</pubDate>", date.to_rfc2822());
        }
        if let Some(excerpt) = &post.excerpt {
            let _ = write!(
                xml,
                "<description>{}</description>",
                escape(&capped(excerpt))
            );
        }
        xml.push_str("</item>\n");
    }
    xml.push_str("</channel></rss>\n");
    xml
}

#[cfg(test)]
mod tests {
    use super::day_bounds;

    #[test]
    fn the_day_turns_at_midnight_in_the_site_timezone() {
        // 22:00 UTC is already the next day in Tehran (+03:30).
        let now = "2026-12-07T22:00:00Z".parse().unwrap();
        assert_eq!(
            day_bounds(now, chrono_tz::Asia::Tehran),
            (
                "2026-12-08".to_owned(),
                "2026-12-08T20:30:00+00:00".to_owned()
            )
        );
    }
}
