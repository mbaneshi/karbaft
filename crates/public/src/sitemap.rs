//! `/sitemap.xml`: the published pages (`home` is `/`), the blog index (dated by
//! its newest post) and each published post, the same in each second language
//! that is ready, and what the modules a visitor may see list (ADR 0026).

use crate::hidden::hidden;
use crate::xml::{day, escape};
use crate::{address_of, url};
use karb_core::sdk::{
    Address, Answer, CommandError, Read, Refuse, Request, Site, Value, Who, async_trait, json,
};
use std::fmt::Write;

pub(crate) struct Sitemap;

#[async_trait]
impl Address for Sitemap {
    fn path(&self) -> &'static str {
        "/sitemap.xml"
    }
    fn who(&self) -> Who {
        Who::Anyone
    }
    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let mut read = req.read().await?;
        let site = read.site().await?;
        let address = address_of(&site)?;
        // A sample site offers nothing to index.
        let mut entries = match site.sample {
            true => Vec::new(),
            false => entries(&mut read, &site, &address).await?,
        };
        let base = address.trim_end_matches('/');
        let path = |loc: &str| loc.strip_prefix(base).unwrap_or(loc).to_owned();
        let paths: Vec<String> = entries.iter().map(|e| path(&e.0)).collect();
        let hidden = hidden(&mut read, &paths).await?;
        entries.retain(|e| !hidden.contains(&path(&e.0)));
        Ok(Answer::Text {
            content_type: "application/xml",
            body: sitemap_xml(entries),
            keep: None,
        })
    }
}

/// `(full address, day of the last change)`.
async fn entries(
    read: &mut Read,
    site: &Site,
    base: &str,
) -> Result<Vec<(String, String)>, CommandError> {
    let ours = read.ask("site.addresses", json!({})).await?;
    let ours = ours.unwrap_or_default();
    let listed = read.ask("kernel.sitemap", json!({})).await?;
    let listed = listed.unwrap_or_default();
    let rows = |all: &Value, key: &str| all[key].as_array().cloned().unwrap_or_default();
    let ready = |row: &Value| {
        let mut all = site.languages.iter();
        all.any(|l| row["lang"] == l.as_str())
    };
    let mut out = Vec::new();
    let mut add = |path: &str, at: &Value| {
        out.push((url(base, path), day(at.as_str().unwrap_or_default())));
    };
    for row in rows(&ours, "pages") {
        let slug = row["slug"].as_str().unwrap_or_default();
        add(if slug == "home" { "" } else { slug }, &row["updated"]);
    }
    for row in rows(&ours, "translated_pages").iter().filter(|r| ready(r)) {
        let slug = row["slug"].as_str().unwrap_or_default();
        let lang = row["lang"].as_str().unwrap_or_default();
        let path = match slug {
            "home" => lang.to_owned(),
            _ => format!("{lang}/{slug}"),
        };
        add(&path, &row["updated"]);
    }
    let posts = rows(&ours, "posts");
    if let Some(newest) = posts.first() {
        add("blog", &newest["updated"]);
    }
    for row in &posts {
        let slug = row["slug"].as_str().unwrap_or_default();
        add(&format!("blog/{slug}"), &row["updated"]);
    }
    // Posts and the blog index in each ready second language.
    let mut blogs_seen: Vec<String> = Vec::new();
    for row in rows(&ours, "translated_posts").iter().filter(|r| ready(r)) {
        let slug = row["slug"].as_str().unwrap_or_default();
        let lang = row["lang"].as_str().unwrap_or_default().to_owned();
        if !blogs_seen.contains(&lang) {
            add(&format!("{lang}/blog"), &row["updated"]);
            blogs_seen.push(lang.clone());
        }
        add(&format!("{lang}/blog/{slug}"), &row["updated"]);
    }
    for row in rows(&listed, "entries") {
        let path = row["path"].as_str().unwrap_or_default();
        add(path.trim_start_matches('/'), &row["lastmod"]);
    }
    Ok(out)
}

fn sitemap_xml(entries: Vec<(String, String)>) -> String {
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for (loc, lastmod) in entries {
        let _ = writeln!(
            xml,
            "<url><loc>{}</loc><lastmod>{}</lastmod></url>",
            escape(&loc),
            escape(&lastmod)
        );
    }
    xml.push_str("</urlset>\n");
    xml
}
