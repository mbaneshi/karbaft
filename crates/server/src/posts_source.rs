//! `site.posts`: the kernel's blog posts as a public source (UI primitives
//! stage 4, Binding). The posts block reads it with its `count` as the
//! limit; the list is the one `/blog` shows.
//!
//! Since stage 5e (the proof, #670) each item also carries `href`, `date`
//! and `excerpt`, made here from the fields above, so a repeated card can
//! link to a post and show its day and summary with no text in the page.

use karb_core::sdk::{Lang, PageError, PageFuture, Read, SourceDecl, SourceQuery, Value};
use karb_core::site::Post;
use karb_public::render::{Host, jalali_filter};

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
        let shown: Vec<Value> = posts
            .into_iter()
            .take(q.limit as usize)
            .map(|p| {
                let v = serde_json::to_value(p).map_err(|e| PageError::Failed(e.into()))?;
                Ok(ready_fields(v, q.lang, portuguese, crate::render::HOST))
            })
            .collect::<Result<_, PageError>>()?;
        Ok(Value::Array(shown))
    })
}

/// The post with `href` (under the language's prefix), `date` (as the posts
/// block shows it: the Jalali day on a Persian page, the ISO day otherwise;
/// absent without a publish time) and `excerpt` (the text of a first body
/// line `<!--excerpt: ... -->`; absent otherwise).
fn ready_fields(mut v: Value, lang: Option<Lang>, portuguese: bool, host: Host) -> Value {
    let prefix = lang.map_or(String::new(), |l| format!("/{}", l.as_str()));
    let href = format!("{prefix}/blog/{}", v["slug"].as_str().unwrap_or_default());
    let days = lang.or(portuguese.then_some(Lang::Pt));
    let date = v["published_at"].as_str().map(|at| match days {
        Some(Lang::Pt) => (host.full_date)(at),
        Some(l) if l != Lang::Fa => at.chars().take(10).collect(),
        _ => jalali_filter(at),
    });
    let excerpt = excerpt_of(v["body"].as_str().unwrap_or_default());
    v["href"] = Value::String(href);
    if let Some(d) = date {
        v["date"] = Value::String(d);
    }
    if let Some(e) = excerpt {
        v["excerpt"] = Value::String(e);
    }
    v
}

pub(crate) use karb_public::excerpt_of;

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
