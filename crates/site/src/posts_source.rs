//! `site.posts`: the kernel's blog posts as a public source (UI primitives
//! stage 4, Binding). The posts block reads it with its `count` as the
//! limit; the list is the one `/blog` shows.
//!
//! Since stage 5e (the proof, #670) each item also carries `href`, `date`
//! and `excerpt`, made here from the fields above, so a repeated card can
//! link to a post and show its day and summary with no text in the page.

//!
//! One thing it says is the serving program's alone, a Portuguese day in
//! words: the program hands its renderer's [`Host`] to [`decl`].

use crate::Post;
use crate::language::translated_newest_on;
use crate::stored::newest_published_on;
use karb_core::sdk::{Lang, PageError, PageFuture, Read, SourceDecl, SourceQuery, Value};
use karb_public::render::Host;
use std::sync::OnceLock;

/// The host's words, set by [`decl`]: a source's read is a plain function.
static HOST: OnceLock<Host> = OnceLock::new();

/// Published posts, newest first; in a second language, only posts with a
/// published translation, translated (as `/en/blog` lists them).
fn posts<'a>(r: &'a mut Read, q: &'a SourceQuery) -> PageFuture<'a> {
    Box::pin(async move {
        let posts: Vec<Post> = match q.lang {
            // Only the posts the block shows are read.
            None => newest_published_on(r.conn(), q.limit as usize)
                .await
                .map_err(PageError::Failed)?,
            Some(lang) => translated_newest_on(r.conn(), lang, q.limit as usize).await,
        };
        // The base address has no language of its own: a Portuguese site's
        // days are Portuguese there.
        let portuguese = q.lang.is_none()
            && karb_core::settings::base_lang_in(r.conn())
                .await
                .is_ok_and(|l| l == Lang::Pt);
        let Some(&host) = HOST.get() else {
            let missing = anyhow::anyhow!("site.posts was declared without its host");
            return Err(PageError::Failed(missing));
        };
        let shown: Vec<Value> = posts
            .into_iter()
            .take(q.limit as usize)
            .map(|p| {
                let v = serde_json::to_value(p).map_err(|e| PageError::Failed(e.into()))?;
                Ok(karb_public::ready_fields(v, q.lang, portuguese, host))
            })
            .collect::<Result<_, PageError>>()?;
        Ok(Value::Array(shown))
    })
}

/// Owner "site", record "post", key "posts", the fields the posts block
/// shows plus the three ready-made ones, no filters, at most 12 (the
/// block's `count` allows 1 to 12).
pub fn decl(host: Host) -> SourceDecl {
    HOST.get_or_init(|| host);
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
    use karb_public::excerpt_of;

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
