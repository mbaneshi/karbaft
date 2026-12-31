//! The text of `/rss.xml`.

use crate::xml::escape;
use chrono::{DateTime, FixedOffset, NaiveDate, NaiveDateTime, NaiveTime};
use std::fmt::Write;

/// The feed holds at most this many posts.
pub const RSS_ITEMS: usize = 50;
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
pub struct FeedItem {
    pub slug: String,
    pub title: String,
    pub published_at: Option<String>,
    pub excerpt: Option<String>,
}

/// `/rss.xml`: the published posts, newest first, at most 50, as RSS 2.0. An item's text is
/// the post's excerpt line if it has one, never the body. Left out by who gives `posts`: a
/// post marked `noindex` (as in the sitemap), dated after today, or written in a second
/// language. One feed, in the base language: there is none under a language prefix.
pub fn rss_xml(base: &str, title: &str, posts: &[FeedItem]) -> String {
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
