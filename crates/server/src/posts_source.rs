//! `site.posts`: the kernel's blog posts as a public source (UI primitives
//! stage 4, Binding). The posts block reads it with its `count` as the
//! limit; the list is the one `/blog` shows.
//!
//! Since stage 5e (the proof, #670) each item also carries `href`, `date`
//! and `excerpt`, made here from the fields above, so a repeated card can
//! link to a post and show its day and summary with no text in the page.

use karb_core::sdk::{Lang, PageError, PageFuture, Read, SourceDecl, SourceQuery, Value};
use karb_core::site::Post;

/// Published posts, newest first; in a second language, only posts with a
/// published translation, translated (as `/en/blog` lists them).
fn posts<'a>(r: &'a mut Read, q: &'a SourceQuery) -> PageFuture<'a> {
    Box::pin(async move {
        let posts: Vec<Post> = match q.lang {
            // Only the posts the block shows are read.
            None => crate::public::newest_published_on(r.conn(), q.limit as usize)
                .await
                .map_err(PageError::Failed)?,
            Some(lang) => {
                crate::language::translated_newest_on(r.conn(), lang, q.limit as usize).await
            }
        };
        // The base address has no language of its own: a Portuguese site's
        // days are Portuguese there.
        let portuguese = q.lang.is_none()
            && karb_core::settings::base_lang_in(r.conn())
                .await
                .is_ok_and(|l| l == Lang::Pt);
        let zone = karb_core::settings::zone_in(r.conn())
            .await
            .map_err(PageError::Failed)?;
        let shown: Vec<Value> = posts
            .into_iter()
            .take(q.limit as usize)
            .map(|p| with_ready_fields(p, q.lang, portuguese, zone))
            .collect::<Result<_, _>>()?;
        Ok(Value::Array(shown))
    })
}

/// The post with `href` (under the language's prefix), `date` (as the posts
/// block shows it, the day in the site's `zone`: the Jalali day on a Persian
/// page, the ISO day otherwise; absent without a publish time) and `excerpt`
/// (the text of a first body line `<!--excerpt: ... -->`; absent otherwise).
fn with_ready_fields(
    p: Post,
    lang: Option<Lang>,
    portuguese: bool,
    zone: chrono_tz::Tz,
) -> Result<Value, PageError> {
    let prefix = lang.map_or(String::new(), |l| format!("/{}", l.as_str()));
    let href = format!("{prefix}/blog/{}", p.slug);
    let days = lang.or(portuguese.then_some(Lang::Pt));
    let day = p.published_at.as_deref();
    let day = day.map(|at| crate::render::local_day(zone, at));
    let date = day.as_deref().map(|at| match days {
        Some(Lang::Pt) => crate::dates::full_text(at),
        Some(l) if l != Lang::Fa => at.chars().take(10).collect(),
        _ => crate::render::jalali_filter(at),
    });
    let excerpt = excerpt_of(&p.body);
    let mut v = serde_json::to_value(p).map_err(|e| PageError::Failed(e.into()))?;
    v["href"] = Value::String(href);
    if let Some(d) = date {
        v["date"] = Value::String(d);
    }
    if let Some(e) = excerpt {
        v["excerpt"] = Value::String(e);
    }
    Ok(v)
}

/// The summary a post's first line may carry, as the storefront theme reads it.
pub(crate) fn excerpt_of(body: &str) -> Option<String> {
    let first = body.lines().next()?.trim();
    let inner = first.strip_prefix("<!--excerpt:")?;
    let text = inner.strip_suffix("-->").unwrap_or(inner).trim();
    (!text.is_empty()).then(|| text.to_owned())
}

/// Owner "site", record "post", key "posts", the fields the posts block
/// shows plus the three ready-made ones, no filters, at most 12 (the
/// block's `count` allows 1 to 12).
pub(crate) fn decl() -> SourceDecl {
    SourceDecl {
        name: "site.posts",
        record: "post",
        label: "نوشته‌های وبلاگ",
        key: "posts",
        fields: &[
            "slug",
            "title",
            "body",
            "published_at",
            "href",
            "date",
            "excerpt",
        ],
        filters: &[],
        max_limit: 12,
        read: posts,
    }
}

#[cfg(test)]
mod tests {
    use super::excerpt_of;

    #[test]
    fn the_excerpt_is_the_first_line_marker_only() {
        assert_eq!(
            excerpt_of("<!--excerpt: کوتاه -->\nمتن").as_deref(),
            Some("کوتاه")
        );
        assert_eq!(excerpt_of("متن\n<!--excerpt: نه -->"), None);
        assert_eq!(excerpt_of("<!--excerpt:  -->"), None);
        assert_eq!(excerpt_of(""), None);
    }
}
