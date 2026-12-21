//! `site.posts`: the kernel's blog posts as a public source (UI primitives
//! stage 4, Binding). The posts block reads it with its `count` as the
//! limit; the list is the one `/blog` shows.

use karb_core::sdk::{PageError, PageFuture, Read, SourceDecl, SourceQuery};
use karb_core::site::Post;

/// Published posts, newest first; in a second language, only posts with a
/// published translation, translated (as `/en/blog` lists them).
fn posts<'a>(r: &'a mut Read, q: &'a SourceQuery) -> PageFuture<'a> {
    Box::pin(async move {
        let posts: Vec<Post> = match q.lang {
            None => crate::public::published_posts_on(r.conn())
                .await
                .map_err(PageError::Failed)?,
            Some(lang) => crate::language::translated_posts_on(r.conn(), lang).await,
        };
        let shown: Vec<Post> = posts.into_iter().take(q.limit as usize).collect();
        serde_json::to_value(shown).map_err(|e| PageError::Failed(e.into()))
    })
}

/// Owner "site", record "post", key "posts", the fields the posts block
/// shows, no filters, at most 12 (the block's `count` allows 1 to 12).
pub(crate) fn decl() -> SourceDecl {
    SourceDecl {
        name: "site.posts",
        record: "post",
        label: "نوشته‌های وبلاگ",
        key: "posts",
        fields: &["slug", "title", "body", "published_at"],
        filters: &[],
        max_limit: 12,
        read: posts,
    }
}
