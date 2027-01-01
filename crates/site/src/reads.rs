//! What the shared program for the public side reads of the pages and posts,
//! by name: it knows neither their tables nor their shape.

use crate::Post;
use crate::store::reads as store;
use karb_core::command::CommandError;
use karb_core::module::ModuleBuilder;
use karb_core::sdk::{NamedRead, Read};
use karb_core::site::Page;
use karb_tree::translatable::page_fields;
use karb_tree::translation_text::{Translation, merge};
use serde_json::{Value, json};

/// The order of `/blog` in SQL, over a row that has `at` (the publish time)
/// and `slug`: valid ISO dates newest first, then slug; posts without one
/// last, by slug. The blog, the feed and the posts block take it from here.
#[macro_export]
macro_rules! newest_first {
    () => {
        "CASE WHEN at GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]*' \
              THEN at END DESC NULLS LAST, slug"
    };
}

pub(super) fn register(m: &mut ModuleBuilder) {
    m.named_read(
        NamedRead::new("site.addresses")
            .rows("pages")
            .gives(&["slug", "updated"])
            .rows("translated_pages")
            .gives(&["lang", "slug", "updated"])
            .rows("posts")
            .gives(&["slug", "updated"])
            .rows("translated_posts")
            .gives(&["lang", "slug", "updated"])
            .load(|read, _| Box::pin(addresses(read))),
    );
    m.named_read(
        NamedRead::new("site.feed")
            .rows("posts")
            .gives(&["slug", "title", "published_at", "first_line"])
            .narrow_by(&["today", "tomorrow", "limit"])
            .load(|read, asked| Box::pin(posts(read, asked))),
    );
    // Temporary: it leaves with the pages, when they leave the kernel.
    m.named_read(
        NamedRead::new("site.menu")
            .rows("pages")
            .gives(&["slug", "title"])
            .value("privacy")
            .gives(&["published"])
            .value("posts")
            .gives(&["published"])
            .narrow_by(&["lang"])
            .load(|read, asked| Box::pin(menu(read, asked))),
    );
    m.named_read(
        NamedRead::new("site.post_dates")
            .value("post")
            .gives(&["published", "updated"])
            .narrow_by(&["slug"])
            .load(|read, asked| Box::pin(post_dates(read, asked))),
    );
    m.named_read(
        NamedRead::new("site.block")
            .value("block")
            .gives(&["id"])
            .narrow_by(&["slug", "block", "type"])
            .load(|read, asked| Box::pin(block(read, asked))),
    );
}

/// What the automatic menu and the blog's link are made of. `pages` leaves out
/// the home page and the privacy notice, which the footer links. In a second
/// language: the pages with a published translation, under their translated
/// titles. A part that cannot be read is left empty and said in the log.
async fn menu(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let lang = asked["lang"].as_str();
    let rows: Vec<(String, String, String)> = store::menu(read.conn()).await.unwrap_or_else(|e| {
        tracing::warn!(error = %e, "menu pages failed to load");
        Vec::new()
    });
    let privacy = rows.iter().any(|(_, slug, _)| slug == "privacy");
    let mut pages: Vec<(String, String, String)> = rows;
    pages.retain(|(_, slug, _)| slug != "home" && slug != "privacy");
    if let Some(lang) = lang {
        let words: Vec<(String, Option<String>)> = store::page_words(read.conn(), lang)
            .await
            .unwrap_or_else(|e| {
                tracing::warn!(error = %e, "translated menu titles failed to load");
                Vec::new()
            });
        let words: std::collections::BTreeMap<String, String> = words
            .into_iter()
            .filter_map(|(id, title)| {
                if title.is_none() {
                    tracing::warn!(page = %id, "a page translation cannot be read; left out of the menu");
                }
                Some((id, title?))
            })
            .collect();
        pages = pages
            .into_iter()
            .filter_map(|(id, slug, title)| {
                let fields = serde_json::from_str(words.get(&id)?).ok()?;
                let tr = Translation {
                    fields,
                    published: true,
                };
                let base = page_fields(&json!({ "title": title }));
                let title = merge(&base, &tr).values.remove("title");
                Some((id, slug, title.unwrap_or_default()))
            })
            .collect();
    }
    let has_post = store::has_post(read.conn(), lang).await;
    // In the base language the link stays when the lookup fails, as it always
    // was.
    let has_post = has_post.unwrap_or_else(|e| {
        tracing::warn!(error = %e, "published-post lookup failed");
        lang.is_none()
    });
    let row = |(_, slug, title)| json!({"slug": slug, "title": title});
    Ok(json!({
        "pages": pages.into_iter().map(row).collect::<Vec<Value>>(),
        "privacy": { "published": privacy },
        "posts": { "published": has_post },
    }))
}

