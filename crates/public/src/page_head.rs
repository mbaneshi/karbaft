//! The owner's SEO on a public page, for the server to put in on the page's
//! way out: which answers take it, and what it is.

use crate::address_of;
use crate::head::{Facts, Meta, Post, Site, apply};
use crate::xml::day;
use karb_core::sdk::{CommandError, Read, Value, anyhow, json};

/// Whether the owner's SEO may be added to this answer (NC-15, #439). Only a
/// 200 `text/html` answer to a GET on a public address is; the API,
/// dashboard, media and static files pass untouched. `marked`: it carries an
/// `x-robots-tag`.
pub fn takes_head(path: &str, is_get: bool, status: u16, kind: Option<&str>, marked: bool) -> bool {
    let reserved = ["/v1", "/admin", "/static", "/media", "/f"]
        .iter()
        .any(|p| {
            path == *p
                || path
                    .strip_prefix(p)
                    .is_some_and(|rest| rest.starts_with('/'))
        });
    let is_html = kind.is_some_and(|v| v.starts_with("text/html"));
    is_get && !reserved && status == 200 && is_html && !marked
}

/// What goes into the head of one page.
pub struct PageHead(Facts);

impl PageHead {
    pub fn put_in(&self, html: &str) -> String {
        apply(html, &self.0)
    }
}

/// What the owner set for the page at `path`; `None` when the seo module is
/// off or not in this build, and for a path that is no address of the site.
pub async fn page_head(read: &mut Read, path: &str) -> Result<Option<PageHead>, CommandError> {
    let Some(set) = read.ask("seo.head", json!({ "path": path })).await? else {
        return Ok(None);
    };
    let Some(key) = set["address"]["path"].as_str() else {
        return Ok(None);
    };
    // Without its dates a post is a page.
    let post = post_dates(read, path).await.ok().flatten();
    let address = address_of(&read.site().await?);
    let address = address.map_err(|_| anyhow::anyhow!("the site's address is not known"))?;
    let tag = |t: &Value| (text(t, "name"), text(t, "content"));
    let tags = set["tags"].as_array().into_iter().flatten().map(tag);
    Ok(Some(PageHead(Facts {
        path: key.to_owned(),
        origin: address.trim_end_matches('/').to_owned(),
        meta: set["page"].as_object().map(|_| meta(&set["page"])),
        site: set["site"].as_object().map(|_| site(&set["site"])),
        tags: tags.collect(),
        post,
    })))
}

fn text(of: &Value, field: &str) -> String {
    of[field].as_str().unwrap_or_default().to_owned()
}

fn meta(page: &Value) -> Meta {
    Meta {
        title: text(page, "title"),
        description: text(page, "description"),
        image: text(page, "image"),
        noindex: page["noindex"] == true,
        canonical: text(page, "canonical"),
        kind: text(page, "kind"),
        jsonld: serde_json::from_str(&text(page, "jsonld")).unwrap_or_default(),
    }
}

fn site(site: &Value) -> Site {
    let profiles = text(site, "profiles");
    let profiles = profiles.lines().map(str::trim).filter(|l| !l.is_empty());
    Site {
        defaults: site["defaults"] == true,
        name: text(site, "name"),
        logo: text(site, "logo"),
        phone: text(site, "phone"),
        address: text(site, "address"),
        same_as: profiles.map(str::to_owned).collect(),
        seal_image: text(site, "seal_image"),
        seal_link: text(site, "seal_link"),
    }
}

/// A blog post's published and modified dates (`YYYY-MM-DD`), for Article.
async fn post_dates(read: &mut Read, path: &str) -> Result<Option<Post>, CommandError> {
    let slug = path.strip_prefix("/blog/").unwrap_or_default();
    let slug = slug.trim_end_matches('/');
    if slug.is_empty() || slug.contains('/') {
        return Ok(None);
    }
    let found = read.ask("site.post_dates", json!({ "slug": slug })).await?;
    let post = found.unwrap_or_default()["post"].take();
    Ok(post.as_object().map(|_| Post {
        published: day(&text(&post, "published")),
        modified: day(&text(&post, "updated")),
    }))
}