async fn addresses(read: &mut Read) -> Result<Value, CommandError> {
    let plain = |rows: Vec<(String, String)>| -> Vec<Value> {
        let row = |(slug, updated)| json!({"slug": slug, "updated": updated});
        rows.into_iter().map(row).collect()
    };
    let translated = |rows: Vec<(String, String, String)>| -> Vec<Value> {
        let row = |(lang, slug, updated)| json!({"lang": lang, "slug": slug, "updated": updated});
        rows.into_iter().map(row).collect()
    };
    let conn = read.conn();
    Ok(json!({
        "pages": plain(store::pages(conn).await?),
        "translated_pages": translated(store::translated_pages(conn).await?),
        "posts": plain(store::posts(conn).await?),
        "translated_posts": translated(store::translated_posts(conn).await?),
    }))
}

/// The stored posts a feed can show, and no others: published, in the base
/// language, dated `today` or earlier (or not dated), newest first. `tomorrow`
/// is the UTC instant at which the next day starts in the site's timezone.
async fn posts(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let rows = store::feed(
        read.conn(),
        asked["today"].as_str(),
        asked["tomorrow"].as_str(),
        asked["limit"].as_i64(),
    )
    .await;
    let mut out = Vec::new();
    for (data,) in rows.map_err(anyhow::Error::from)? {
        match serde_json::from_str::<Post>(&data) {
            Ok(p) => out.push(json!({
                "slug": p.slug, "title": p.title, "published_at": p.published_at,
                "first_line": p.body.lines().next(),
            })),
            Err(e) => tracing::warn!(error = %e, "stored post unreadable; skipped"),
        }
    }
    Ok(json!({ "posts": out }))
}

/// When the post with this slug was published (made, without a date) and last
/// changed.
async fn post_dates(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let found = store::post_row(read.conn(), asked["slug"].as_str()).await;
    let found = found.map_err(anyhow::Error::from)?;
    let post = found.map(|(data, created, updated)| {
        let published = serde_json::from_str::<Value>(&data)
            .ok()
            .and_then(|v| v["published_at"].as_str().map(str::to_owned))
            .unwrap_or(created);
        json!({"published": published, "updated": updated})
    });
    Ok(json!({ "post": post }))
}

/// Whether the published page `slug` holds the block `block` of that type,
/// pieces opened (a block inside one has its expanded id).
async fn block(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let found = store::page_by_slug(read.conn(), asked["slug"].as_str()).await;
    let Some(data) = found.map_err(anyhow::Error::from)? else {
        return Ok(json!({ "block": null }));
    };
    let data: Value = serde_json::from_str(&data).map_err(anyhow::Error::from)?;
    let page = Page::lenient(&data).filter(|p| p.published);
    let page = page.map(|p| karb_core::site::expand::expanded(&p));
    let mut blocks = page.iter().flat_map(|p| p.doc.blocks());
    let held = blocks.any(|b| asked["block"] == *b.id && asked["type"] == *b.type_);
    Ok(json!({ "block": held.then(|| json!({ "id": asked["block"] })) }))
}
